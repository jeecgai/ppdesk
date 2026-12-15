//! Windows 自带的 OpenSSH Server：只管理可选组件和当前运行状态，不写授权文件。
#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Missing,
    Stopped,
    Running,
    Pending,
}
fn allowed(state: Status, action: &str, controlled: bool) -> bool {
    !controlled && matches!((state, action), (Status::Missing, "install") | (Status::Stopped, "start") | (Status::Running, "stop"))
}
fn operation(action: &str) -> Option<(&'static str, &'static str)> {
    match action {
        "install" => Some(("dism.exe", "/Online /Add-Capability /CapabilityName:OpenSSH.Server~~~~0.0.1.0 /NoRestart")),
        "start" => Some(("sc.exe", "start sshd")),
        "stop" => Some(("sc.exe", "stop sshd")),
        _ => None,
    }
}

/// sshd_config 里生效的 Port（未写就是 22）；只看 Match 段之前的全局设置
fn config_ports(config: &str) -> Vec<u16> {
    let mut ports = Vec::new();
    for line in config.lines() {
        let mut f = line.split_whitespace();
        match f.next().map(|k| k.to_ascii_lowercase()) {
            Some(k) if k == "match" => break,
            Some(k) if k == "port" => {
                if let Some(p) = f.next().and_then(|v| v.parse::<u16>().ok()).filter(|p| *p != 0) {
                    if !ports.contains(&p) {
                        ports.push(p);
                    }
                }
            }
            _ => {}
        }
    }
    if ports.is_empty() {
        ports.push(22);
    }
    ports
}
/// 地址分类，与 macOS 的「如何连接」一致：lan / public4 / public6，其余不列
fn kind(ip: std::net::IpAddr) -> Option<&'static str> {
    use std::net::IpAddr;
    match ip {
        IpAddr::V4(v) if v.is_private() => Some("lan"),
        IpAddr::V4(v)
            if !v.is_loopback()
                && !v.is_link_local()
                && !v.is_documentation()
                && !matches!(v.octets(), [0 | 224..=255, ..] | [100, 64..=127, ..] | [198, 18 | 19, ..] | [192, 0, 0, _]) =>
        {
            Some("public4")
        }
        IpAddr::V6(v) if v.segments()[0] & 0xe000 == 0x2000 && v.segments()[..2] != [0x2001, 0xdb8] => Some("public6"),
        _ => None,
    }
}
/// 账户名写进 ssh 命令：域账户用 域\用户；含空格等特殊字符时加引号
fn login(user: &str, domain: &str, computer: &str) -> Option<String> {
    let user = user.trim();
    if user.is_empty() || user.starts_with('-') || user.chars().any(|c| c.is_control() || "\"'`$;&|<>".contains(c)) {
        return None;
    }
    let name = if !domain.is_empty() && !domain.eq_ignore_ascii_case(computer) { format!("{domain}\\{user}") } else { user.to_string() };
    Some(if name.chars().all(|c| c.is_alphanumeric() || "._-".contains(c)) { name } else { format!("\"{name}\"") })
}
fn rows(
    login: &str,
    addrs: &[std::net::IpAddr],
    ports: &[u16],
    listening: impl Fn(std::net::IpAddr, u16) -> bool,
) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    for &ip in addrs {
        let Some(kind) = kind(ip) else { continue };
        for &port in ports {
            if !listening(ip, port) {
                continue;
            }
            let host = format!("{login}@{ip}");
            let command = if port == 22 { format!("ssh {host}") } else { format!("ssh -p {port} {host}") };
            let row = serde_json::json!({"kind": kind, "command": command});
            if !out.contains(&row) {
                out.push(row);
            }
        }
    }
    out.sort_by_key(|v| v["kind"] != "lan");
    out
}

