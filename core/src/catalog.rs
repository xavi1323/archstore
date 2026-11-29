//! Unified, source-aware software catalog operations.

use std::collections::HashSet;

use crate::{SoftwareId, SoftwareItem};

/// Merge results from multiple source adapters without collapsing distinct
/// packages that happen to share a display name.
#[must_use]
pub fn merge_results<I>(sources: I) -> Vec<SoftwareItem>
where
    I: IntoIterator<Item = Vec<SoftwareItem>>,
{
    let mut seen = HashSet::<SoftwareId>::new();
    let mut merged = Vec::new();

    for item in sources.into_iter().flatten() {
        if seen.insert(item.id.clone()) {
            merged.push(item);
        }
    }

    merged.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.id.source.to_string().cmp(&right.id.source.to_string()))
            .then_with(|| left.id.native_id.cmp(&right.id.native_id))
    });
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SoftwareId, SoftwareSource};

    fn item(source: SoftwareSource, native_id: &str, name: &str) -> SoftwareItem {
        SoftwareItem::new(SoftwareId::new(source, native_id), name)
    }

    #[test]
    fn same_name_from_different_sources_is_preserved() {
        let merged = merge_results([
            vec![item(SoftwareSource::Arch, "foo", "Foo")],
            vec![item(SoftwareSource::Aur, "foo", "Foo")],
        ]);
        assert_eq!(merged.len(), 2);
    }

    #[test]
    fn duplicate_source_identity_is_removed() {
        let merged = merge_results([
            vec![item(SoftwareSource::Arch, "foo", "Foo")],
            vec![item(SoftwareSource::Arch, "foo", "Foo")],
        ]);
        assert_eq!(merged.len(), 1);
    }
}
