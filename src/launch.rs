//! Launch dock shortcuts. Failures return a short message for the toast.

use std::path::Path;
use std::process::Command;

pub fn launch_app(path: &str) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("This shortcut has no path.".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    let mut command = if lower.ends_with(".lnk") || lower.ends_with(".url") {
        let mut cmd = Command::new("explorer.exe");
        cmd.arg(trimmed);
        cmd
    } else {
        Command::new(trimmed)
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("Could not open {trimmed}: {err}"))
}

pub fn normalize_url(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Enter a URL.".into());
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("That URL is not valid.".into());
    }
    let url = if starts_with_http(trimmed) {
        trimmed.to_string()
    } else if has_non_http_scheme(trimmed) {
        return Err("Only http and https links can be opened.".into());
    } else {
        format!("https://{trimmed}")
    };
    if url.len() > 2048 {
        return Err("That URL is too long.".into());
    }
    Ok(url)
}

fn starts_with_http(input: &str) -> bool {
    let lower = input.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn has_non_http_scheme(input: &str) -> bool {
    let Some((scheme, rest)) = input.split_once(':') else {
        return false;
    };
    if scheme.is_empty()
        || !scheme
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
    {
        return false;
    }
    if !scheme
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
    {
        return false;
    }
    let port = rest.split(['/', '?', '#']).next().unwrap_or("");
    port.is_empty() || !port.chars().all(|c| c.is_ascii_digit())
}

pub fn label_from_path(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("App")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bare_hosts_become_https() {
        assert_eq!(normalize_url("example.com").unwrap(), "https://example.com");
        assert_eq!(
            normalize_url(" https://rune.dev ").unwrap(),
            "https://rune.dev"
        );
        assert!(normalize_url("javascript:alert(1)").is_err());
        assert_eq!(
            normalize_url("localhost:3000").unwrap(),
            "https://localhost:3000"
        );
    }
}
