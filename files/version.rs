//! Static build info for Balenaetcher Pro.

pub const BUILD_VERSION: &str  = "v3.8.16";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "92126a0bc37c";
pub const BUILD_TIMESTAMP: u64 = 1736791242;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Balenaetcher Pro", BUILD_VERSION, BUILD_CHANNEL)
}
