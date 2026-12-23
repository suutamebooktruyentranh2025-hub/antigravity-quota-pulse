use crate::snapshot::{AccountRecord, Row, Snapshots};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

fn current_account(snapshots: &Snapshots) -> Option<&AccountRecord> {
    let id = snapshots.current_account_id.as_deref()?;
    snapshots.accounts.iter().find(|account| account.id == id)
}

fn is_gemini_row(row: &Row) -> bool {
    row.pool_group
        .as_deref()
        .is_some_and(|pool| pool.to_ascii_lowercase().contains("gemini"))
        || row.model_name.to_ascii_lowercase().contains("gemini")
}

fn min_pct<'a>(rows: impl Iterator<Item = &'a Row>, window: &str) -> Option<i32> {
    rows.filter(|row| !row.disabled && row.window == window)
        .map(|row| row.percent_remaining.round().clamp(0.0, 100.0) as i32)
        .min()
}

pub fn tray_quota_summary(snapshots: &Snapshots) -> Option<(String, i32)> {
    let account = current_account(snapshots)?;
    if let Some(pct) = min_pct(account.quota.iter().filter(|row| is_gemini_row(row)), "5h") {
        return Some(("5H".to_string(), pct));
    }
    if let Some(pct) = min_pct(
        account.quota.iter().filter(|row| is_gemini_row(row)),
        "weekly",
    ) {
        return Some(("W".to_string(), pct));
    }
    if let Some(pct) = min_pct(account.quota.iter(), "5h") {
        return Some(("5H".to_string(), pct));
    }
    min_pct(account.quota.iter(), "weekly").map(|pct| ("W".to_string(), pct))
}

pub fn tray_title_from_snapshots(snapshots: &Snapshots) -> String {
    tray_quota_summary(snapshots)
        .map(|(_, pct)| format!("{pct}%"))
        .unwrap_or_default()
}

pub fn tray_tooltip_from_snapshots(snapshots: &Snapshots) -> String {
    match (current_account(snapshots), tray_quota_summary(snapshots)) {
        (Some(account), Some((_, pct))) => {
            format!("QuotaPulse — {} ({pct}%)", account.email)
        }
        (Some(account), None) => format!("QuotaPulse — {}", account.email),
        _ => "QuotaPulse".to_string(),
    }
}

fn load_snapshots() -> Snapshots {
    crate::snapshot::update(&crate::host::app_support_dir(), |_| Ok(())).unwrap_or_default()
}

fn apply_status(tray: &TrayIcon<tauri::Wry>, snapshots: &Snapshots) {
    let _ = tray.set_tooltip(Some(tray_tooltip_from_snapshots(snapshots)));
    #[cfg(target_os = "macos")]
    {
        let _ = tray.set_title(Some(tray_title_from_snapshots(snapshots)));
    }
}

fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let en = std::fs::read_to_string(crate::host::app_support_dir().join("ui-locale"))
        .is_ok_and(|s| s.trim() == "en");
    let show = MenuItem::with_id(
        app,
        "show",
        if en {
            "Open snapshots"
        } else {
            "Xem hạn mức đã lưu"
        },
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(
        app,
        "quit",
        if en { "Quit" } else { "Thoát" },
        true,
        None::<&str>,
    )?;
    Menu::with_items(app, &[&show, &quit])
}
pub fn refresh(app: &AppHandle) -> Result<(), String> {
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(menu(app).map_err(|e| e.to_string())?))
            .map_err(|e| e.to_string())?;
        apply_status(&tray, &load_snapshots());
    }
    Ok(())
}
pub fn install(app: &tauri::App) -> tauri::Result<()> {
    let snapshots = load_snapshots();
    let mut tray = TrayIconBuilder::with_id("main")
        .menu(&menu(app.handle())?)
        .tooltip(tray_tooltip_from_snapshots(&snapshots))
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    #[cfg(target_os = "macos")]
    {
        let template_icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-template.png"))?;
        tray = tray
            .icon(template_icon)
            .icon_as_template(true)
            .title(tray_title_from_snapshots(&snapshots));
    }
    #[cfg(not(target_os = "macos"))]
    {
        if let Some(icon) = app.default_window_icon() {
            tray = tray.icon(icon.clone());
        }
    }
    tray.build(app)?;
    Ok(())
}
fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let hidden = matches!(window.is_visible(), Ok(false));
        if window.show().is_ok() && hidden {
            let _ = window.emit("tray-reopened", ());
        }
        let _ = window.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::{AccountRecord, Row, Snapshots};

    fn row(model_name: &str, pool_group: Option<&str>, window: &str, pct: f64, disabled: bool) -> Row {
        serde_json::from_value(serde_json::json!({
            "model_name": model_name,
            "window": window,
            "percent_remaining": pct,
            "models": [],
            "reset_at": "",
            "pool_group": pool_group,
            "is_primary": true,
            "disabled": disabled,
        }))
        .unwrap()
    }

    fn snapshot_with(email: &str, quota: Vec<Row>) -> Snapshots {
        let account: AccountRecord = serde_json::from_value(serde_json::json!({
            "id": "acc-1",
            "email": email,
            "tier": "PRO",
            "quota": quota,
            "quota_refreshed_at": null,
            "created_at": "",
            "last_used_at": null,
            "label": null,
            "protected": false,
        }))
        .unwrap();
        Snapshots {
            import_warning: false,
            accounts: vec![account],
            current_account_id: Some("acc-1".into()),
        }
    }

    #[test]
    fn tray_summary_prioritizes_gemini_5h_and_ignores_disabled_rows() {
        let snaps = snapshot_with(
            "ada@example.com",
            vec![
                row("Claude Sonnet", Some("Claude & GPT"), "5h", 12.0, false),
                row("Gemini Flash", Some("Gemini"), "5h", 96.93, false),
                row("Gemini Pro", Some("Gemini"), "5h", 0.0, true),
                row("Gemini Ultra", Some("Gemini"), "weekly", 40.0, false),
            ],
        );
        assert_eq!(tray_quota_summary(&snaps), Some(("5H".to_string(), 97)));
        assert_eq!(tray_title_from_snapshots(&snaps), "97%");
        assert_eq!(
            tray_tooltip_from_snapshots(&snaps),
            "QuotaPulse — ada@example.com (97%)"
        );
    }

    #[test]
    fn tray_summary_falls_back_through_gemini_weekly_then_other_windows() {
        let gemini_weekly = snapshot_with(
            "ada@example.com",
            vec![
                row("Claude Sonnet", Some("Claude & GPT"), "5h", 15.0, false),
                row("Gemini 3 Pro", Some("Gemini"), "weekly", 64.4, false),
            ],
        );
        assert_eq!(tray_quota_summary(&gemini_weekly), Some(("W".to_string(), 64)));

        let claude_5h = snapshot_with(
            "ada@example.com",
            vec![
                row("Claude Sonnet", Some("Claude & GPT"), "5h", 22.6, false),
                row("Claude Opus", Some("Claude & GPT"), "weekly", 80.0, false),
            ],
        );
        assert_eq!(tray_quota_summary(&claude_5h), Some(("5H".to_string(), 23)));

        let claude_weekly = snapshot_with(
            "ada@example.com",
            vec![row("Claude Opus", None, "weekly", 0.0, false)],
        );
        assert_eq!(tray_quota_summary(&claude_weekly), Some(("W".to_string(), 0)));
        assert_eq!(tray_title_from_snapshots(&claude_weekly), "0%");
    }

    #[test]
    fn tray_title_and_tooltip_handle_empty_or_unusable_snapshots() {
        let empty = Snapshots::default();
        assert_eq!(tray_quota_summary(&empty), None);
        assert_eq!(tray_title_from_snapshots(&empty), "");
        assert_eq!(tray_tooltip_from_snapshots(&empty), "QuotaPulse");

        let no_quota = snapshot_with(
            "ada@example.com",
            vec![row("Gemini Flash", Some("Gemini"), "5h", 50.0, true)],
        );
        assert_eq!(tray_quota_summary(&no_quota), None);
        assert_eq!(tray_title_from_snapshots(&no_quota), "");
        assert_eq!(
            tray_tooltip_from_snapshots(&no_quota),
            "QuotaPulse — ada@example.com"
        );
    }
}
