#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS OpenVPN integration component
//!
//! Provides OpenVPN client configuration and management for SigmaOS.

use std::path::PathBuf;

/// OpenVPN configuration
#[derive(Debug, Clone)]
pub struct OpenVPNConfig {
    pub config_path: PathBuf,
    pub key_path: PathBuf,
}

impl Default for OpenVPNConfig {
    fn default() -> Self {
        Self {
            config_path: PathBuf::from("/etc/openvpn"),
            key_path: PathBuf::from("/etc/openvpn/keys"),
        }
    }
}

impl OpenVPNConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_config_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.config_path = path.into();
        self
    }
}

/// Check if OpenVPN is installed
pub fn is_openvpn_installed() -> bool {
    std::process::Command::new("openvpn")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_openvpn_config_default() {
        let config = OpenVPNConfig::new();
        assert_eq!(config.config_path, PathBuf::from("/etc/openvpn"));
    }
}
