#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS OpenVPN integration component
//!
//! Wraps the OpenVPN client: detects the `openvpn` binary, reports its
//! version, launches it with a config file, and manages the `/etc/openvpn`
//! client configuration directory (`.conf` profiles and key material).

use std::path::{Path, PathBuf};
use std::process::Command;

/// Errors returned by OpenVPN operations.
#[derive(Debug)]
pub enum OpenVpnError {
    /// The `openvpn` binary could not be found.
    NotInstalled,
    /// A filesystem or process operation failed.
    Io(std::io::Error),
}

impl std::fmt::Display for OpenVpnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInstalled => write!(f, "openvpn not installed (looked for 'openvpn' on PATH)"),
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for OpenVpnError {}

impl From<std::io::Error> for OpenVpnError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Result alias for OpenVPN operations.
pub type OpenVpnResult<T> = Result<T, OpenVpnError>;

/// OpenVPN configuration
#[derive(Debug, Clone)]
pub struct OpenVPNConfig {
    pub config_path: PathBuf,
    pub key_path: PathBuf,
}

impl Default for OpenVPNConfig {
    fn default() -> Self {
        Self {
            config_path: PathBuf::from("/etc/openvpn/client"),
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
    pub fn with_key_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.key_path = path.into();
        self
    }

    /// List `.conf` client profiles in the configured config directory.
    /// Missing directory yields an empty list.
    pub fn list_profiles(&self) -> OpenVpnResult<Vec<PathBuf>> {
        list_by_ext(&self.config_path, &["conf"])
    }

    /// List key/certificate files (`.key`, `.crt`, `.pem`, `.p12`)
    /// in the configured key directory.
    pub fn list_keys(&self) -> OpenVpnResult<Vec<PathBuf>> {
        list_by_ext(&self.key_path, &["key", "crt", "pem", "p12", "ovpn"])
    }
}

/// A located OpenVPN installation.
#[derive(Debug, Clone)]
pub struct OpenVpn {
    binary: PathBuf,
}

impl OpenVpn {
    /// Detect the `openvpn` binary on PATH.
    pub fn detect() -> OpenVpnResult<Self> {
        find_on_path("openvpn")
            .map(|binary| Self { binary })
            .map_err(|_| OpenVpnError::NotInstalled)
    }

    /// Whether OpenVPN is installed.
    pub fn is_installed() -> bool {
        Self::detect().is_ok()
    }

    /// Path to the resolved binary.
    pub fn binary_path(&self) -> &Path {
        &self.binary
    }

    /// Query `openvpn --version` and return the first non-empty line
    /// (e.g. `OpenVPN 2.6.12 x86_64-pc-linux-gnu ...`).
    pub fn version(&self) -> OpenVpnResult<String> {
        let output = Command::new(&self.binary).arg("--version").output()?;
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned)
            .ok_or(OpenVpnError::NotInstalled)
    }

    /// Launch OpenVPN with `--config <file>` plus extra args
    /// (e.g. `--verb 3`). Requires appropriate privileges.
    pub fn launch(&self, config: &Path, extra: &[&str]) -> OpenVpnResult<std::process::Child> {
        let mut cmd = Command::new(&self.binary);
        cmd.arg("--config").arg(config);
        cmd.args(extra);
        Ok(cmd.spawn()?)
    }
}

fn find_on_path(name: &str) -> std::io::Result<PathBuf> {
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("{name} not found on PATH"),
    ))
}

fn list_by_ext(dir: &Path, exts: &[&str]) -> OpenVpnResult<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| exts.contains(&e))
        {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default_paths() {
        let config = OpenVPNConfig::new();
        assert_eq!(config.config_path, PathBuf::from("/etc/openvpn/client"));
        assert_eq!(config.key_path, PathBuf::from("/etc/openvpn/keys"));
    }

    #[test]
    fn test_list_profiles_filters_conf() {
        let tmp = std::env::temp_dir().join(format!("ovpn-prof-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("work.conf"), b"x").unwrap();
        std::fs::write(tmp.join("certs.pem"), b"x").unwrap();
        let config = OpenVPNConfig::new().with_config_path(&tmp);
        let profiles = config.list_profiles().unwrap();
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].file_name().unwrap(), "work.conf");
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_list_keys_filters_key_material() {
        let tmp = std::env::temp_dir().join(format!("ovpn-key-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("client.crt"), b"x").unwrap();
        std::fs::write(tmp.join("client.key"), b"x").unwrap();
        std::fs::write(tmp.join("readme.txt"), b"x").unwrap();
        let config = OpenVPNConfig::new().with_key_path(&tmp);
        assert_eq!(config.list_keys().unwrap().len(), 2);
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_missing_dirs_empty() {
        let config = OpenVPNConfig::new()
            .with_config_path("/nonexistent/ovpn-cfg-xyz")
            .with_key_path("/nonexistent/ovpn-key-xyz");
        assert!(config.list_profiles().unwrap().is_empty());
        assert!(config.list_keys().unwrap().is_empty());
    }

    #[test]
    fn test_builder_methods() {
        let config = OpenVPNConfig::new()
            .with_config_path("/a")
            .with_key_path("/b");
        assert_eq!(config.config_path, PathBuf::from("/a"));
        assert_eq!(config.key_path, PathBuf::from("/b"));
    }
}
