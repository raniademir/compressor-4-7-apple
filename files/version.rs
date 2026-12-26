//! Static build info for Compressor 4 7 Apple.

pub const BUILD_VERSION: &str  = "v4.2.18";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "6f0c6c1f1d05";
pub const BUILD_TIMESTAMP: u64 = 1776079650;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Compressor 4 7 Apple", BUILD_VERSION, BUILD_CHANNEL)
}
