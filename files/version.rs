//! Static build info for Autodesk Advance Steel 2026.

pub const BUILD_VERSION: &str  = "v2.3.24";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "dd857240d82d";
pub const BUILD_TIMESTAMP: u64 = 1703629431;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Autodesk Advance Steel 2026", BUILD_VERSION, BUILD_CHANNEL)
}
