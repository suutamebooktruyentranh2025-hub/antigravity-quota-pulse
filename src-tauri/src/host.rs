use std::path::PathBuf;
#[cfg(windows)]
use std::process::Command;
pub fn app_support_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join("AppData/Roaming"))
            .join("Antigravity Switcher")
    }
    #[cfg(not(target_os = "windows"))]
    {
        home_dir().join("Library/Application Support/Antigravity Switcher")
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn macos_launch_agent_plist(executable_path: &str) -> String {
    let escaped = executable_path
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
\t<key>Label</key>\n\
\t<string>local.antigravity.switcher</string>\n\
\t<key>ProgramArguments</key>\n\
\t<array>\n\
\t\t<string>{escaped}</string>\n\
\t</array>\n\
\t<key>RunAtLoad</key>\n\
\t<true/>\n\
</dict>\n\
</plist>\n"
    )
}
#[cfg(target_os = "macos")]
pub fn launch_at_login_enabled() -> bool {
    home_dir()
        .join("Library/LaunchAgents/local.antigravity.switcher.plist")
        .is_file()
}

#[cfg(target_os = "macos")]
pub fn set_launch_at_login(enabled: bool) -> Result<(), String> {
    let plist_path = home_dir().join("Library/LaunchAgents/local.antigravity.switcher.plist");
    if enabled {
        if let Some(parent) = plist_path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let plist = macos_launch_agent_plist(&executable.to_string_lossy());
        std::fs::write(&plist_path, plist).map_err(|error| error.to_string())
    } else if plist_path.is_file() {
        std::fs::remove_file(&plist_path).map_err(|error| error.to_string())
    } else {
        Ok(())
    }
}

#[cfg(target_os = "windows")]
pub fn launch_at_login_enabled() -> bool {
    Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "Antigravity Switcher",
        ])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[cfg(target_os = "windows")]
pub fn set_launch_at_login(enabled: bool) -> Result<(), String> {
    let run_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    if enabled {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        let quoted = format!("\"{}\"", exe.to_string_lossy());
        let status = Command::new("reg")
            .args([
                "add",
                run_key,
                "/v",
                "Antigravity Switcher",
                "/t",
                "REG_SZ",
                "/d",
                &quoted,
                "/f",
            ])
            .status()
            .map_err(|error| error.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Không cấu hình được khởi động cùng Windows.".into())
        }
    } else {
        let _ = Command::new("reg")
            .args(["delete", run_key, "/v", "Antigravity Switcher", "/f"])
            .output();
        Ok(())
    }
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
pub fn launch_at_login_enabled() -> bool {
    false
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
pub fn set_launch_at_login(_enabled: bool) -> Result<(), String> {
    Err("Hệ điều hành này chưa hỗ trợ tự động khởi động.".into())
}
fn home_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()))
}
