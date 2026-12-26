//! Static build info for Signal Desktop Beta.

pub const BUILD_VERSION: &str  = "v2.0.3";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "3d50f3974de8";
pub const BUILD_TIMESTAMP: u64 = 1703978226;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Signal Desktop Beta", BUILD_VERSION, BUILD_CHANNEL)
}
