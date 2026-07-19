//! Plugin permission model.
//!
//! Plugins declare required capabilities in their `manifest.json` as a list of
//! [`Permission`] strings. The host loads the manifest, builds a
//! [`PermissionSet`] from the declarations, and exposes it to the plugin via
//! [`crate::descriptor::HostApiV1::permissions`] so the plugin (and any host
//! wrapper functions that touch restricted resources) can check whether an
//! operation is allowed before performing it.
//!
//! This module intentionally has no I/O — it is pure data + checks. All
//! enforcement is done by callers (the host when invoking a host-provided
//! service, or the plugin when calling back into the host).

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A single capability that a plugin can request from the host.
///
/// Each variant has a stable snake-case string form via [`Permission::as_str`]
/// that is what shows up in `manifest.json`. The `#[serde(rename_all = ...)]`
/// attribute on the enum ties the variants to those string forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    /// Read files from the filesystem.
    FsRead,
    /// Write files to the filesystem.
    FsWrite,
    /// Network access (HTTP, sockets).
    Network,
    /// Spawn subprocesses.
    Exec,
    /// Read environment variables.
    EnvRead,
    /// Render custom UI panels.
    UiPanel,
    /// Allocate large amounts of memory.
    LargeAlloc,
    /// Access the GPU.
    Gpu,
}

impl Permission {
    /// Stable string form used in manifests and log messages.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FsRead => "fs_read",
            Self::FsWrite => "fs_write",
            Self::Network => "network",
            Self::Exec => "exec",
            Self::EnvRead => "env_read",
            Self::UiPanel => "ui_panel",
            Self::LargeAlloc => "large_alloc",
            Self::Gpu => "gpu",
        }
    }
}

/// A set of [`Permission`]s granted to a single plugin instance.
///
/// Backed by a [`HashSet`] for O(1) membership checks. Cheap to clone because
/// the underlying [`HashSet`] uses reference-counted allocation semantics only
/// when wrapped in `Arc` — for our use we copy freely.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PermissionSet {
    granted: HashSet<Permission>,
}

impl PermissionSet {
    /// An empty set (no permissions granted).
    pub fn new() -> Self {
        Self::default()
    }

    /// Build a set from a `Vec<Permission>` (the natural manifest form).
    pub fn from_vec(perms: Vec<Permission>) -> Self {
        let mut s = Self::default();
        for p in perms {
            s.granted.insert(p);
        }
        s
    }

    /// Grant a single permission.
    pub fn grant(&mut self, p: Permission) {
        self.granted.insert(p);
    }

    /// Revoke a single permission. No-op if not granted.
    pub fn revoke(&mut self, p: Permission) {
        self.granted.remove(&p);
    }

    /// Returns `true` if the permission is granted.
    pub fn contains(&self, p: Permission) -> bool {
        self.granted.contains(&p)
    }

    /// Returns the number of distinct permissions granted.
    pub fn len(&self) -> usize {
        self.granted.len()
    }

    /// Returns `true` if no permissions are granted.
    pub fn is_empty(&self) -> bool {
        self.granted.is_empty()
    }

    /// Iterate over granted permissions (in unspecified order).
    pub fn iter(&self) -> impl Iterator<Item = &Permission> {
        self.granted.iter()
    }
}

/// Errors returned by [`check`] when a required permission is missing.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PermissionError {
    /// The required permission is not in the granted set.
    #[error("permission denied: plugin needs '{0}' but is not granted")]
    Denied(Permission),
    /// A manifest declared an unknown permission string.
    ///
    /// Used by [`parse_permission`] to reject typos like `"fsread"` instead of
    /// silently granting nothing.
    #[error("permission '{0}' is unknown")]
    Unknown(String),
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Check whether `perms` includes `required`.
///
/// Returns `Ok(())` when the permission is granted, `Err(Denied)` otherwise.
/// This is the primary entry point used by host wrappers and plugin code.
pub fn check(perms: &PermissionSet, required: Permission) -> Result<(), PermissionError> {
    if perms.contains(required) {
        Ok(())
    } else {
        Err(PermissionError::Denied(required))
    }
}

/// Parse a string into a [`Permission`], rejecting unknown values.
///
/// Used when reading `manifest.json` to surface typos early.
pub fn parse_permission(s: &str) -> Result<Permission, PermissionError> {
    match s {
        "fs_read" => Ok(Permission::FsRead),
        "fs_write" => Ok(Permission::FsWrite),
        "network" => Ok(Permission::Network),
        "exec" => Ok(Permission::Exec),
        "env_read" => Ok(Permission::EnvRead),
        "ui_panel" => Ok(Permission::UiPanel),
        "large_alloc" => Ok(Permission::LargeAlloc),
        "gpu" => Ok(Permission::Gpu),
        _ => Err(PermissionError::Unknown(s.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_set_denies_all() {
        let perms = PermissionSet::new();
        assert!(!perms.contains(Permission::FsRead));
        assert!(!perms.contains(Permission::Network));
        assert!(check(&perms, Permission::FsRead).is_err());
    }

    #[test]
    fn grant_and_revoke() {
        let mut perms = PermissionSet::new();
        perms.grant(Permission::FsRead);
        assert!(perms.contains(Permission::FsRead));
        perms.revoke(Permission::FsRead);
        assert!(!perms.contains(Permission::FsRead));
    }

    #[test]
    fn from_vec_dedupes() {
        let perms = PermissionSet::from_vec(vec![
            Permission::FsRead,
            Permission::FsRead,
            Permission::Network,
        ]);
        assert_eq!(perms.len(), 2);
    }

    #[test]
    fn as_str_round_trip() {
        for p in [
            Permission::FsRead,
            Permission::FsWrite,
            Permission::Network,
            Permission::Exec,
            Permission::EnvRead,
            Permission::UiPanel,
            Permission::LargeAlloc,
            Permission::Gpu,
        ] {
            assert_eq!(parse_permission(p.as_str()).unwrap(), p);
        }
    }

    #[test]
    fn parse_unknown_errors() {
        assert!(matches!(
            parse_permission("fsread"),
            Err(PermissionError::Unknown(_))
        ));
        assert!(parse_permission("").is_err());
    }

    #[test]
    fn iter_covers_all() {
        let perms = PermissionSet::from_vec(vec![
            Permission::FsRead,
            Permission::Network,
            Permission::Exec,
        ]);
        let collected: HashSet<_> = perms.iter().copied().collect();
        assert!(collected.contains(&Permission::FsRead));
        assert!(collected.contains(&Permission::Network));
        assert!(collected.contains(&Permission::Exec));
    }
}
