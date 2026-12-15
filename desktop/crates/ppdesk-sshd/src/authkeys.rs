//! 把 PP远程 的配对公钥同步进系统 OpenSSH 的 authorized_keys。
//!
//! 只管带 [`MARK`] 标记的行：用户自己的行原样保留（顺序、注释、空行都不动），我们的行每次整体重写。
//! 临时授权写 `expiry-time`（OpenSSH 7.7+，Windows 自带的 OpenSSH 和 macOS 都支持），到期后 sshd 自己拒绝，
//! 即使 PP远程 没在运行也会失效；App 运行时也会把过期的行删掉。

use crate::trust::TrustEntry;
use std::path::Path;

/// 注释里的标记，识别哪些行是 PP远程 写的
pub const MARK: &str = "ppdesk-trust";

/// 一行授权：`[expiry-time="YYYYMMDDHHMM"] ssh-ed25519 AAAA… ppdesk-trust`
/// `local_expiry` 把毫秒时间戳转成本机时区的 YYYYMMDDHHMM（sshd 按系统时区解释，不带 Z 兼容 9.1 以前的版本）
pub fn line(e: &TrustEntry, local_expiry: &dyn Fn(u64) -> String) -> String {
    let key = e.public_key.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
    if e.expires_at_ms == 0 {
        format!("{key} {MARK}")
    } else {
        format!("expiry-time=\"{}\" {key} {MARK}", local_expiry(e.expires_at_ms))
    }
}

fn ours(line: &str) -> bool {
    line.split_whitespace().last() == Some(MARK)
}

/// 去掉旧的 PP远程 行，在末尾追加 `lines`；其余内容不变
pub fn merge(existing: &str, lines: &[String]) -> String {
    let crlf = existing.contains("\r\n");
    let mut out: Vec<&str> = existing.lines().filter(|l| !ours(l)).collect();
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    let mut text: Vec<String> = out.into_iter().map(str::to_owned).collect();
    text.extend(lines.iter().cloned());
    if text.is_empty() {
        return String::new();
    }
    let nl = if crlf { "\r\n" } else { "\n" };
    text.join(nl) + nl
}

/// 读出文件里现有的 PP远程 行（用来判断是否需要重写，避免没变化也弹管理员授权）
pub fn current(existing: &str) -> Vec<String> {
    existing.lines().filter(|l| ours(l)).map(|l| l.trim().to_owned()).collect()
}

/// 直接写用户自己的 authorized_keys（macOS、Windows 非管理员账户）。没有变化时不写。
pub fn sync_file(path: &Path, lines: &[String]) -> Result<bool, String> {
    let existing = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("读取 {} 失败：{e}", path.display())),
    };
    if current(&existing) == lines {
        return Ok(false);
    }
    let dir = path.parent().ok_or("无效路径")?;
    if !dir.exists() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
        }
    }
    let mut f = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    std::io::Write::write_all(f.as_file_mut(), merge(&existing, lines).as_bytes()).map_err(|e| e.to_string())?;
    f.as_file().sync_all().map_err(|e| e.to_string())?;
    f.persist(path).map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    const K1: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEB";

    fn entry(exp: u64) -> TrustEntry {
        TrustEntry { name: "张三".into(), public_key: format!("{K1} comment"), added_at_ms: 1, last_used_at_ms: 0, expires_at_ms: exp }
    }

    #[test]
    fn lines_have_mark_and_expiry() {
        let f = |_: u64| "202612141530".to_string();
        assert_eq!(line(&entry(0), &f), format!("{K1} {MARK}"));
        assert_eq!(line(&entry(5), &f), format!("expiry-time=\"202612141530\" {K1} {MARK}"));
    }

    #[test]
    fn merge_keeps_user_lines_and_replaces_ours() {
        let old = format!("# mine\nssh-rsa AAAAB3 me@laptop\n\n{K1} {MARK}\nssh-ed25519 AAAAother other\n");
        let new = merge(&old, &[format!("{K1} {MARK}"), format!("expiry-time=\"1\" {K1} {MARK}")]);
        assert_eq!(
            new,
            format!("# mine\nssh-rsa AAAAB3 me@laptop\n\nssh-ed25519 AAAAother other\n{K1} {MARK}\nexpiry-time=\"1\" {K1} {MARK}\n")
        );
        // 全部撤销后只剩用户原来的内容
        assert_eq!(merge(&new, &[]), "# mine\nssh-rsa AAAAB3 me@laptop\n\nssh-ed25519 AAAAother other\n");
        assert_eq!(merge("", &[]), "");
        assert_eq!(merge("a\r\nb\r\n", &["c".into()]), "a\r\nb\r\nc\r\n");
        // 用户行的注释里碰巧有 ppdesk-trust 字样但不在末尾：不当成我们的
        assert_eq!(current("ssh-ed25519 AAAA ppdesk-trust-backup\n"), Vec::<String>::new());
    }

    #[cfg(unix)]
    #[test]
    fn sync_file_creates_and_skips_unchanged() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join(".ssh/authorized_keys");
        let l = vec![format!("{K1} {MARK}")];
        assert!(sync_file(&p, &l).unwrap());
        assert!(!sync_file(&p, &l).unwrap());
        assert!(sync_file(&p, &[]).unwrap());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "");
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
