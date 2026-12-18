use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

pub const OAUTH_SCOPES: &str = "openid https://www.googleapis.com/auth/cloud-platform https://www.googleapis.com/auth/userinfo.email https://www.googleapis.com/auth/userinfo.profile https://www.googleapis.com/auth/cclog https://www.googleapis.com/auth/experimentsandconfigs https://www.googleapis.com/auth/aicode";

type CachedIdeOAuth = (PathBuf, Option<SystemTime>, String, String);
static IDE_OAUTH_CACHE: OnceLock<Mutex<Option<CachedIdeOAuth>>> = OnceLock::new();

pub fn oauth_client_from_env() -> Result<(String, String), String> {
    let env_id = std::env::var("ANTIGRAVITY_OAUTH_CLIENT_ID").ok();
    let env_secret = std::env::var("ANTIGRAVITY_OAUTH_CLIENT_SECRET").ok();
    let (ide_id, ide_secret) = if first_non_empty(&[env_id.as_deref()]).is_some()
        && first_non_empty(&[env_secret.as_deref()]).is_some()
    {
        (None, None)
    } else {
        match read_oauth_client_from_ide() {
            Some((id, secret)) => (Some(id), Some(secret)),
            None => (None, None),
        }
    };
    resolve_oauth_client(
        env_id.as_deref(),
        env_secret.as_deref(),
        ide_id.as_deref(),
        ide_secret.as_deref(),
        option_env!("ANTIGRAVITY_OAUTH_CLIENT_ID"),
        option_env!("ANTIGRAVITY_OAUTH_CLIENT_SECRET"),
    )
}

pub fn resolve_oauth_client(
    env_client_id: Option<&str>,
    env_client_secret: Option<&str>,
    ide_client_id: Option<&str>,
    ide_client_secret: Option<&str>,
    compiled_client_id: Option<&str>,
    compiled_client_secret: Option<&str>,
) -> Result<(String, String), String> {
    let client_id = first_non_empty(&[env_client_id, ide_client_id, compiled_client_id]);
    let client_secret = first_non_empty(&[env_client_secret, ide_client_secret, compiled_client_secret]);
    match (client_id, client_secret) {
        (Some(client_id), Some(client_secret)) => Ok((client_id, client_secret)),
        _ => Err(
            "Không tìm thấy OAuth client từ Antigravity IDE đã cài hoặc biến môi trường (ANTIGRAVITY_OAUTH_CLIENT_ID / ANTIGRAVITY_OAUTH_CLIENT_SECRET).".into(),
        ),
    }
}

fn is_oauth_token_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

pub fn extract_oauth_client_from_js(content: &str) -> Option<(String, String)> {
    let marker_pos = content.find("oauthClient.js")?;
    let mut end = marker_pos.saturating_add(2500).min(content.len());
    while end > marker_pos && !content.is_char_boundary(end) {
        end -= 1;
    }
    let chunk = &content[marker_pos..end];

    let client_id = extract_google_client_id(chunk)?;
    let client_secret = extract_google_client_secret(chunk)?;
    Some((client_id, client_secret))
}

fn extract_google_client_id(chunk: &str) -> Option<String> {
    const SUFFIX: &str = ".apps.googleusercontent.com";
    let mut search_from = 0;
    while let Some(rel) = chunk[search_from..].find(SUFFIX) {
        let suffix_start = search_from + rel;
        let bytes = chunk.as_bytes();
        let mut start = suffix_start;
        while start > 0 && is_oauth_token_char(bytes[start - 1]) {
            start -= 1;
        }
        let prefix = &chunk[start..suffix_start];
        if let Some((digits, rest)) = prefix.split_once('-') {
            if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && !rest.is_empty() {
                return Some(chunk[start..suffix_start + SUFFIX.len()].to_string());
            }
        }
        search_from = suffix_start + SUFFIX.len();
    }
    None
}

fn extract_google_client_secret(chunk: &str) -> Option<String> {
    const PREFIX: &str = "GOCSPX-";
    let mut search_from = 0;
    while let Some(rel) = chunk[search_from..].find(PREFIX) {
        let start = search_from + rel;
        let bytes = chunk.as_bytes();
        let mut end = start + PREFIX.len();
        while end < bytes.len() && is_oauth_token_char(bytes[end]) {
            end += 1;
        }
        if end > start + PREFIX.len() {
            return Some(chunk[start..end].to_string());
        }
        search_from = start + PREFIX.len();
    }
    None
}