#[cfg(windows)]
pub mod native {
    use super::*;
    use std::{io::Error, ptr::null, sync::Mutex};
    use windows_sys::{
        core::w,
        Win32::{
            Foundation::*,
            System::{
                Services::*,
                SystemInformation::GetSystemDirectoryW,
                Threading::{GetExitCodeProcess, WaitForSingleObject},
            },
            UI::Shell::*,
        },
    };
    static CHANGE: Mutex<()> = Mutex::new(());
    pub fn status() -> Result<Status, String> {
        // SAFETY: 本机服务管理器、只读句柄；在关闭句柄前保存错误码。
        unsafe {
            let manager = OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT);
            if manager.is_null() {
                return Err(Error::last_os_error().to_string());
            }
            let service = OpenServiceW(manager, w!("sshd"), SERVICE_QUERY_STATUS);
            let err = GetLastError();
            CloseServiceHandle(manager);
            if service.is_null() {
                return if err == ERROR_SERVICE_DOES_NOT_EXIST {
                    Ok(Status::Missing)
                } else {
                    Err(Error::from_raw_os_error(err as i32).to_string())
                };
            }
            let mut info = SERVICE_STATUS::default();
            let ok = QueryServiceStatus(service, &mut info);
            let err = Error::last_os_error();
            CloseServiceHandle(service);
            if ok == 0 {
                return Err(err.to_string());
            }
            Ok(match info.dwCurrentState {
                SERVICE_RUNNING => Status::Running,
                SERVICE_STOPPED => Status::Stopped,
                _ => Status::Pending,
            })
        }
    }
    pub fn change(action: &str, controlled: bool) -> Result<Status, String> {
        let _guard =
            CHANGE.try_lock().map_err(|_| ppdesk_core::i18n::pick("已有操作正在进行", "Another operation is already in progress"))?;
        if !allowed(status()?, action, controlled) {
            return Err(ppdesk_core::i18n::pick(
                "请结束远程控制后在本机刷新状态再操作",
                "End the remote control, then refresh the status on this computer before trying again.",
            )
            .into());
        }
        let (exe, args) = operation(action).ok_or(ppdesk_core::i18n::pick("操作无效", "Invalid operation"))?;
        let code = elevated(exe, args)?;
        if code == 3010 {
            return Err(ppdesk_core::i18n::pick(
                "组件已安装，请重启 Windows 后再检测",
                "The component is installed. Restart Windows, then check again.",
            )
            .into());
        }
        if code != 0 {
            return Err(format!(
                "{}{code:08X}{}",
                ppdesk_core::i18n::pick("Windows 操作失败（0x", "Windows operation failed (0x"),
                ppdesk_core::i18n::pick(
                    "）。请检查系统版本、Windows 更新和管理员权限。",
                    "). Check the Windows version, Windows Update and administrator rights."
                )
            ));
        }
        for _ in 0..40 {
            let s = status()?;
            if matches!(
                (action, s),
                ("install", Status::Running | Status::Stopped) | ("start", Status::Running) | ("stop", Status::Stopped)
            ) {
                return Ok(s);
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        Err(ppdesk_core::i18n::pick(
            "服务尚未达到目标状态，请稍后刷新或检查系统服务设置",
            "The service has not reached the target state. Refresh later or check the system service settings.",
        )
        .into())
    }
    /// 「如何连接」：本机网卡地址 × sshd 端口，只列本机确实连得上的组合
    pub fn connections() -> Result<Vec<serde_json::Value>, String> {
        if status()? != Status::Running {
            return Err(ppdesk_core::i18n::pick("系统 SSH 服务未运行", "The system SSH service is not running").into());
        }
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let login = super::login(&env("USERNAME"), &env("USERDOMAIN"), &env("COMPUTERNAME"))
            .ok_or(ppdesk_core::i18n::pick("无法生成当前账户的 SSH 命令", "Could not build the SSH command for the current account"))?;
        let dir = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
        let ports = super::config_ports(&std::fs::read_to_string(format!(r"{dir}\ssh\sshd_config")).unwrap_or_default());
        let listening = |ip: std::net::IpAddr, port: u16| {
            std::net::TcpStream::connect_timeout(&(ip, port).into(), std::time::Duration::from_millis(300)).is_ok()
        };
        Ok(super::rows(&login, &adapter_addrs(), &ports, listening))
    }
    /// 有默认网关、已连通的网卡上的地址（Hyper-V / WSL 等内部虚拟网卡没有网关，排除）；跳过 IPv6 临时地址
    fn adapter_addrs() -> Vec<std::net::IpAddr> {
        use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
        use windows_sys::Win32::{
            NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp},
            Networking::WinSock::*,
        };
        let mut out = Vec::new();
        let mut size: u32 = 32 * 1024;
        let mut buf: Vec<u64> = Vec::new();
        // SAFETY: 按系统返回的长度分配 8 字节对齐的缓冲区；只在缓冲区存活期间读取链表
        unsafe {
            for _ in 0..3 {
                buf = vec![0u64; (size as usize).div_ceil(8)];
                let r = GetAdaptersAddresses(
                    AF_UNSPEC as u32,
                    GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER,
                    null(),
                    buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH,
                    &mut size,
                );
                if r == ERROR_BUFFER_OVERFLOW {
                    continue;
                }
                if r != 0 {
                    return out;
                }
                break;
            }
            let mut a = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
            while !a.is_null() {
                let ad = &*a;
                if ad.OperStatus == IfOperStatusUp
                    && ad.IfType != IF_TYPE_SOFTWARE_LOOPBACK
                    && ad.IfType != IF_TYPE_TUNNEL
                    && !ad.FirstGatewayAddress.is_null()
                {
                    let mut u = ad.FirstUnicastAddress;
                    while !u.is_null() {
                        let ua = &*u;
                        let sa = ua.Address.lpSockaddr;
                        if !sa.is_null() && ua.DadState == IpDadStatePreferred {
                            match (*sa).sa_family {
                                AF_INET => {
                                    let v = &*(sa as *const SOCKADDR_IN);
                                    out.push(IpAddr::V4(Ipv4Addr::from(u32::from_be(v.sin_addr.S_un.S_addr))));
                                }
                                AF_INET6 if ua.SuffixOrigin != NlsoRandom => {
                                    let v = &*(sa as *const SOCKADDR_IN6);
                                    out.push(IpAddr::V6(Ipv6Addr::from(v.sin6_addr.u.Byte)));
                                }
                                _ => {}
                            }
                        }
                        u = ua.Next;
                    }
                }
                a = ad.Next;
            }
        }
        out
    }
    /// 以管理员身份运行指定程序（本程序自己，用于写管理员授权文件），等它结束并返回退出码
    pub fn elevated_path(exe: &std::path::Path, args: &str) -> Result<u32, String> {
        use std::os::windows::ffi::OsStrExt;
        let file: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
        let dir: Vec<u16> = exe.parent().map(|d| d.as_os_str().encode_wide().chain([0]).collect()).unwrap_or_else(|| vec![0]);
        run_as(&file, &dir, args)
    }
    fn elevated(exe: &str, args: &str) -> Result<u32, String> {
        // SAFETY: 固定系统目录、固定参数，不经过 shell；缓冲区在调用返回前有效。
        let (file, dir) = unsafe {
            let mut dir = [0u16; 512];
            let n = GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) as usize;
            if n == 0 || n >= dir.len() {
                return Err(ppdesk_core::i18n::pick("无法定位系统目录", "Could not locate the system folder").into());
            }
            let file: Vec<_> = dir[..n].iter().copied().chain(format!("\\{exe}\0").encode_utf16()).collect();
            (file, dir[..n].iter().copied().chain([0]).collect::<Vec<u16>>())
        };
        run_as(&file, &dir, args)
    }
    fn run_as(file: &[u16], dir: &[u16], args: &str) -> Result<u32, String> {
        // SAFETY: 路径和参数缓冲区以 NUL 结尾，在调用返回前有效；不经过 shell。
        unsafe {
            let params: Vec<_> = args.encode_utf16().chain([0]).collect();
            let mut req = SHELLEXECUTEINFOW {
                cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
                fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
                lpVerb: w!("runas"),
                lpFile: file.as_ptr(),
                lpDirectory: dir.as_ptr(),
                lpParameters: params.as_ptr(),
                nShow: 1,
                ..Default::default()
            };
            if ShellExecuteExW(&mut req) == 0 {
                let err = GetLastError();
                return Err(if err == ERROR_CANCELLED {
                    (ppdesk_core::i18n::pick("已取消管理员授权", "Administrator authorization was canceled")).into()
                } else {
                    Error::from_raw_os_error(err as i32).to_string()
                });
            }
            if req.hProcess.is_null() {
                return Err(ppdesk_core::i18n::pick(
                    "无法跟踪系统操作，请稍后刷新",
                    "Could not track the system operation. Refresh later.",
                )
                .into());
            }
            let mut code = 0;
            let done = WaitForSingleObject(req.hProcess, 900_000) == WAIT_OBJECT_0 && GetExitCodeProcess(req.hProcess, &mut code) != 0;
            CloseHandle(req.hProcess);
            if !done {
                return Err(ppdesk_core::i18n::pick(
                    "无法确认结果，系统任务可能仍在运行，请稍后刷新",
                    "Could not confirm the result. The system task may still be running. Refresh later.",
                )
                .into());
            }
            Ok(code)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actions_are_bound_to_the_detected_state() {
        for (state, action) in [(Status::Missing, "install"), (Status::Stopped, "start"), (Status::Running, "stop")] {
            for request in ["install", "start", "stop", "start other", "", "auto"] {
                assert_eq!(allowed(state, request, false), action == request);
                assert!(!allowed(state, request, true));
            }
        }
        for request in ["install", "start", "stop"] {
            assert!(!allowed(Status::Pending, request, false));
        }
    }
    #[test]
    fn connection_commands() {
        assert_eq!(config_ports("#Port 2222\nPort 2200\nport 2201\nMatch Group x\n Port 9"), vec![2200, 2201]);
        assert_eq!(config_ports(""), vec![22]);
        assert_eq!(login("admin", "PC1", "pc1").as_deref(), Some("admin"));
        assert_eq!(login("张三", "PC1", "PC1").as_deref(), Some("张三"));
        assert_eq!(login("John Smith", "PC1", "PC1").as_deref(), Some("\"John Smith\""));
        assert_eq!(login("bob", "CORP", "PC1").as_deref(), Some("\"CORP\\bob\""));
        assert!(login("-oProxy", "", "").is_none() && login("a\"b", "", "").is_none() && login("", "", "").is_none());
        let ips: Vec<std::net::IpAddr> =
            ["192.168.1.188", "172.20.0.1", "8.8.4.4", "2408::1", "fe80::1", "127.0.0.1"].iter().map(|s| s.parse().unwrap()).collect();
        let r = rows("admin", &ips, &[22, 2222], |ip, port| port == 22 && ip.to_string() != "172.20.0.1");
        let cmds: Vec<&str> = r.iter().map(|v| v["command"].as_str().unwrap()).collect();
        assert_eq!(cmds, ["ssh admin@192.168.1.188", "ssh admin@8.8.4.4", "ssh admin@2408::1"]);
        assert_eq!(r[2]["kind"], "public6");
    }
    #[test]
    fn never_overwrite_installation_or_change_startup_mode() {
        assert_eq!(operation("start"), Some(("sc.exe", "start sshd")));
        assert_eq!(operation("stop"), Some(("sc.exe", "stop sshd")));
        let (program, args) = operation("install").unwrap();
        assert_eq!(program, "dism.exe");
        assert!(args.contains("OpenSSH.Server~~~~0.0.1.0"));
        assert!(args.contains("/NoRestart"));
        assert!(operation("install /other").is_none());
    }
}
