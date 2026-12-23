use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, &'static str>;
const BAD: &str = "invalid_usage";
const IO: &str = "snapshot_io";

#[derive(Serialize, Deserialize, Clone)]
pub struct Row {
    pub(crate) model_name: String,
    pub(crate) window: String,
    pub(crate) percent_remaining: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    models: Vec<String>,
    reset_at: String,
    #[serde(default)]
    pub(crate) pool_group: Option<String>,
    #[serde(default)]
    is_primary: bool,
    #[serde(default)]
    pub(crate) disabled: bool,
}
#[derive(Serialize, Deserialize)]
pub struct AccountRecord {
    pub id: String,
    pub(crate) email: String,
    tier: Option<String>,
    pub(crate) quota: Vec<Row>,
    quota_refreshed_at: Option<String>,
    created_at: String,
    last_used_at: Option<String>,
    pub label: Option<String>,
    #[serde(default)]
    pub protected: bool,
}
#[derive(Serialize, Deserialize, Default)]
pub struct Snapshots {
    #[serde(default)]
    pub import_warning: bool,
    pub accounts: Vec<AccountRecord>,
    pub current_account_id: Option<String>,
}

pub struct Usage {
    pub email: Option<String>,
    tier: Option<String>,
    quota: Vec<Row>,
    at: String,
}
fn valid_email(s: &str) -> bool {
    s.len() <= 254
        && !s.chars().any(|c| c.is_whitespace() || c.is_control())
        && s.split_once('@')
            .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('@'))
}
pub(crate) fn parse(bytes: &[u8]) -> Result<Usage> {
    let root: Value = serde_json::from_slice(bytes).map_err(|_| BAD)?;
    if root.get("status").is_some_and(|v| v != "SUCCESS")
        || root.pointer("/command/name").is_some_and(|v| v != "usage")
    {
        return Err(BAD);
    }
    let data = root.pointer("/command/data").unwrap_or(&root);
    let response = root["response"].as_str().unwrap_or_default();
    let account_lines = response
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Account:"));
    let mut email: Option<String> = None;
    for address in [
        data["email"].as_str(),
        data.pointer("/account/email").and_then(Value::as_str),
        root["email"].as_str(),
    ]
    .into_iter()
    .flatten()
    .chain(account_lines)
    .map(str::trim)
    .filter(|e| !e.is_empty())
    {
        if !valid_email(address) {
            return Err(BAD);
        }
        if email
            .as_ref()
            .is_some_and(|e| !e.eq_ignore_ascii_case(address))
        {
            return Err("session_changed");
        }
        email = Some(address.to_owned());
    }
    let plan = data["plan"]
        .as_str()
        .or_else(|| data.pointer("/plan/name").and_then(Value::as_str))
        .or_else(|| root["plan"].as_str())
        .or_else(|| {
            response
                .lines()
                .find_map(|l| l.trim().strip_prefix("PLAN "))
        });
    let tier = plan.and_then(|v| match v.trim().to_ascii_lowercase().as_str() {
        "google ai pro" | "pro" => Some("PRO".to_owned()),
        "google ai ultra" | "ultra" => Some("ULTRA".to_owned()),
        "free" | "google ai free" => Some("FREE".to_owned()),
        "" => None,
        _ => Some(v.trim().to_owned()),
    });
    let mut quota = Vec::new();
    for group in data["groups"].as_array().ok_or(BAD)? {
        let name = group["name"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or(BAD)?;
        // A single bucket is shared by every member. Keep one percentage per group.
        let mut models = Vec::new();
        if let Some(names) = group["models"].as_array() {
            for model in names {
                if let Some(label) = model.as_str().or_else(|| model["name"].as_str()) {
                    models.push(label.trim().to_owned());
                }
            }
        }
        if models.is_empty() {
            if let Some(list) = group["description"]
                .as_str()
                .and_then(|d| d.trim().strip_prefix("Models within this group:"))
            {
                models.extend(list.split(',').map(|s| s.trim().to_owned()));
            }
        }
        models.retain(|m| !m.is_empty());
        for b in group["buckets"].as_array().ok_or(BAD)? {
            let Some(window @ ("5h" | "weekly")) = b["window"].as_str() else {
                continue;
            };
            let pct = b["remaining_fraction"]
                .as_f64()
                .map(|n| n * 100.)
                .or_else(|| b["remaining_percent"].as_f64())
                .filter(|n| (0.0..=100.).contains(n))
                .ok_or(BAD)?;
            let reset = match &b["reset_time"] {
                Value::Null => "",
                Value::String(s) => s.as_str(),
                _ => return Err(BAD),
            };
            if !reset.is_empty() && chrono::DateTime::parse_from_rfc3339(reset).is_err() {
                return Err(BAD);
            }
            quota.push(Row {
                model_name: name.into(),
                window: window.into(),
                percent_remaining: (pct * 100.).round() / 100.,
                models: models.clone(),
                reset_at: reset.into(),
                pool_group: Some(name.into()),
                is_primary: true,
                disabled: false,
            });
        }
    }
    if quota.is_empty() {
        return Err(BAD);
    }
    Ok(Usage {
        email,
        tier,
        quota,
        at: chrono::Utc::now().to_rfc3339(),
    })
}

fn cli_path() -> Result<PathBuf> {
    let mut dirs: Vec<_> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(&home).join(".local/bin"));
        dirs.push(PathBuf::from(home).join(".agy/bin"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join("agy/bin"));
    }
    dirs.extend(["/opt/homebrew/bin".into(), "/usr/local/bin".into()]);
    dirs.into_iter()
        .filter(|p| p.is_absolute())
        .map(|p| p.join(if cfg!(windows) { "agy.exe" } else { "agy" }))
        .find(|p| p.is_file())
        .ok_or("missing_cli")
}
pub fn read_usage() -> Result<Usage> {
    run_cli(&cli_path()?)
}
fn run_cli(path: &Path) -> Result<Usage> {
    // When usage omits its own identity, only trust a stable CLI session.
    let status = || {
        cli_output(path, ["login", "--status"], Duration::from_secs(8))
            .ok()
            .and_then(|bytes| status_email(&bytes))
    };
    let before = status();
    let mut usage = parse(&cli_output(
        path,
        ["usage", "--json"],
        Duration::from_secs(30),
    )?)?;
    if let Some(address) = &usage.email {
        if before.is_some_and(|e| !e.eq_ignore_ascii_case(address)) {
            return Err("session_changed");
        }
    } else {
        match (before, status()) {
            (Some(a), Some(b)) if a.eq_ignore_ascii_case(&b) => usage.email = Some(a),
            (None, None) => (),
            _ => return Err("session_changed"),
        }
    }
    Ok(usage)
}

