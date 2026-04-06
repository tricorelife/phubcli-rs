use std::time::Duration;

use crate::error::Result;

const GITHUB_API: &str = "https://api.github.com/repos/curtosis-org/phub-cli/commits/main";

/// Compare `local_hash` against the latest commit on GitHub main.
/// Returns `true` when an update is available.
/// Failures (network errors, timeouts) are silently swallowed and return `false`.
pub async fn check_update_remote(http: &reqwest::Client, local_hash: &str) -> Result<bool> {
    let result = http
        .get(GITHUB_API)
        .header("Accept", "application/vnd.github.sha")
        .timeout(Duration::from_secs(4))
        .send()
        .await;

    let remote_hash = match result {
        Ok(resp) => match resp.text().await {
            Ok(t) => t.trim().to_string(),
            Err(_) => return Ok(false),
        },
        Err(_) => return Ok(false),
    };

    if remote_hash.is_empty() {
        return Ok(false);
    }

    Ok(local_hash.trim() != remote_hash)
}

/// Read the local version hash from the version file written by install.sh.
pub fn read_local_hash() -> Option<String> {
    let path = "/usr/local/share/phub-cli/.version";
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
}
