use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::Command;
use std::sync::Once;

fn legacy_support_dir() -> PathBuf {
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

pub fn migrate_legacy_support_dir(new_dir: &Path, legacy_dir: &Path) {
    let target_db = new_dir.join("snapshots.sqlite");
    let legacy_db = legacy_dir.join("snapshots.sqlite");
    if target_db.exists() || !legacy_db.is_file() {
        return;
    }
    if std::fs::create_dir_all(new_dir).is_err() {
        return;
    }
    let _ = std::fs::copy(&legacy_db, &target_db);
    let legacy_locale = legacy_dir.join("ui-locale");
    let target_locale = new_dir.join("ui-locale");
    if legacy_locale.is_file() && !target_locale.exists() {
        let _ = std::fs::copy(&legacy_locale, &target_locale);
    }
}

pub fn app_support_dir() -> PathBuf {
    let dir = {
        #[cfg(target_os = "windows")]
        {
            std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| home_dir().join("AppData/Roaming"))
                .join("QuotaPulse")
        }
        #[cfg(not(target_os = "windows"))]
        {
            home_dir().join("Library/Application Support/QuotaPulse")
        }
    };
    static MIGRATE_ONCE: Once = Once::new();
    MIGRATE_ONCE.call_once(|| {
        migrate_legacy_support_dir(&dir, &legacy_support_dir());
    });
    dir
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
\t<string>local.quotapulse.app</string>\n\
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
        .join("Library/LaunchAgents/local.quotapulse.app.plist")
        .is_file()
}

#[cfg(target_os = "macos")]
pub fn set_launch_at_login(enabled: bool) -> Result<(), String> {
    let launch_agents = home_dir().join("Library/LaunchAgents");
    let plist_path = launch_agents.join("local.quotapulse.app.plist");
    let legacy_plist = launch_agents.join("local.antigravity.switcher.plist");
    if legacy_plist.is_file() {
        let _ = std::fs::remove_file(&legacy_plist);
    }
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
            "QuotaPulse",
        ])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[cfg(target_os = "windows")]
pub fn set_launch_at_login(enabled: bool) -> Result<(), String> {
    let run_key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let _ = Command::new("reg")
        .args(["delete", run_key, "/v", "Antigravity Switcher", "/f"])
        .output();
    if enabled {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        let quoted = format!("\"{}\"", exe.to_string_lossy());
        let status = Command::new("reg")
            .args([
                "add",
                run_key,
                "/v",
                "QuotaPulse",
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
            .args(["delete", run_key, "/v", "QuotaPulse", "/f"])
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_snapshots_once_without_overwriting_existing() {
        let root = std::env::temp_dir().join(format!("quotapulse-migrate-{}", uuid::Uuid::new_v4()));
        let legacy = root.join("Antigravity Switcher");
        let current = root.join("QuotaPulse");
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::write(legacy.join("snapshots.sqlite"), b"legacy-db").unwrap();
        std::fs::write(legacy.join("ui-locale"), b"en").unwrap();

        migrate_legacy_support_dir(&current, &legacy);
        assert_eq!(std::fs::read(current.join("snapshots.sqlite")).unwrap(), b"legacy-db");
        assert_eq!(std::fs::read(current.join("ui-locale")).unwrap(), b"en");

        // Does not overwrite existing DB
        std::fs::write(current.join("snapshots.sqlite"), b"new-db").unwrap();
        migrate_legacy_support_dir(&current, &legacy);
        assert_eq!(std::fs::read(current.join("snapshots.sqlite")).unwrap(), b"new-db");

        let _ = std::fs::remove_dir_all(&root);
    }
}
