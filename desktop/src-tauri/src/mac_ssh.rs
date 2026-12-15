//! macOS 系统远程登录；无自建账户，不操作 authorized_keys。
use serde_json::{json, Value};
use std::net::IpAddr;
use std::{process::Command, sync::Mutex};

// macOS 远程登录由 launchd 代为监听，不能只看 sshd_config 或假设 22。
fn service_ports(job: &str, services: &str) -> Result<Vec<u16>, String> {
    let ports: Vec<u16> = job
        .lines()
        .filter_map(|line| {
            let name = line.trim().strip_prefix("service name = ")?.trim_matches('"');
            name.parse().ok().or_else(|| {
                services.lines().find_map(|line| {
                    let mut fields = line.split_whitespace();
                    if fields.next()? != name {
                        return None;
                    }
                    fields.next()?.strip_suffix("/tcp")?.parse().ok()
                })
            })
        })
        .filter(|port| *port != 0)
        .collect();
    if ports.is_empty() {
        return Err(ppdesk_core::i18n::pick(
            "未识别到系统 SSH 端口，请确认已开启远程登录。",
            "Could not detect the system SSH port. Make sure Remote Login is turned on.",
        )
        .into());
    }
    Ok(ports)
}
fn detect(user: &str, interfaces: &str, job: &str, services: &str, sockets: &str) -> Result<Vec<Value>, String> {
    if user.is_empty() || user.starts_with('-') || !user.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) {
        return Err(
            ppdesk_core::i18n::pick("无法生成当前账户的 SSH 命令", "Could not build the SSH command for the current account").into()
        );
    }
    let ports = service_ports(job, services)?;
    let mut addresses = Vec::new();
    let mut physical = false;
    for line in interfaces.lines() {
        if !line.starts_with(char::is_whitespace) {
            physical = line.starts_with("en") || line.starts_with("bridge");
            continue;
        }
        if !physical || line.contains("temporary") || line.contains("deprecated") || line.contains("tentative") {
            continue;
        }
        let mut f = line.split_whitespace();
        if !matches!(f.next(), Some("inet" | "inet6")) {
            continue;
        }
        let Some(ip) = f.next().and_then(|v| v.parse::<IpAddr>().ok()) else { continue };
        let kind = match ip {
            IpAddr::V4(v) if v.is_private() => "lan",
            IpAddr::V4(v)
                if !v.is_loopback()
                    && !v.is_link_local()
                    && !v.is_documentation()
                    && !matches!(v.octets(), [0 | 224..=255, ..] | [100, 64..=127, ..] | [198, 18 | 19, ..] | [192, 0, 0, _]) =>
            {
                "public4"
            }
            IpAddr::V6(v) if v.segments()[0] & 0xe000 == 0x2000 && v.segments()[..2] != [0x2001, 0xdb8] => "public6",
            _ => continue,
        };
        addresses.push((ip, kind));
    }
    let mut result = Vec::new();
    for (ip, kind) in addresses {
        for &port in &ports {
            let listening = if sockets.trim().is_empty() {
                // netstat 不可用时仅对本机网卡地址和 launchd 的 SSH 端口进行本地检查。
                std::net::TcpStream::connect_timeout(&(ip, port).into(), std::time::Duration::from_millis(300)).is_ok()
            } else {
                sockets.lines().any(|line| {
                    let mut f = line.split_whitespace();
                    if f.next() != Some(if ip.is_ipv4() { "tcp4" } else { "tcp6" }) {
                        return false;
                    }
                    let Some((host, p)) = f.nth(2).and_then(|v| v.rsplit_once('.')) else { return false };
                    f.nth(1) == Some("LISTEN") && p.parse::<u16>() == Ok(port) && (host == "*" || host.parse::<IpAddr>() == Ok(ip))
                })
            };
            if !listening {
                continue;
            }
            let row = json!({"kind":kind,"command":format!("ssh -p {port} {user}@{ip}")});
            if !result.contains(&row) {
                result.push(row)
            }
        }
    }
    result.sort_by_key(|v| v["kind"] != "lan");
    Ok(result)
}
pub fn connections() -> Result<Vec<Value>, String> {
    fn read(cmd: &str, args: &[&str]) -> Result<String, String> {
        let result = Command::new(cmd).args(args).output().map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err(ppdesk_core::i18n::pick(
                "无法读取本机 SSH 监听状态，请确认已开启远程登录。",
                "Could not read the SSH listening status. Make sure Remote Login is turned on.",
            )
            .into());
        }
        Ok(String::from_utf8_lossy(&result.stdout).into_owned())
    }
    let job = read("/bin/launchctl", &["print", "system/com.openssh.sshd"])?;
    let services = std::fs::read_to_string("/etc/services").unwrap_or_default();
    let sockets = read("/usr/sbin/netstat", &["-anW", "-p", "tcp"]).unwrap_or_default();
    detect(read("/usr/bin/id", &["-un"])?.trim(), &read("/sbin/ifconfig", &["-a"])?, &job, &services, &sockets)
}
#[cfg(test)]
#[test]
#[ignore = "仅用于开启远程登录的本机"]
fn current_mac_listeners() {
    let rows = connections().unwrap();
    assert!(!rows.is_empty());
    for row in rows {
        println!("{} {}", row["kind"], row["command"].as_str().unwrap().split('@').next().unwrap())
    }
}
static CHANGE: Mutex<()> = Mutex::new(());
fn override_state(output: &str) -> Option<bool> {
    output.lines().find_map(|line| {
        let (label, value) = line.split_once("=>")?;
        if label.trim().trim_matches('"') != "com.openssh.sshd" {
            return None;
        }
        match value.trim() {
            "enabled" => Some(true),
            "disabled" => Some(false),
            _ => None,
        }
    })
}
fn permit(action: &str, current: Option<bool>, controlled: bool) -> bool {
    !controlled && matches!((action, current), ("start", Some(false)) | ("stop", Some(true)))
}
fn status() -> Option<bool> {
    let service = Command::new("/bin/launchctl").args(["print", "system/com.openssh.sshd"]).output().ok()?;
    if service.status.success() {
        return Some(true);
    }
    let config = Command::new("/bin/launchctl").args(["print-disabled", "system"]).output().ok()?;
    if config.status.success() && override_state(&String::from_utf8_lossy(&config.stdout)) == Some(false) {
        Some(false)
    } else {
        None
    }
}
pub fn run(action: &str, controlled: bool) -> Result<Option<bool>, String> {
    if action == "status" {
        return Ok(status());
    }
    let _lock = CHANGE.try_lock().map_err(|_| ppdesk_core::i18n::pick("正在处理系统请求", "A system request is already in progress"))?;
    if !permit(action, status(), controlled) {
        return Err(ppdesk_core::i18n::pick(
            "请结束远程协助后在本机重新检测",
            "End the remote session, then check again on this computer.",
        )
        .into());
    }
    // 固定命令，不将网页参数插入脚本。系统授权取消后不再重试。
    let script = if action == "start" {
        r#"do shell script "/usr/sbin/systemsetup -setremotelogin on" with administrator privileges"#
    } else {
        r#"do shell script "/usr/sbin/systemsetup -f -setremotelogin off" with administrator privileges"#
    };
    let result = Command::new("/usr/bin/osascript").args(["-e", script]).output().map_err(|e| e.to_string())?;
    if !result.status.success() && String::from_utf8_lossy(&result.stderr).contains("(-128)") {
        return Err(ppdesk_core::i18n::pick("已取消管理员授权", "Administrator authorization was canceled").into());
    }
    let expected = Some(action == "start");
    for _ in 0..6 {
        if status() == expected {
            return Ok(expected);
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    Err("mac-ssh-settings-required".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_exact_remote_login_override() {
        assert_eq!(override_state("\t\"com.openssh.sshd\" => disabled\n"), Some(false));
        assert_eq!(override_state("\"com.openssh.sshd\" => enabled"), Some(true));
        assert_eq!(override_state("\"another.sshd\" => enabled"), None);
    }
    #[test]
    fn only_explicit_local_state_changes() {
        assert!(permit("start", Some(false), false));
        assert!(permit("stop", Some(true), false));
        assert!(!permit("start", Some(false), true));
        assert!(!permit("start", Some(true), false));
        assert!(!permit("stop", None, false));
        assert!(!permit("anything", Some(false), false));
    }
}

#[cfg(test)]
mod connection_tests {
    use super::*;
    const IPS: &str = "en0: flags=
 inet 192.168.1.2 netmask abc
 inet6 fe80::1%en0 prefixlen 64
 inet6 2408:abcd::1 prefixlen 64
 inet6 2408:abcd::2 prefixlen 64 temporary
utun1: flags=
 inet 198.18.0.1
";
    #[test]
    fn detects_numeric_and_named_ports_and_ipv6() {
        let result = detect(
            "alice",
            IPS,
            "service name = ssh\nservice name = 2202",
            "ssh 22/tcp",
            "tcp4 0 0 *.2202 *.* LISTEN\ntcp6 0 0 *.22 *.* LISTEN",
        )
        .unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0]["command"], "ssh -p 2202 alice@192.168.1.2");
        assert_eq!(result[1]["command"], "ssh -p 22 alice@2408:abcd::1");
        assert_eq!(result[1]["kind"], "public6");
    }
    #[test]
    fn excludes_unrelated_and_local_only_listeners() {
        for line in ["tcp4 0 0 127.0.0.1.22 *.* LISTEN", "tcp4 0 0 *.8080 *.* LISTEN", "tcp4 0 0 *.22 *.* ESTABLISHED"] {
            assert!(detect("alice", IPS, "service name = 22", "", line).unwrap().is_empty());
        }
        for user in ["", "-option", "a;id", "a b"] {
            assert!(detect(user, IPS, "service name = 22", "", "tcp4 0 0 *.22 *.* LISTEN").is_err());
        }
    }
}
