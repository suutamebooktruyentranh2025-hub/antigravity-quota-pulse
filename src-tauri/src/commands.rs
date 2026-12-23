use crate::{
    host::*,
    snapshot::{self, Snapshots, Usage},
};
use std::sync::Mutex;
use tauri::{AppHandle, State};
#[derive(Default)]
pub struct AppState(Mutex<Option<(String, Usage)>>);
#[derive(serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RefreshResult {
    Saved { list: Snapshots },
    NeedsEmail { request: String },
}

fn commit_or_prompt(
    root: &std::path::Path,
    pending: &mut Option<(String, Usage)>,
    usage: Usage,
) -> Result<RefreshResult, &'static str> {
    *pending = None;
    if let Some(email) = usage.email.as_deref() {
        let list = snapshot::update(root, |s| s.save(&usage, email))?;
        return Ok(RefreshResult::Saved { list });
    }
    let request = uuid::Uuid::new_v4().to_string();
    *pending = Some((request.clone(), usage));
    Ok(RefreshResult::NeedsEmail { request })
}

#[tauri::command(async)]
pub fn read_usage(app: AppHandle, state: State<'_, AppState>) -> Result<RefreshResult, &'static str> {
    let result = {
        let mut pending = state.0.try_lock().map_err(|_| "cli_busy")?;
        let usage = snapshot::read_usage()?;
        commit_or_prompt(&app_support_dir(), &mut pending, usage)?
    };
    if matches!(result, RefreshResult::Saved { .. }) {
        let _ = crate::tray::refresh(&app);
    }
    Ok(result)
}

#[tauri::command(async)]
pub fn save_usage(
    app: AppHandle,
    state: State<'_, AppState>,
    request: String,
    email: String,
) -> Result<Snapshots, &'static str> {
    let updated = {
        let mut pending = state.0.try_lock().map_err(|_| "cli_busy")?;
        let (_, usage) = pending
            .as_ref()
            .filter(|(id, _)| id == &request)
            .ok_or("invalid_usage")?;
        let updated = snapshot::update(&app_support_dir(), |s| s.save(usage, &email))?;
        *pending = None;
        updated
    };
    let _ = crate::tray::refresh(&app);
    Ok(updated)
}
#[tauri::command(async)]
pub fn list_accounts(app: AppHandle) -> Result<Snapshots, &'static str> {
    let list = snapshot::update(&app_support_dir(), |_| Ok(()))?;
    let _ = crate::tray::refresh(&app);
    Ok(list)
}
#[tauri::command(async)]
pub fn delete_account(app: AppHandle, account_id: String) -> Result<(), &'static str> {
    snapshot::update(&app_support_dir(), |s| s.delete(&account_id))?;
    let _ = crate::tray::refresh(&app);
    Ok(())
}
#[tauri::command(async)]
pub fn update_account_meta(
    account_id: String,
    label: Option<String>,
    protected: bool,
) -> Result<snapshot::AccountRecord, &'static str> {
    let updated = snapshot::update(&app_support_dir(), |s| {
        let a = s
            .accounts
            .iter_mut()
            .find(|a| a.id == account_id)
            .ok_or("snapshot_io")?;
        a.label = label
            .map(|v| v.trim().chars().take(40).collect::<String>())
            .filter(|v| !v.is_empty());
        a.protected = protected;
        Ok(())
    })?;
    updated
        .accounts
        .into_iter()
        .find(|a| a.id == account_id)
        .ok_or("snapshot_io")
}
#[tauri::command(async)]
pub fn set_ui_locale(app: AppHandle, locale: String) -> Result<(), String> {
    let root = app_support_dir();
    std::fs::create_dir_all(&root).map_err(|_| "snapshot_io")?;
    std::fs::write(
        root.join("ui-locale"),
        if locale == "en" { "en" } else { "vi" },
    )
    .map_err(|_| "snapshot_io")?;
    crate::tray::refresh(&app)
}
#[tauri::command(async)]
pub fn get_launch_at_login() -> bool {
    launch_at_login_enabled()
}

#[tauri::command(async)]
pub fn set_launch_at_login_enabled(enabled: bool) -> Result<bool, String> {
    set_launch_at_login(enabled)?;
    Ok(launch_at_login_enabled())
}

#[tauri::command(async)]
pub fn check_for_updates() -> Result<crate::updater::UpdateCheckResult, String> {
    crate::updater::check_for_updates()
}

#[tauri::command(async)]
pub fn download_update(
    app: AppHandle,
    download_url: String,
    file_name: String,
) -> Result<String, String> {
    crate::updater::download_update(&app, &download_url, &file_name)
}

#[tauri::command(async)]
pub fn install_update_and_relaunch(file_path: String) -> Result<(), String> {
    crate::updater::install_update_and_relaunch(&file_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_commits_known_accounts_and_only_prompts_for_unknown_identity() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let mut pending = None;
        let mut json = serde_json::json!({"groups":[{"name":"Gemini", "buckets":[
            {"window":"5h", "remaining_fraction":0.9693}
        ]}]});
        let read =
            |json: &serde_json::Value| snapshot::parse(&serde_json::to_vec(json).unwrap()).unwrap();
        let result = commit_or_prompt(&dir, &mut pending, read(&json)).unwrap();
        assert!(matches!(result, RefreshResult::NeedsEmail { .. }));
        assert!(pending.is_some());
        assert!(!dir.exists());

        for email in ["one@example.com", "two@example.com", "ONE@example.com"] {
            json["email"] = email.into();
            let result = commit_or_prompt(&dir, &mut pending, read(&json)).unwrap();
            assert!(matches!(result, RefreshResult::Saved { .. }));
            assert!(pending.is_none());
        }
        let saved = snapshot::update(&dir, |_| Ok(())).unwrap();
        assert_eq!(saved.accounts.len(), 2);
        assert_eq!(
            saved.current_account_id.as_ref(),
            Some(&saved.accounts[0].id)
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
