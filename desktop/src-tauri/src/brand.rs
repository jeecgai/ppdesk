//! 发布名与标识（SPEC-RS §19）：PPDesk PP远程 要和已安装的 Electron 版 **并存、互不覆盖**，
//! 所以产品名、Bundle ID、可执行文件名、用户数据目录都和 Electron 版不同。
//!
//! 由这里的名字派生、与 Electron 版不冲突的东西：
//! - mac：`/Applications/PP远程 Rust.app`、CFBundleIdentifier、屏幕录制 / 辅助功能授权（TCC 按 Bundle ID 单独记）、
//!   WKWebView 数据（~/Library/WebKit、~/Library/Caches 按 Bundle ID）、单实例锁（/tmp/<identifier>_…_si.sock）；
//! - Windows：NSIS 安装目录 `%LOCALAPPDATA%\PP远程 Rust`、卸载项 `HKCU\…\Uninstall\PP远程 Rust`、
//!   开始菜单 / 桌面快捷方式名、AppUserModelID、单实例互斥量（`<identifier>-sim`）、进程名 `PPDeskRS.exe`；
//! - 两个平台：用户数据目录 `<系统配置目录>/<identifier>`（设备 ID、配置、日志、WebView2 数据都在里面，
//!   与 Electron 版的 `PP远程` 目录分开；从 Electron 版升级时第一次启动复制它的 config.json，设备 ID 不变，见 [`import_electron_config`]）；NSIS 卸载时勾选「删除应用数据」删的也正是这个目录。
//!
//! 0.2.1 起产品名从「PP远程 Rust预览版」改为「PP远程 Rust」；0.2.10 起 Rust 版成为主推版本，产品名改为
//! 「PPDesk PP远程」（英文名在前，与组织命名规范一致，不再带 Rust 后缀）。identifier、可执行文件名、
//! 用户数据目录**都不变**（已授权的屏幕录制 / 辅助功能、设备 ID、配置照旧）；Windows 安装时由 `windows/hooks.nsh`
//! 静默卸载旧名字的安装（不删数据，见 [`LEGACY_PRODUCT_NAMES`]），mac 上旧的「PP远程 Rust.app」请用户自己删掉。
//!
//! 不注册 URL scheme、不建计划任务；开机自启默认关，打开后写 HKCU Run 值「PPDesk PP远程」/ mac LaunchAgent `<identifier>.plist`（见 autostart.rs）。
//! 这里的常量必须与 tauri.conf.json 一致（单测核对）。
use std::path::{Path, PathBuf};

/// tauri.conf.json 的 productName：mac 的 .app 名 / CFBundleName、Windows 安装目录与快捷方式名
/// （保持 PPDesk PP远程 不动：安装目录/卸载项/快捷方式都按它，改名会再迁移一次、且和 Electron 版撞名）
pub const PRODUCT_NAME: &str = "PPDesk PP远程";
/// 界面上显示的产品名（用户定：PP远程 中文名为主）：菜单栏、窗口标题、托盘、授权提示里都用它；
/// 英文名 PPDesk 只作小字副名（侧栏 / 关于）
pub const DISPLAY_NAME: &str = "PP远程";
/// 英文界面显示的产品名
pub const DISPLAY_NAME_EN: &str = "PPDesk";

/// 当前界面语言下显示的产品名（窗口标题、菜单栏、托盘、对话框）
pub fn display_name() -> &'static str {
    ppdesk_core::i18n::pick(DISPLAY_NAME, DISPLAY_NAME_EN)
}
/// 用过的旧产品名（Windows 安装目录 / 卸载项 / 快捷方式 / 自启项用过它们，升级时清理）：
/// 0.2.0「PP远程 Rust预览版」、0.2.1–0.2.9「PP远程 Rust」
#[allow(dead_code)]
pub const LEGACY_PRODUCT_NAMES: [&str; 2] = ["PP远程 Rust预览版", "PP远程 Rust"];
/// 0.2.0 的产品名（单测用）
#[allow(dead_code)]
pub const LEGACY_PRODUCT_NAME: &str = LEGACY_PRODUCT_NAMES[0];
/// tauri.conf.json 的 identifier（Bundle ID）
pub const IDENTIFIER: &str = "dev.prompt2app.ppdesk.rs";
/// tauri.conf.json 的 mainBinaryName：安装后的进程名（mac `PPDeskRS`，Windows `PPDeskRS.exe`；Clash 直连规则按它写）。
/// 开发构建的进程名仍是 cargo 包名 `ppdesk`，所以程序里不用它，只在单测里核对
#[allow(dead_code)]
pub const MAIN_BINARY: &str = "PPDeskRS";
/// 用户数据目录名：与 identifier 相同（Tauri 的 app_config_dir 约定；NSIS 卸载「删除应用数据」删 `%APPDATA%\<identifier>`）
pub const DATA_DIR_NAME: &str = IDENTIFIER;

