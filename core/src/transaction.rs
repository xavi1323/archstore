//! Validation helpers for reviewed, data-only package transaction plans.
//! This module deliberately does not execute commands or resolve dependencies.

use std::collections::HashSet;

use crate::{InstallScope, PlannedChange, SoftwareSource, TransactionAction, TransactionPlan};

const MAX_CHANGES: usize = 256;
const MAX_TEXT_BYTES: usize = 4096;

/// Validate a source-specific preview before presenting it to the user.
/// This does not guarantee that a package manager will accept or execute it.
pub fn validate_preview(plan: &TransactionPlan) -> Result<(), String> {
    if plan.changes.is_empty() {
        return Err("transaction preview contains no changes".into());
    }
    if plan.changes.len() > MAX_CHANGES {
        return Err(format!("transaction preview exceeds {MAX_CHANGES} changes"));
    }
    let mut identities = HashSet::with_capacity(plan.changes.len());
    for change in &plan.changes {
        if change.item.source != plan.source {
            return Err("preview mixes software sources".into());
        }
        if change.item.native_id.is_empty()
            || change.item.native_id.len() > MAX_TEXT_BYTES
            || change.item.native_id.chars().any(char::is_control)
        {
            return Err("preview contains an invalid package identity".into());
        }
        if !identities.insert(change.item.native_id.as_str()) {
            return Err("preview contains duplicate package identities".into());
        }
        if change
            .current_version
            .as_ref()
            .is_some_and(|v| v.len() > MAX_TEXT_BYTES)
            || change
                .target_version
                .as_ref()
                .is_some_and(|v| v.len() > MAX_TEXT_BYTES)
            || change
                .reason
                .as_ref()
                .is_some_and(|v| v.len() > MAX_TEXT_BYTES)
        {
            return Err("preview field exceeds the text limit".into());
        }
    }
    match plan.source {
        SoftwareSource::Arch if plan.scope != InstallScope::System => {
            return Err("official Arch packages require system scope".into());
        }
        SoftwareSource::Aur if plan.scope != InstallScope::User => {
            return Err("AUR build preparation must use unprivileged user scope".into());
        }
        SoftwareSource::Flatpak
            if !matches!(plan.scope, InstallScope::User | InstallScope::System) =>
        {
            return Err("Flatpak previews require user or system scope".into());
        }
        SoftwareSource::AppImage if plan.scope != InstallScope::LocalFile => {
            return Err("AppImage previews require local-file scope".into());
        }
        _ => {}
    }
    for warning in &plan.warnings {
        if warning.len() > MAX_TEXT_BYTES || warning.chars().any(char::is_control) {
            return Err("preview contains an invalid warning".into());
        }
    }
    Ok(())
}

/// Construct a minimal preview from an explicitly selected item.
/// Dependency resolution, conflict checks, repository freshness and transaction
/// execution are intentionally left to later source-specific implementations.
pub fn single_item_preview(
    source: SoftwareSource,
    scope: InstallScope,
    item_id: impl Into<String>,
    action: TransactionAction,
    current_version: Option<String>,
    target_version: Option<String>,
) -> Result<TransactionPlan, String> {
    let mut plan = TransactionPlan::new(source, scope);
    plan.changes.push(PlannedChange {
        item: crate::SoftwareId::new(source, item_id),
        action,
        current_version,
        target_version,
        reason: Some("Explicitly selected item; dependency resolution not performed".into()),
    });
    plan.warnings.push("This is a provisional preview only. Dependencies, conflicts, signatures, disk space, and repository state have not been resolved or checked.".into());
    if source == SoftwareSource::Arch {
        plan.warnings.push("Official repository operations must use a full system upgrade context; partial upgrades are not supported.".into());
    }
    if source == SoftwareSource::Aur {
        plan.warnings.push("AUR build preparation and execution are not implemented. PKGBUILD content must be reviewed and built as an unprivileged user.".into());
    }
    validate_preview(&plan)?;
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_single_item_preview_and_provisional_warning() {
        let plan = single_item_preview(
            SoftwareSource::Flatpak,
            InstallScope::User,
            "app/org.example.App/x86_64/stable",
            TransactionAction::Install,
            None,
            Some("1.0".into()),
        )
        .unwrap();
        assert_eq!(plan.changes.len(), 1);
        assert!(!plan.warnings.is_empty());
    }

    #[test]
    fn rejects_source_scope_mismatch() {
        let plan = TransactionPlan::new(SoftwareSource::Arch, InstallScope::User);
        assert!(validate_preview(&plan).is_err());
    }

    #[test]
    fn rejects_mixed_sources_and_duplicate_identity() {
        let mut plan = TransactionPlan::new(SoftwareSource::Aur, InstallScope::User);
        plan.changes.push(PlannedChange {
            item: crate::SoftwareId::new(SoftwareSource::Arch, "pkg"),
            action: TransactionAction::Install,
            current_version: None,
            target_version: None,
            reason: None,
        });
        assert!(validate_preview(&plan).is_err());
        plan.changes[0].item.source = SoftwareSource::Aur;
        plan.changes.push(plan.changes[0].clone());
        assert!(validate_preview(&plan).is_err());
    }

    #[test]
    fn rejects_empty_plan() {
        assert!(
            validate_preview(&TransactionPlan::new(
                SoftwareSource::Flatpak,
                InstallScope::User
            ))
            .is_err()
        );
    }
}
