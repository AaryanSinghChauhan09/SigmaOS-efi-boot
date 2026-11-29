//! SigmaOS EFI Boot
//!
//! Unified EFI boot entry manager. Maintains a list of `BootEntry` records,
//! each with a label, EFI path, and kernel command-line. Exactly one entry
//! is active at a time. Integrates with SigmaOS generation management for
//! rollback-aware boot ordering.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

/// A single EFI boot entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BootEntry {
    /// Human-readable label shown in the EFI menu.
    pub label: String,
    /// Path to the EFI binary (e.g. `/EFI/sigma/sigma.efi`).
    pub path: PathBuf,
    /// Kernel command line parameters.
    pub cmdline: String,
}

/// Manages the full set of EFI boot entries.
#[derive(Debug, Serialize, Deserialize)]
pub struct BootManager {
    entries: Vec<BootEntry>,
    active_label: Option<String>,
}

#[derive(Debug, Error, PartialEq)]
pub enum BootError {
    #[error("entry with label '{0}' already exists")]
    DuplicateLabel(String),
    #[error("entry with label '{0}' not found")]
    NotFound(String),
    #[error("label must not be empty")]
    EmptyLabel,
    #[error("path must not be empty")]
    EmptyPath,
    #[error("cannot remove the active boot entry")]
    RemoveActive,
}

impl BootManager {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            active_label: None,
        }
    }

    /// Add a new boot entry. Labels must be unique.
    pub fn add_entry(&mut self, entry: BootEntry) -> Result<(), BootError> {
        if entry.label.is_empty() {
            return Err(BootError::EmptyLabel);
        }
        if entry.path.as_os_str().is_empty() {
            return Err(BootError::EmptyPath);
        }
        if self.entries.iter().any(|e| e.label == entry.label) {
            return Err(BootError::DuplicateLabel(entry.label.clone()));
        }
        // Auto-activate first entry
        if self.entries.is_empty() {
            self.active_label = Some(entry.label.clone());
        }
        self.entries.push(entry);
        Ok(())
    }

    /// Remove a boot entry by label. Cannot remove the active entry.
    pub fn remove_entry(&mut self, label: &str) -> Result<(), BootError> {
        if self.active_label.as_deref() == Some(label) {
            return Err(BootError::RemoveActive);
        }
        let before = self.entries.len();
        self.entries.retain(|e| e.label != label);
        if self.entries.len() == before {
            return Err(BootError::NotFound(label.to_string()));
        }
        Ok(())
    }

    /// Set the active boot entry by label.
    pub fn set_active(&mut self, label: &str) -> Result<(), BootError> {
        if !self.entries.iter().any(|e| e.label == label) {
            return Err(BootError::NotFound(label.to_string()));
        }
        self.active_label = Some(label.to_string());
        Ok(())
    }

    /// Return the active boot entry.
    pub fn active_entry(&self) -> Option<&BootEntry> {
        self.active_label
            .as_ref()
            .and_then(|lbl| self.entries.iter().find(|e| e.label == *lbl))
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// All boot entries in registration order.
    pub fn entries(&self) -> &[BootEntry] {
        &self.entries
    }
}

impl Default for BootManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(label: &str) -> BootEntry {
        BootEntry {
            label: label.to_string(),
            path: PathBuf::from(format!("/EFI/sigma/{}.efi", label)),
            cmdline: "root=/dev/sda1 quiet".to_string(),
        }
    }

    // Arrange: new BootManager, add "sigma-gen-1"
    // Act: add_entry, active_entry
    // Assert: first entry auto-activated
    #[test]
    fn test_first_entry_is_auto_activated_aaa() {
        let mut mgr = BootManager::new();
        mgr.add_entry(entry("sigma-gen-1")).unwrap();
        assert_eq!(mgr.active_entry().unwrap().label, "sigma-gen-1");
    }

    // Arrange: manager with "gen-1", add "gen-2", set_active("gen-2")
    // Act: active_entry
    // Assert: gen-2 is now active
    #[test]
    fn test_set_active_switches_active_entry_aaa() {
        let mut mgr = BootManager::new();
        mgr.add_entry(entry("gen-1")).unwrap();
        mgr.add_entry(entry("gen-2")).unwrap();
        mgr.set_active("gen-2").unwrap();
        assert_eq!(mgr.active_entry().unwrap().label, "gen-2");
    }

    // Arrange: duplicate label
    // Act: add_entry twice with same label
    // Assert: DuplicateLabel error
    #[test]
    fn test_duplicate_label_rejected_aaa() {
        let mut mgr = BootManager::new();
        mgr.add_entry(entry("gen-1")).unwrap();
        let err = mgr.add_entry(entry("gen-1")).unwrap_err();
        assert_eq!(err, BootError::DuplicateLabel("gen-1".to_string()));
    }

    // Arrange: manager with gen-1 (active) and gen-2
    // Act: remove_entry("gen-1")
    // Assert: RemoveActive error
    #[test]
    fn test_cannot_remove_active_entry_aaa() {
        let mut mgr = BootManager::new();
        mgr.add_entry(entry("gen-1")).unwrap();
        mgr.add_entry(entry("gen-2")).unwrap();
        let err = mgr.remove_entry("gen-1").unwrap_err();
        assert_eq!(err, BootError::RemoveActive);
    }

    // Arrange: manager with gen-1 and gen-2
    // Act: remove_entry("gen-2")
    // Assert: entry_count decreases to 1
    #[test]
    fn test_remove_non_active_entry_aaa() {
        let mut mgr = BootManager::new();
        mgr.add_entry(entry("gen-1")).unwrap();
        mgr.add_entry(entry("gen-2")).unwrap();
        mgr.remove_entry("gen-2").unwrap();
        assert_eq!(mgr.entry_count(), 1);
    }

    // Arrange: set_active on non-existent label
    // Act: set_active("unknown")
    // Assert: NotFound error
    #[test]
    fn test_set_active_unknown_label_returns_not_found_aaa() {
        let mut mgr = BootManager::new();
        mgr.add_entry(entry("gen-1")).unwrap();
        let err = mgr.set_active("unknown").unwrap_err();
        assert_eq!(err, BootError::NotFound("unknown".to_string()));
    }
}