fn status_email(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut lines = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Signed in as "));
    let line = lines.next()?;
    if lines.next().is_some() || line.matches('@').count() != 1 {
        return None;
    }
    let email = line.split_whitespace().next()?;
    valid_email(email).then(|| email.to_owned())
}

fn cli_output(path: &Path, args: [&str; 2], timeout: Duration) -> Result<Vec<u8>> {
    let mut cmd = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| "cli_failed")?;
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    const MAX: u64 = 1024 * 1024;
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let read = stdout.take(MAX + 1).read_to_end(&mut buf);
        let _ = tx.send(read.map(|_| buf));
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err("cli_failed"),
            Ok(None) if start.elapsed() < timeout => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("cli_failed");
            }
        }
    }
    let bytes = rx
        .recv_timeout(timeout.saturating_sub(start.elapsed()))
        .map_err(|_| "cli_failed")?
        .map_err(|_| BAD)?;
    if bytes.len() as u64 > MAX {
        return Err(BAD);
    }
    Ok(bytes)
}

impl Snapshots {
    fn import(root: &Path) -> Result<Self> {
        let file = root.join("accounts.json");
        if !file.try_exists().map_err(|_| IO)? {
            return Ok(Self::default());
        }
        #[derive(Deserialize)]
        struct Index {
            ordered_ids: Vec<String>,
        }
        let mut library = Self::default();
        let Ok(index) = serde_json::from_slice::<Index>(&fs::read(file).map_err(|_| IO)?) else {
            library.import_warning = true;
            return Ok(library);
        };
        for id in index.ordered_ids {
            let Some(record) = uuid::Uuid::parse_str(&id)
                .ok()
                .and_then(|_| fs::read(root.join("accounts").join(format!("{id}.json"))).ok())
                .and_then(|bytes| serde_json::from_slice::<AccountRecord>(&bytes).ok())
                .filter(|a| a.id == id && valid_email(&a.email))
            else {
                library.import_warning = true;
                continue;
            };
            library.accounts.push(record);
        }
        library.select_latest();
        Ok(library)
    }