pub fn ide_main_js_candidates_for_os(
    is_windows: bool,
    home: Option<&Path>,
    local_appdata: Option<&Path>,
    program_files: Option<&Path>,
) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if is_windows {
        for base in [local_appdata.map(|p| p.join("Programs")), program_files.map(Path::to_path_buf)]
            .into_iter()
            .flatten()
        {
            paths.push(base.join("Antigravity IDE").join("resources").join("app").join("out").join("main.js"));
            paths.push(base.join("Antigravity").join("resources").join("app").join("out").join("main.js"));
        }
    } else {
        paths.push(PathBuf::from("/Applications/Antigravity IDE.app/Contents/Resources/app/out/main.js"));
        paths.push(PathBuf::from("/Applications/Antigravity.app/Contents/Resources/app/out/main.js"));
        if let Some(home_dir) = home {
            paths.push(home_dir.join("Applications/Antigravity IDE.app/Contents/Resources/app/out/main.js"));
            paths.push(home_dir.join("Applications/Antigravity.app/Contents/Resources/app/out/main.js"));
        }
    }
    paths
}

fn ide_main_js_candidates() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let local_appdata = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from);
    ide_main_js_candidates_for_os(
        cfg!(target_os = "windows"),
        home.as_deref(),
        local_appdata.as_deref(),
        program_files.as_deref(),
    )
}

