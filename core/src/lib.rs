//! Source-aware domain models for ArchStore.
//!
//! This crate intentionally contains no package-manager integration yet. It
//! defines the identities and transaction data that source adapters can share
//! without losing source-specific information.

use std::fmt;

/// A software source supported or planned by ArchStore.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SoftwareSource {
    /// Official repositories managed through pacman/libalpm.
    Arch,
    /// Arch User Repository build recipes.
    Aur,
    /// Flatpak remotes and refs.
    Flatpak,
    /// Locally installed AppImage files.
    AppImage,
}

impl fmt::Display for SoftwareSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Arch => "Arch",
            Self::Aur => "AUR",
            Self::Flatpak => "Flatpak",
            Self::AppImage => "AppImage",
        };
        f.write_str(name)
    }
}

/// Stable identity for an item within a specific software source.
///
/// Names are not globally unique. The source is therefore part of the key.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SoftwareId {
    pub source: SoftwareSource,
    pub native_id: String,
}

impl SoftwareId {
    #[must_use]
    pub fn new(source: SoftwareSource, native_id: impl Into<String>) -> Self {
        Self {
            source,
            native_id: native_id.into(),
        }
    }
}

/// Where an application or package is installed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstallScope {
    System,
    User,
    LocalFile,
    Unknown,
}

/// Current locally known installation state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstalledState {
    Installed,
    NotInstalled,
    UpdateAvailable,
    Unknown,
}

/// Minimal normalized software record.
///
/// Source-specific metadata should remain available in adapter-specific
/// structures rather than being discarded during normalization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SoftwareItem {
    pub id: SoftwareId,
    pub name: String,
    pub summary: Option<String>,
    pub version: Option<String>,
    pub installed_state: InstalledState,
    pub install_scope: InstallScope,
}

impl SoftwareItem {
    #[must_use]
    pub fn new(id: SoftwareId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            summary: None,
            version: None,
            installed_state: InstalledState::Unknown,
            install_scope: InstallScope::Unknown,
        }
    }
}

/// Requested operation in a reviewed transaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransactionAction {
    Install,
    Remove,
    Upgrade,
}

/// One resolved change in a transaction preview.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedChange {
    pub item: SoftwareId,
    pub action: TransactionAction,
    pub current_version: Option<String>,
    pub target_version: Option<String>,
    pub reason: Option<String>,
}

/// A source-specific transaction preview.
///
/// This is data for presentation and review, not an executable command.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransactionPlan {
    pub source: SoftwareSource,
    pub scope: InstallScope,
    pub changes: Vec<PlannedChange>,
    pub warnings: Vec<String>,
}

impl TransactionPlan {
    #[must_use]
    pub fn new(source: SoftwareSource, scope: InstallScope) -> Self {
        Self {
            source,
            scope,
            changes: Vec::new(),
            warnings: Vec::new(),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_native_name_from_different_sources_has_distinct_identity() {
        let arch = SoftwareId::new(SoftwareSource::Arch, "example");
        let aur = SoftwareId::new(SoftwareSource::Aur, "example");

        assert_ne!(arch, aur);
    }

    #[test]
    fn software_item_starts_with_unknown_install_state() {
        let item = SoftwareItem::new(
            SoftwareId::new(SoftwareSource::Flatpak, "org.example.App"),
            "Example App",
        );

        assert_eq!(item.installed_state, InstalledState::Unknown);
        assert_eq!(item.install_scope, InstallScope::Unknown);
    }

    #[test]
    fn empty_transaction_plan_is_detectable() {
        let plan = TransactionPlan::new(SoftwareSource::Arch, InstallScope::System);
        assert!(plan.is_empty());
    }

    #[test]
    fn transaction_plan_keeps_source_and_scope() {
        let mut plan = TransactionPlan::new(SoftwareSource::Aur, InstallScope::User);
        plan.changes.push(PlannedChange {
            item: SoftwareId::new(SoftwareSource::Aur, "example-git"),
            action: TransactionAction::Install,
            current_version: None,
            target_version: Some("1.0.r12.gabcdef".into()),
            reason: Some("Requested by user".into()),
        });

        assert_eq!(plan.source, SoftwareSource::Aur);
        assert_eq!(plan.scope, InstallScope::User);
        assert_eq!(plan.changes.len(), 1);
    }
}