    fn select_latest(&mut self) {
        self.current_account_id = self
            .accounts
            .iter()
            .filter_map(|a| {
                let time =
                    chrono::DateTime::parse_from_rfc3339(a.quota_refreshed_at.as_ref()?).ok()?;
                Some((time, a.id.clone()))
            })
            .max()
            .map(|(_, id)| id);
    }
    pub fn delete(&mut self, id: &str) -> Result<()> {
        if self.accounts.iter().any(|a| a.id == id && a.protected) {
            return Err("protected_account");
        }
        self.accounts.retain(|a| a.id != id);
        if self.current_account_id.as_deref() == Some(id) {
            self.select_latest()
        }
        Ok(())
    }
    pub fn save(&mut self, usage: &Usage, email: &str) -> Result<()> {
        let email = email.trim();
        if !valid_email(email)
            || usage
                .email
                .as_ref()
                .is_some_and(|e| !e.eq_ignore_ascii_case(email))
        {
            return Err("invalid_email");
        }
        let record = match self
            .accounts
            .iter()
            .position(|a| a.email.eq_ignore_ascii_case(email))
        {
            Some(i) => &mut self.accounts[i],
            None => {
                self.accounts.push(AccountRecord {
                    id: uuid::Uuid::new_v4().to_string(),
                    email: email.into(),
                    tier: None,
                    quota: vec![],
                    quota_refreshed_at: None,
                    created_at: usage.at.clone(),
                    last_used_at: None,
                    label: None,
                    protected: false,
                });
                self.accounts.last_mut().unwrap()
            }
        };
        if let Some(tier) = &usage.tier {
            record.tier = Some(tier.clone());
        }
        record.quota = usage.quota.clone();
        record.quota_refreshed_at = Some(usage.at.clone());
        self.current_account_id = Some(record.id.clone());
        Ok(())
    }
}
// A single transaction also records an empty library, so deleting the last
// snapshot never causes a second import from an older installation.
pub fn update(root: &Path, change: impl FnOnce(&mut Snapshots) -> Result<()>) -> Result<Snapshots> {
    fs::create_dir_all(root).map_err(|_| IO)?;
    let mut db = Connection::open(root.join("snapshots.sqlite")).map_err(|_| IO)?;
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|_| IO)?;
    tx.execute(
        "CREATE TABLE IF NOT EXISTS library(id INTEGER PRIMARY KEY, body TEXT NOT NULL)",
        [],
    )
    .map_err(|_| IO)?;
    use rusqlite::OptionalExtension;
    let prev: Option<String> = tx
        .query_row("SELECT body FROM library WHERE id=1", [], |r| r.get(0))
        .optional()
        .map_err(|_| IO)?;
    let mut snapshots = match &prev {
        Some(s) => serde_json::from_str(s).map_err(|_| IO)?,
        None => Snapshots::import(root)?,
    };
    change(&mut snapshots)?;
    let json = serde_json::to_string(&snapshots).map_err(|_| IO)?;
    if prev.as_ref() != Some(&json) {
        tx.execute("INSERT OR REPLACE INTO library VALUES(1,?1)", [json])
            .map_err(|_| IO)?;
    }
    tx.commit().map_err(|_| IO)?;
    Ok(snapshots)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
 "status":"SUCCESS","command":{"name":"usage","data":{"groups":[{"name":"Gemini Models","buckets":[
 {"window":"5h","remaining_fraction":0.375,"reset_time":"2026-12-20T14:38:34Z"},
 {"window":"weekly","remaining_fraction":1.0}]}]}}}))
        .unwrap()
    }
    #[test]
    fn usage_groups_keep_windows_and_require_identity() {
        let u = parse(&fixture()).unwrap();
        assert_eq!(u.email, None);
        assert_eq!(u.quota[0].percent_remaining, 37.5);
        assert_eq!(u.quota[0].model_name, "Gemini Models");
        assert_eq!(u.quota[1].window, "weekly");
        assert!(u.quota[1].reset_at.is_empty());
    }
    #[test]
    fn blank_identity_allows_status_lookup_or_nested_email() {
        let mut json: Value = serde_json::from_slice(&fixture()).unwrap();
        json["command"]["data"]["email"] = "  ".into();
        assert!(parse(&serde_json::to_vec(&json).unwrap())
            .unwrap()
            .email
            .is_none());
        json["command"]["data"]["account"] = serde_json::json!({"email":"nested@example.com"});
        let usage = parse(&serde_json::to_vec(&json).unwrap()).unwrap();
        assert_eq!(usage.email.as_deref(), Some("nested@example.com"));
    }

    #[test]
    fn rejects_bad_response() {
        for bad in [
            "{}",
            "not json",
            &String::from_utf8(fixture())
                .unwrap()
                .replace("0.375", "1.5"),
        ] {
            assert!(parse(bad.as_bytes()).is_err());
        }
    }
    #[test]
    fn cli_email_cannot_be_overridden() {
        let mut json: Value = serde_json::from_slice(&fixture()).unwrap();
        json["command"]["data"]["email"] = "one@example.com".into();
        let usage = parse(&serde_json::to_vec(&json).unwrap()).unwrap();
        let mut store = Snapshots::default();
        assert!(store.save(&usage, "other@example.com").is_err());
        assert!(store.accounts.is_empty());
        store.save(&usage, "ONE@example.com").unwrap();
        store.save(&usage, "one@example.com").unwrap();
        assert_eq!(store.accounts.len(), 1);
    }
    #[test]
    fn three_offline_accounts_survive_and_only_one_is_updated() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let mut usage = parse(&fixture()).unwrap();
        for email in ["one@example.com", "two@example.com", "three@example.com"] {
            update(&root, |s| s.save(&usage, email)).unwrap();
        }
        usage.quota[0].percent_remaining = 7.0;
        update(&root, |s| s.save(&usage, "two@example.com")).unwrap();
        assert!(update(&root, |s| s.save(&usage, "")).is_err());
        let saved = update(&root, |_| Ok(())).unwrap();
        assert_eq!(
            saved
                .accounts
                .iter()
                .map(|a| a.quota[0].percent_remaining)
                .collect::<Vec<_>>(),
            [37.5, 7.0, 37.5]
        );
        assert_eq!(
            saved.current_account_id.as_ref(),
            Some(&saved.accounts[1].id)
        );
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn legacy_import_excludes_private_fields_and_runs_only_once() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir_all(root.join("accounts")).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        fs::write(
            root.join("accounts.json"),
            serde_json::json!({"ordered_ids":[id]}).to_string(),
        )
        .unwrap();
        fs::write(root.join("accounts").join(format!("{id}.json")),serde_json::json!({
 "id":id,"email":"a@example.com","quota":[],"created_at":"2026-10-10T00:00:00Z",
 "quota_refreshed_at":"2026-10-10T00:00:00Z","token_fingerprint":"excluded","last_error":"excluded"
 }).to_string()).unwrap();
        let saved = update(&root, |_| Ok(())).unwrap();
        assert_eq!(saved.accounts.len(), 1);
        assert!(!serde_json::to_string(&saved).unwrap().contains("excluded"));
        update(&root, |s| {
            *s = Snapshots::default();
            Ok(())
        })
        .unwrap();
        assert!(update(&root, |_| Ok(())).unwrap().accounts.is_empty());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn status_requires_one_explicit_signed_in_identity() {
        assert_eq!(
            status_email(b"Signed in as dev+work@example.com (Google Account)\r\n").as_deref(),
            Some("dev+work@example.com")
        );
        for invalid in [
            "Not signed in. Contact support@example.com",
            "Signed in as unknown",
            "Signed in as a@example.com b@example.com",
            "Signed in as a@example.com\nSigned in as b@example.com",
        ] {
            assert!(status_email(invalid.as_bytes()).is_none());
        }
    }

    #[cfg(unix)]
    #[test]
    fn refresh_reads_usage_once_and_checks_session_for_anonymous_usage() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let exe = dir.join("agy");
        let script = format!(
            r#"#!/bin/sh
echo "$*" >> "$0.log"
if [ "$*" = "login --status" ]; then
  echo 'Signed in as active@example.com (Google Account)'
  exit 0
fi
test "$#" = 2 && test "$1" = usage && test "$2" = --json || exit 3
echo '{}'
"#,
            String::from_utf8(fixture()).unwrap()
        );
        fs::write(&exe, &script).unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
        let usage = run_cli(&exe).unwrap();
        assert_eq!(usage.quota.len(), 2);
        assert_eq!(usage.email.as_deref(), Some("active@example.com"));
        let log = dir.join("agy.log");
        assert_eq!(
            fs::read_to_string(&log).unwrap(),
            "login --status\nusage --json\nlogin --status\n"
        );

        fs::write(&log, "").unwrap();
        fs::write(
            &exe,
            script.replace(r#""groups":"#, r#""email":"direct@example.com","groups":"#),
        )
        .unwrap();
        assert!(matches!(run_cli(&exe), Err("session_changed")));
        fs::write(&log, "").unwrap();
        fs::write(
            &exe,
            script.replace(r#""groups":"#, r#""email":"active@example.com","groups":"#),
        )
        .unwrap();
        let usage = run_cli(&exe).unwrap();
        assert_eq!(usage.email.as_deref(), Some("active@example.com"));
        assert_eq!(
            fs::read_to_string(&log).unwrap(),
            "login --status\nusage --json\n"
        );

        let changed = script.replace(
            "  echo 'Signed in",
            r#"  if [ -e "$0.seen" ]; then echo 'Signed in as other@example.com'; exit 0; fi
  touch "$0.seen"
  echo 'Signed in"#,
        );
        fs::write(&exe, changed).unwrap();
        assert!(matches!(run_cli(&exe), Err("session_changed")));

        fs::write(&exe, script.replace("exit 0", "exit 2")).unwrap();
        let usage = run_cli(&exe).unwrap();
        assert!(usage.email.is_none());
        assert_eq!(usage.quota.len(), 2);

        fs::write(&exe, "#!/bin/sh\necho private-error >&2\nexit 1\n").unwrap();
        assert!(matches!(run_cli(&exe), Err("cli_failed")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn missing_legacy_record_does_not_block_healthy_snapshots() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir(&root).unwrap();
        fs::write(
            root.join("accounts.json"),
            serde_json::json!({"ordered_ids":[uuid::Uuid::new_v4().to_string()]}).to_string(),
        )
        .unwrap();
        let usage = parse(&fixture()).unwrap();
        let result = update(&root, |s| s.save(&usage, "one@example.com")).unwrap();
        assert_eq!(result.accounts.len(), 1);
        assert!(result.import_warning);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn deleting_latest_selects_remaining_snapshot() {
        let mut library = Snapshots::default();
        let usage = parse(&fixture()).unwrap();
        library.save(&usage, "one@example.com").unwrap();
        library.save(&usage, "two@example.com").unwrap();
        let recent = library.current_account_id.clone().unwrap();
        library.delete(&recent).unwrap();
        assert_eq!(
            library.current_account_id.as_ref(),
            Some(&library.accounts[0].id)
        );
    }

    #[test]
    fn usage_updates_plan_and_keeps_model_members_of_shared_limits() {
        let mut json: Value = serde_json::from_slice(&fixture()).unwrap();
        json["command"]["data"]["plan"] = "Google AI Pro".into();
        json["command"]["data"]["groups"][0]["description"] =
            "Models within this group: Gemini Neon, Gemini Carbon, Gemini Helium".into();
        let usage = parse(&serde_json::to_vec(&json).unwrap()).unwrap();
        let mut store = Snapshots::default();
        store.save(&usage, "test@example.com").unwrap();
        store
            .save(&parse(&fixture()).unwrap(), "test@example.com")
            .unwrap();
        assert_eq!(store.accounts[0].tier.as_deref(), Some("PRO"));
        assert_eq!(usage.quota.len(), 2);
        let rows = serde_json::to_value(&usage.quota).unwrap();
        assert_eq!(rows[0]["models"][1], "Gemini Carbon");
        assert_eq!(rows[1]["models"][2], "Gemini Helium");
    }

    #[test]
    fn rejects_conflicting_accounts_in_usage_text() {
        let mut json: Value = serde_json::from_slice(&fixture()).unwrap();
        json["response"] = "Account: first@example.com\nAccount: second@example.com".into();
        assert!(matches!(
            parse(&serde_json::to_vec(&json).unwrap()),
            Err("session_changed")
        ));
    }

    #[test]
    fn explicit_plan_replaces_old_badge_even_for_new_tiers() {
        let mut json: Value = serde_json::from_slice(&fixture()).unwrap();
        json["response"] = "Account: a@example.com\nPLAN  Google AI Plus".into();
        let usage = parse(&serde_json::to_vec(&json).unwrap()).unwrap();
        assert_eq!(usage.email.as_deref(), Some("a@example.com"));
        assert_eq!(usage.tier.as_deref(), Some("Google AI Plus"));
    }
}
