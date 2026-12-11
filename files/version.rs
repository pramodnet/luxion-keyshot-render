//! Static build info for Luxion Keyshot Render.

pub const BUILD_VERSION: &str  = "v4.9.7";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "0f6d079d3b5b";
pub const BUILD_TIMESTAMP: u64 = 1711765809;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Luxion Keyshot Render", BUILD_VERSION, BUILD_CHANNEL)
}
