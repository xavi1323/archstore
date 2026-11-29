//! Read-only adapter for searching the configured pacman repositories.
//!
//! This first implementation delegates discovery to the pacman executable so
//! it automatically honors the machine's pacman.conf, mirror list, and enabled
//! repositories. It never synchronizes databases or changes installed state.
//! A direct libalpm backend remains a follow-up once config loading and ABI
//! compatibility are validated on supported Arch systems.

use std::io;
use std::process::Command;

use crate::{
    metadata::MetadataCatalog, InstallScope, InstalledState, SoftwareId, SoftwareItem,
    SoftwareSource,
};

/// One parsed result from `pacman -Ss`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchSearchResult {
    pub repository: String,
    pub item: SoftwareItem,
}

/// Search cached official repository databases and enrich results from local AppStream catalogs.
/// The catalog is read-only and must already have been loaded by the caller.
pub fn search_with_metadata(
    query: &str,
    catalog: &MetadataCatalog,
) -> io::Result<Vec<ArchSearchResult>> {
    let mut results = search(query)?;
    for result in &mut results {
        catalog.enrich_arch_item(&mut result.item);
    }
    Ok(results)
}

/// Search the already-cached official repository databases.
///
/// This is read-only: it does not run `-Sy`, install, remove, or upgrade
/// packages. An empty query is rejected to avoid an unexpectedly broad scan.
pub fn search(query: &str) -> io::Result<Vec<ArchSearchResult>> {
    let query = query.trim();
    if query.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "search query must not be empty",
        ));
    }

    let output = Command::new("pacman")
        .args(["-Ss", "--color", "never", query])
        .output()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let results = parse_search_output(&stdout);

    if !output.status.success() && results.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!(
            "pacman search failed ({}): {}",
            output.status,
            stderr.trim()
        )));
    }

    Ok(results)
}

fn parse_search_output(output: &str) -> Vec<ArchSearchResult> {
    let mut results = Vec::new();
    let mut current: Option<ArchSearchResult> = None;

    for line in output.lines() {
        if !line.chars().next().is_some_and(char::is_whitespace) && !line.trim().is_empty() {
            if let Some(result) = current.take() {
                results.push(result);
            }

            let mut fields = line.split_whitespace();
            let Some(repo_package) = fields.next() else {
                continue;
            };
            let Some((repository, package_name)) = repo_package.split_once('/') else {
                continue;
            };
            let version = fields.next().map(str::to_owned);
            let mut item = SoftwareItem::new(
                SoftwareId::new(SoftwareSource::Arch, package_name),
                package_name,
            );
            item.version = version;
            item.installed_state = InstalledState::Unknown;
            item.install_scope = InstallScope::System;
            current = Some(ArchSearchResult {
                repository: repository.to_owned(),
                item,
            });
        } else if let Some(result) = current.as_mut() {
            let description = line.trim();
            if !description.is_empty() {
                result.item.summary = Some(description.to_owned());
            }
        }
    }

    if let Some(result) = current {
        results.push(result);
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repository_package_version_and_description() {
        let parsed = parse_search_output("extra/firefox 130.0-1\n    Fast, private web browser\n");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].repository, "extra");
        assert_eq!(parsed[0].item.name, "firefox");
        assert_eq!(parsed[0].item.version.as_deref(), Some("130.0-1"));
        assert_eq!(
            parsed[0].item.summary.as_deref(),
            Some("Fast, private web browser")
        );
    }

    #[test]
    fn ignores_malformed_header_lines() {
        assert!(parse_search_output("not-a-package-header\n").is_empty());
    }
}