/// 界面上显示的版本（主界面角落、「关于」、上报给信令服务器的 version，≤ 32 字符）。
/// 0.2.10 起不再带「Rust」后缀（这是主推版本，不是预览）
pub fn display_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// 默认用户数据目录：`<系统配置目录>/<DATA_DIR_NAME>`（mac `~/Library/Application Support/…`，Windows `%APPDATA%\…`）
pub fn default_user_data(config_dir: &Path) -> PathBuf {
    config_dir.join(DATA_DIR_NAME)
}

/// Electron 版的用户数据目录名（Electron 按 productName「PP远程」取 userData）
pub const ELECTRON_DATA_DIR_NAME: &str = "PP远程";

/// 从 Electron 版升级（LHZP-3645）：Rust 版还没有自己的 config.json、Electron 版的有，就复制过来，
/// 设备 ID、deviceKey、设备名、历史设备、设置都沿用，升级后 ID 不变（`enc:` 的固定密码 / 记住的密码 Rust 版解不开，读取时丢弃）。
/// 只在第一次启动时发生：已经有 config.json 的（包括之前升级时已经换了新 ID 的）不动。返回导入的设备 ID
pub fn import_electron_config(config_dir: &Path, user_data: &Path) -> Option<String> {
    let dst = user_data.join("config.json");
    if dst.exists() {
        return None;
    }
    let src = config_dir.join(ELECTRON_DATA_DIR_NAME).join("config.json");
    let text = std::fs::read_to_string(&src).ok()?;
    let id = serde_json::from_str::<serde_json::Value>(&text).ok()?.get("deviceId")?.as_str()?.to_string();
    if let Err(e) = std::fs::create_dir_all(user_data).and_then(|_| std::fs::write(&dst, &text)) {
        log::warn!("[main] 导入旧版 PP远程 的配置失败 {e}");
        return None;
    }
    log::info!("[main] 已导入旧版 PP远程 的配置（{}），设备 ID {id}", src.display());
    Some(id)
}