fn read_oauth_client_from_ide() -> Option<(String, String)> {
    let path = ide_main_js_candidates().into_iter().find(|p| p.is_file())?;
    let modified = fs::metadata(&path).ok().and_then(|meta| meta.modified().ok());
    let cache = IDE_OAUTH_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cache.lock() {
        if let Some((cached_path, cached_mod, id, secret)) = guard.as_ref() {
            if cached_path == &path && *cached_mod == modified {
                return Some((id.clone(), secret.clone()));
            }
        }
    }
    let bytes = fs::read(&path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let (id, secret) = extract_oauth_client_from_js(&text)?;
    if let Ok(mut guard) = cache.lock() {
        *guard = Some((path, modified, id.clone(), secret.clone()));
    }
    Some((id, secret))
}

fn first_non_empty(values: &[Option<&str>]) -> Option<String> {
    values
        .iter()
        .copied()
        .flatten()
        .map(str::trim)
        .find(|value| !value.is_empty())
        .map(str::to_string)
}

pub fn build_auth_url(client_id: &str, redirect_uri: &str, state: &str) -> Result<String, String> {
    let mut url = url::Url::parse("https://accounts.google.com/o/oauth2/v2/auth")
        .map_err(|error| error.to_string())?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", OAUTH_SCOPES)
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent")
        .append_pair("include_granted_scopes", "true")
        .append_pair("state", state);
    Ok(url.to_string())
}

pub fn parse_callback_request(request_target: &str) -> Option<(String, String)> {
    let path_and_query = request_target.split_whitespace().nth(1)?;
    let url = url::Url::parse(&format!("http://127.0.0.1{path_and_query}")).ok()?;
    if url.path() != "/auth/callback" {
        return None;
    }
    let code = url.query_pairs().find(|(key, _)| key == "code")?.1.to_string();
    let state = url.query_pairs().find(|(key, _)| key == "state")?.1.to_string();
    if code.is_empty() || state.is_empty() {
        return None;
    }
    Some((code, state))
}

pub const OAUTH_WAIT_SECONDS: u64 = 300;
pub const CALLBACK_HTML: &str = "<!doctype html><meta charset=\"utf-8\"><title>Antigravity Switcher</title><body style=\"font-family:sans-serif;background:#0b1220;color:#e8eefc;padding:32px\">Đăng nhập xong. Bạn có thể đóng tab này.</body>";

pub fn callback_page(locale: &str) -> &'static str {
    if locale == "en" {
        "<!doctype html><meta charset=\"utf-8\"><title>Antigravity Switcher</title><body style=\"font-family:sans-serif;background:#0b1220;color:#e8eefc;padding:32px\">Sign-in finished. You can close this tab.</body>"
    } else {
        CALLBACK_HTML
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn auth_url_uses_loopback_and_offline_consent() {
        let auth_url = build_auth_url(
            "client-123",
            "http://127.0.0.1:54321/auth/callback",
            "state-1",
        )
        .unwrap();
        assert!(auth_url.contains("client_id=client-123"));
        assert!(auth_url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A54321%2Fauth%2Fcallback"));
        assert!(auth_url.contains("access_type=offline"));
        assert!(auth_url.contains("prompt=consent"));
        assert!(auth_url.starts_with("https://accounts.google.com/o/oauth2/v2/auth?"));
    }

    #[test]
    fn auth_url_requests_aicode_scope() {
        let auth_url = build_auth_url(
            "client-123",
            "http://127.0.0.1:54321/auth/callback",
            "state-1",
        )
        .unwrap();
        assert!(OAUTH_SCOPES.split_whitespace().any(|scope| scope == "https://www.googleapis.com/auth/aicode"));
        assert!(auth_url.contains("googleapis.com%2Fauth%2Faicode"));
    }

    #[test]
    fn missing_sources_report_absent_client() {
        let error = resolve_oauth_client(None, None, None, None, None, None).unwrap_err();
        assert!(error.contains("ANTIGRAVITY_OAUTH_CLIENT_ID"));
        assert!(error.contains("Antigravity IDE"));
    }

    #[test]
    fn env_client_overrides_ide_and_compiled_client() {
        let (client_id, client_secret) = resolve_oauth_client(
            Some("env-client-id"),
            Some("env-client-secret"),
            Some("ide-client-id"),
            Some("ide-client-secret"),
            Some("compiled-client-id"),
            Some("compiled-client-secret"),
        )
        .unwrap();
        assert_eq!(client_id, "env-client-id");
        assert_eq!(client_secret, "env-client-secret");

        let (ide_id, ide_secret) = resolve_oauth_client(
            None,
            None,
            Some("ide-client-id"),
            Some("ide-client-secret"),
            Some("compiled-client-id"),
            Some("compiled-client-secret"),
        )
        .unwrap();
        assert_eq!(ide_id, "ide-client-id");
        assert_eq!(ide_secret, "ide-client-secret");
    }

    #[test]
    fn extracts_oauth_client_from_ide_main_js_chunk() {
        let sample = r#"
            function e(){return"oauthClient.js"}
            const cfg={id:"1234567890-abc123_XYZ.apps.googleusercontent.com",secret:"GOCSPX-TestSecret_99"};
        "#;
        let (id, secret) = extract_oauth_client_from_js(sample).unwrap();
        assert_eq!(id, "1234567890-abc123_XYZ.apps.googleusercontent.com");
        assert_eq!(secret, "GOCSPX-TestSecret_99");

        // Missing marker or incomplete credentials -> None
        assert!(extract_oauth_client_from_js(r#"const id="123-abc.apps.googleusercontent.com";"#).is_none());
        assert!(extract_oauth_client_from_js(r#"oauthClient.js const id="123-abc.apps.googleusercontent.com";"#).is_none());

        // Safe UTF-8 boundary handling when multi-byte chars sit right around 2500 bytes
        let padding = "é".repeat(1248);
        let boundary_sample = format!(
            "oauthClient.js {padding} 999-xyz.apps.googleusercontent.com GOCSPX-Boundary1"
        );
        let _ = extract_oauth_client_from_js(&boundary_sample);
    }

    #[test]
    fn ide_main_js_candidates_cover_macos_and_windows_paths() {
        let mac_paths = ide_main_js_candidates_for_os(
            false,
            Some(Path::new("/Users/tester")),
            None,
            None,
        );
        assert!(mac_paths.iter().any(|p| p == Path::new("/Applications/Antigravity IDE.app/Contents/Resources/app/out/main.js")));
        assert!(mac_paths.iter().any(|p| p == Path::new("/Applications/Antigravity.app/Contents/Resources/app/out/main.js")));
        assert!(mac_paths.iter().any(|p| p == Path::new("/Users/tester/Applications/Antigravity IDE.app/Contents/Resources/app/out/main.js")));

        let win_paths = ide_main_js_candidates_for_os(
            true,
            None,
            Some(Path::new("C:/Users/tester/AppData/Local")),
            Some(Path::new("C:/Program Files")),
        );
        assert!(win_paths.iter().any(|p| p == Path::new("C:/Users/tester/AppData/Local/Programs/Antigravity IDE/resources/app/out/main.js")));
        assert!(win_paths.iter().any(|p| p == Path::new("C:/Program Files/Antigravity IDE/resources/app/out/main.js")));
        assert!(win_paths.iter().any(|p| p == Path::new("C:/Users/tester/AppData/Local/Programs/Antigravity/resources/app/out/main.js")));
    }

    #[test]
    fn callback_request_yields_code_and_state() {
        let parsed = parse_callback_request("GET /auth/callback?code=abc&state=xyz HTTP/1.1").unwrap();
        assert_eq!(parsed, ("abc".into(), "xyz".into()));
        assert!(parse_callback_request("GET /other?code=abc&state=xyz HTTP/1.1").is_none());
    }
}
