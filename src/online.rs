//! What the online checks (npm registry, Node releases) share: the HTTP
//! client and the on-disk caches.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::nvm::env_path;

/// How long a cached answer is reused before asking again.
pub const CACHE_TTL: Duration = Duration::from_secs(6 * 60 * 60);

/// HTTP client whose requests take at most `timeout`. Error statuses are
/// ordinary responses, not errors.
pub fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .user_agent(concat!("nvmtree/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

/// The current time as Unix seconds, as stored in the caches.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Whether something fetched at `fetched_at` is younger than `max_age`.
pub fn is_younger(fetched_at: u64, now: u64, max_age: Duration) -> bool {
    now.saturating_sub(fetched_at) < max_age.as_secs()
}

/// `file` in nvmtree's cache folder: `~/Library/Caches/nvmtree` (macOS),
/// `%LOCALAPPDATA%\nvmtree\cache` (Windows), `$XDG_CACHE_HOME/nvmtree` or
/// `~/.cache/nvmtree` (Linux).
pub fn cache_path(file: &str) -> Option<PathBuf> {
    let dir = if cfg!(windows) {
        env_path("LOCALAPPDATA")?.join("nvmtree").join("cache")
    } else if cfg!(target_os = "macos") {
        env_path("HOME")?.join("Library/Caches/nvmtree")
    } else {
        env_path("XDG_CACHE_HOME")
            .or_else(|| env_path("HOME").map(|h| h.join(".cache")))?
            .join("nvmtree")
    };
    Some(dir.join(file))
}

/// Reads a cache file; `None` when it's missing or unreadable.
pub fn load_cache<T: DeserializeOwned>(path: Option<&Path>) -> Option<T> {
    serde_json::from_str(&fs::read_to_string(path?).ok()?).ok()
}

/// Writes a cache file atomically; failures are ignored (caches are optional).
pub fn save_cache(path: &Path, cache: &impl Serialize) {
    let Some(dir) = path.parent() else { return };
    let Ok(json) = serde_json::to_string(cache) else {
        return;
    };
    let tmp = path.with_extension("json.tmp");
    let _ = fs::create_dir_all(dir)
        .and_then(|_| fs::write(&tmp, json))
        .and_then(|_| fs::rename(&tmp, path));
}