/// Electron 版是否还装着（导入后两版共用一个 ID，同时运行会互相挤下线，需要提示卸载）
pub fn electron_installed() -> bool {
    let mut apps: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "macos") {
        apps.push(PathBuf::from("/Applications/PP远程.app"));
        if let Some(h) = dirs::home_dir() {
            apps.push(h.join("Applications/PP远程.app"));
        }
    } else if let Some(l) = dirs::data_local_dir() {
        // electron-builder 按用户安装的一键安装包：%LOCALAPPDATA%\Programs\<产品名或包名>\PP远程.exe
        for d in [ELECTRON_DATA_DIR_NAME, "ppdesk"] {
            apps.push(l.join("Programs").join(d).join("PP远程.exe"));
        }
    }
    apps.iter().any(|p| p.exists())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Electron 版（根目录 package.json 的 build 段）用的名字：Rust 版一个都不能撞
    const ELECTRON_PRODUCT: &str = "PP远程";
    const ELECTRON_APP_ID: &str = "dev.prompt2app.ppdesk";

    fn read(rel: &str) -> String {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("读 {} 失败：{e}", p.display()))
    }

    fn tauri_conf() -> Value {
        serde_json::from_str(&read("tauri.conf.json")).unwrap()
    }

    #[test]
    fn consts_match_tauri_conf() {
        let c = tauri_conf();
        assert_eq!(c["productName"], PRODUCT_NAME);
        assert_eq!(c["identifier"], IDENTIFIER);
        assert_eq!(c["mainBinaryName"], MAIN_BINARY);
        assert_eq!(c["version"], env!("CARGO_PKG_VERSION"), "tauri.conf.json 与 Cargo 版本号一致");
    }

    #[test]
    fn differs_from_electron() {
        let pkg: Value = serde_json::from_str(&read("../../package.json")).unwrap();
        let b = &pkg["build"];
        assert_eq!(b["appId"], ELECTRON_APP_ID, "Electron 版的 appId 变了，更新本测试");
        assert_eq!(b["productName"], ELECTRON_PRODUCT, "Electron 版的 productName 变了，更新本测试");
        let nsis_short = b["nsis"]["shortcutName"].as_str().unwrap_or(ELECTRON_PRODUCT);
        for (what, rs) in [("productName", PRODUCT_NAME), ("identifier", IDENTIFIER), ("mainBinaryName", MAIN_BINARY)] {
            for el in [ELECTRON_PRODUCT, ELECTRON_APP_ID, nsis_short, "PPDesk", "ppdesk"] {
                assert!(!rs.eq_ignore_ascii_case(el), "{what} = {rs} 与 Electron 版的 {el} 相同");
            }
        }
        // Bundle ID 不能是 Electron 的前缀扩展之外的同名（单实例 / TCC / WebKit 数据都按它）
        assert_ne!(IDENTIFIER, ELECTRON_APP_ID);
        assert_ne!(DATA_DIR_NAME, ELECTRON_PRODUCT);
    }

    /// LHZP-3645：从 Electron 版升级时第一次启动沿用它的 config.json；Rust 版已有自己的就不动
    #[test]
    fn import_electron_config_only_once() {
        let base = std::env::temp_dir().join(format!("ppdesk-import-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let el = base.join(ELECTRON_DATA_DIR_NAME);
        let rs = default_user_data(&base);
        // 两边都没有：什么也不做
        assert_eq!(import_electron_config(&base, &rs), None);
        assert!(!rs.join("config.json").exists());
        // 只有 Electron 的：原样复制，返回它的 ID
        std::fs::create_dir_all(&el).unwrap();
        let old = r#"{"deviceId":"163678864","deviceKey":"0123456789abcdef0123456789abcdef","deviceName":"Tomato","devices":[]}"#;
        std::fs::write(el.join("config.json"), old).unwrap();
        assert_eq!(import_electron_config(&base, &rs).as_deref(), Some("163678864"));
        assert_eq!(std::fs::read_to_string(rs.join("config.json")).unwrap(), old);
        // Rust 版已有自己的（之前升级时已换了新 ID）：不再覆盖
        let mine = r#"{"deviceId":"948253737"}"#;
        std::fs::write(rs.join("config.json"), mine).unwrap();
        assert_eq!(import_electron_config(&base, &rs), None);
        assert_eq!(std::fs::read_to_string(rs.join("config.json")).unwrap(), mine);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn user_data_dir_is_separate() {
        let base = Path::new("/cfg");
        let d = default_user_data(base);
        assert_eq!(d, base.join("dev.prompt2app.ppdesk.rs"));
        assert_ne!(d, base.join(ELECTRON_PRODUCT), "不能与 Electron 版共用 userData");
    }

    #[test]
    fn display_version_fits_signal_limit() {
        let v = display_version();
        assert_eq!(v, env!("CARGO_PKG_VERSION"));
        assert!(!v.contains("预览") && !v.contains("Rust"), "0.2.10 起是主推版本，不带预览 / Rust 后缀：{v}");
        assert!(v.chars().count() <= 32, "信令服务器 version 最多 32 字符：{v}");
    }

    #[test]
    fn bundle_conf_is_side_by_side() {
        let c = tauri_conf();
        let b = &c["bundle"];
        // 第三方声明与许可证打进安装包
        assert_eq!(b["resources"]["../THIRD_PARTY_NOTICES.txt"], "THIRD_PARTY_NOTICES.txt");
        assert_eq!(b["resources"]["../../LICENSE"], "LICENSE");
        // Windows：每用户安装；没装 WebView2 的机器也能装（引导器）
        assert_eq!(b["windows"]["nsis"]["installMode"], "currentUser");
        let wv = b["windows"]["webviewInstallMode"]["type"].as_str().unwrap();
        assert!(wv == "embedBootstrapper" || wv == "downloadBootstrapper", "webviewInstallMode = {wv}");
        // 不设 licenseFile：设了 dmg 会带「软件许可协议」点击同意（hdiutil 静默挂载也被拦）、NSIS 多一页，与 Electron 版不一致；
        // AGPL 不是要用户同意的协议，LICENSE 作为资源文件随包附带
        assert!(b.get("licenseFile").is_none(), "不要设 bundle.licenseFile");
        // 不注册 URL scheme（没有 deep-link 插件配置）
        assert!(c.get("plugins").and_then(|p| p.get("deep-link")).is_none());
    }

    #[test]
    fn display_name_is_chinese_primary() {
        assert_eq!(DISPLAY_NAME, "PP远程");
        assert!(!DISPLAY_NAME.contains("Rust") && !DISPLAY_NAME.contains("预览"));
    }

    #[test]
    fn no_preview_wording() {
        assert!(!PRODUCT_NAME.contains("预览") && !PRODUCT_NAME.contains("Rust"), "0.2.10 起产品名是「PPDesk PP远程」");
        let c = tauri_conf();
        assert!(!c["bundle"]["shortDescription"].as_str().unwrap_or("").contains("预览"));
        assert!(!read("Info.plist").contains("预览"), "Info.plist 的用途说明不要再写预览版");
    }

    #[test]
    fn nsis_hook_migrates_legacy_install() {
        // 旧名字的安装（%LOCALAPPDATA%\PP远程 Rust预览版 / PP远程 Rust）升级时要清理，否则开始菜单 / 卸载项里会有两个
        let nsh = read("windows/hooks.nsh");
        for n in LEGACY_PRODUCT_NAMES {
            assert!(nsh.contains(n), "hooks.nsh 要处理旧产品名 {n}");
            assert_ne!(n, PRODUCT_NAME);
        }
    }

    /// macOS 权限说明的中英文（Resources/<语言>.lproj/InfoPlist.strings）：中文与 Info.plist 默认值一致，英文四条都在
    #[test]
    fn info_plist_localized() {
        let plist = read("Info.plist");
        let keys = [
            "NSScreenCaptureUsageDescription",
            "NSAppleEventsUsageDescription",
            "NSAccessibilityUsageDescription",
            "NSLocalNetworkUsageDescription",
        ];
        let value = |text: &str, key: &str| -> Option<String> {
            let prefix = format!("\"{key}\" = \"");
            let i = text.find(&prefix)? + prefix.len();
            Some(text[i..i + text[i..].find("\";")?].to_string())
        };
        let zh = read("macos/zh-Hans.lproj/InfoPlist.strings");
        let en = read("macos/en.lproj/InfoPlist.strings");
        for key in keys {
            let i = plist.find(key).unwrap_or_else(|| panic!("Info.plist 缺 {key}"));
            let s = &plist[i..];
            let default = &s[s.find("<string>").unwrap() + 8..s.find("</string>").unwrap()];
            assert_eq!(value(&zh, key).as_deref(), Some(default), "zh-Hans 的 {key} 要与 Info.plist 一致");
            let e = value(&en, key).unwrap_or_else(|| panic!("en 缺 {key}"));
            assert!(e.starts_with(DISPLAY_NAME_EN) && !e.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "en 的 {key}：{e}");
        }
        assert!(
            plist.contains("<string>zh-Hans</string>") && plist.contains("<string>en</string>"),
            "Info.plist 要声明 CFBundleLocalizations"
        );
        let files = tauri_conf()["bundle"]["macOS"]["files"].as_object().cloned().unwrap_or_default();
        for lang in ["zh-Hans", "en"] {
            let src = files
                .get(&format!("Resources/{lang}.lproj/InfoPlist.strings"))
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| panic!("tauri.conf.json 缺 {lang}"));
            read(src);
        }
    }

    #[test]
    fn info_plist_uses_new_name() {
        let plist = read("Info.plist");
        for key in ["NSScreenCaptureUsageDescription", "NSAccessibilityUsageDescription", "NSAppleEventsUsageDescription"] {
            let i = plist.find(key).unwrap_or_else(|| panic!("Info.plist 缺 {key}"));
            let s = &plist[i..];
            let text = &s[s.find("<string>").unwrap() + 8..s.find("</string>").unwrap()];
            assert!(text.starts_with(DISPLAY_NAME), "{key} 应以「{DISPLAY_NAME}」开头（用户定中文名为主）：{text}");
        }
        assert!(!plist.contains("CFBundleIdentifier"), "Bundle ID 由 tauri.conf.json 决定，Info.plist 不要覆盖");
    }
}
