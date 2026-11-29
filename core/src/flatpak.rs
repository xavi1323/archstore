//! Read-only Flatpak discovery through the Flatpak CLI.
//!
//! This adapter lists configured remotes and installed refs and searches
//! configured remotes. It never installs, updates, removes, changes remotes,
//! refreshes metadata, or changes installation scope.

use std::io;
use std::process::Command;

use crate::{
    InstallScope, InstalledState, SoftwareId, SoftwareItem, SoftwareSource,
    metadata::MetadataCatalog,
};

/// Flatpak installation selected for a read-only query.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FlatpakScope {
    User,
    System,
}

impl FlatpakScope {
    const fn argument(self) -> &'static str {
        match self {
            Self::User => "--user",
            Self::System => "--system",
        }
    }
}

/// One configured Flatpak remote.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlatpakRemote {
    pub name: String,
    pub title: Option<String>,
    pub url: Option<String>,
    pub scope: FlatpakScope,
}

/// Whether an installed Flatpak ref is an application or runtime.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FlatpakRefKind {
    App,
    Runtime,
    Unknown,
}

/// One locally installed Flatpak ref.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlatpakRef {
    pub ref_id: String,
    pub kind: FlatpakRefKind,
    pub app_id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub version: Option<String>,
    pub branch: Option<String>,
    pub arch: Option<String>,
    pub origin: Option<String>,
    pub runtime: Option<String>,
    pub scope: FlatpakScope,
}

/// One application or runtime returned by `flatpak search`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlatpakSearchResult {
    pub app_id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub version: Option<String>,
    pub branch: Option<String>,
    pub remotes: Vec<String>,
    pub scope: FlatpakScope,
}

/// List remotes configured for exactly one installation scope.
pub fn remotes(scope: FlatpakScope) -> io::Result<Vec<FlatpakRemote>> {
    let output = run_flatpak(scope, &["remotes", "--columns=name,title,url"])?;
    parse_remotes(&output, scope)
}

/// List locally installed refs (applications and runtimes) in one scope.
pub fn installed_refs(scope: FlatpakScope) -> io::Result<Vec<FlatpakRef>> {
    let output = run_flatpak(
        scope,
        &[
            "list",
            "--columns=ref,name,description,version,branch,arch,origin,runtime",
        ],
    )?;
    parse_installed_refs(&output, scope)
}

/// Return installed Flatpak applications as unified software items, enriched only
/// when a local AppStream catalog declares the exact complete Flatpak ref.
pub fn installed_items_with_metadata(
    scope: FlatpakScope,
    catalog: &MetadataCatalog,
) -> io::Result<Vec<SoftwareItem>> {
    Ok(installed_refs(scope)?
        .into_iter()
        .filter_map(|reference| installed_app_item(reference, scope, catalog))
        .collect())
}

fn installed_app_item(
    reference: FlatpakRef,
    scope: FlatpakScope,
    catalog: &MetadataCatalog,
) -> Option<SoftwareItem> {
    if reference.kind != FlatpakRefKind::App {
        return None;
    }
    let mut item = SoftwareItem::new(
        SoftwareId::new(SoftwareSource::Flatpak, reference.ref_id),
        reference.name.unwrap_or(reference.app_id),
    );
    item.summary = reference.description;
    item.version = reference.version;
    item.installed_state = InstalledState::Installed;
    item.install_scope = match scope {
        FlatpakScope::User => InstallScope::User,
        FlatpakScope::System => InstallScope::System,
    };
    catalog.enrich_flatpak_item(&mut item);
    Some(item)
}

/// Search one installation's configured remotes without refreshing metadata.
pub fn search(query: &str, scope: FlatpakScope) -> io::Result<Vec<FlatpakSearchResult>> {
    let query = query.trim();
    if query.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "search query must not be empty",
        ));
    }

    let output = run_flatpak(
        scope,
        &[
            "search",
            "--columns=name,description,application,version,branch,remotes",
            query,
        ],
    )?;
    parse_search_results(&output, scope)
}

/// Retrieve permission metadata for an installed application without changing it.
pub fn installed_permissions(scope: FlatpakScope, app_id: &str) -> io::Result<String> {
    validate_argument(app_id, "application ID")?;
    let output = run_flatpak(scope, &["info", "--show-permissions", app_id])?;
    validate_metadata_size(output)
}

/// Retrieve an application's metadata from a configured remote without installing it.
/// The returned metadata is declarative input; callers must not treat it as trusted.
pub fn remote_metadata(scope: FlatpakScope, remote: &str, reference: &str) -> io::Result<String> {
    validate_argument(remote, "remote name")?;
    validate_argument(reference, "Flatpak ref")?;
    let output = run_flatpak(
        scope,
        &["remote-info", "--show-metadata", remote, reference],
    )?;
    validate_metadata_size(output)
}

const MAX_METADATA_BYTES: usize = 1024 * 1024;

fn validate_metadata_size(output: String) -> io::Result<String> {
    if output.len() > MAX_METADATA_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Flatpak metadata exceeds the 1 MiB size limit",
        ));
    }
    Ok(output)
}

fn validate_argument(value: &str, label: &str) -> io::Result<()> {
    if value.trim().is_empty()
        || value.starts_with('-')
        || value.chars().any(char::is_whitespace)
        || value.chars().any(char::is_control)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid Flatpak {label}"),
        ));
    }
    Ok(())
}

fn run_flatpak(scope: FlatpakScope, arguments: &[&str]) -> io::Result<String> {
    let output = Command::new("flatpak")
        .arg(scope.argument())
        .args(arguments)
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!(
            "flatpak {} failed ({}): {}",
            arguments.first().copied().unwrap_or("command"),
            output.status,
            stderr.trim()
        )));
    }

    String::from_utf8(output.stdout).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("flatpak returned non-UTF-8 output: {error}"),
        )
    })
}

/// Flatpak's `--columns` output is parsed conservatively as tab-delimited
/// fields. Reject unexpected row widths instead of silently misassigning data.
fn parse_rows(output: &str, expected_columns: usize) -> io::Result<Vec<Vec<String>>> {
    let mut rows = Vec::new();

    for (line_number, line) in output.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }

        let fields: Vec<String> = line
            .split('\t')
            .map(|field| field.trim().to_owned())
            .collect();
        if fields.len() != expected_columns {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "unexpected flatpak output on line {}: expected {} tab-delimited columns, got {}",
                    line_number + 1,
                    expected_columns,
                    fields.len()
                ),
            ));
        }
        rows.push(fields);
    }

    Ok(rows)
}

fn optional(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty() && value != "-").then(|| value.to_owned())
}

fn parse_remotes(output: &str, scope: FlatpakScope) -> io::Result<Vec<FlatpakRemote>> {
    parse_rows(output, 3)?
        .into_iter()
        .map(|row| {
            let name = optional(&row[0]).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "flatpak remote has no name")
            })?;
            Ok(FlatpakRemote {
                name,
                title: optional(&row[1]),
                url: optional(&row[2]),
                scope,
            })
        })
        .collect()
}

fn parse_installed_refs(output: &str, scope: FlatpakScope) -> io::Result<Vec<FlatpakRef>> {
    parse_rows(output, 8)?
        .into_iter()
        .map(|row| {
            let ref_id = optional(&row[0]).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "installed Flatpak ref is missing",
                )
            })?;
            let (kind, app_id) = match ref_id.split_once('/') {
                Some(("app", id)) | Some(("runtime", id)) => {
                    let kind = if ref_id.starts_with("app/") {
                        FlatpakRefKind::App
                    } else {
                        FlatpakRefKind::Runtime
                    };
                    (kind, id.split('/').next().unwrap_or(id).to_owned())
                }
                _ => (FlatpakRefKind::Unknown, ref_id.clone()),
            };
            Ok(FlatpakRef {
                ref_id,
                kind,
                app_id,
                name: optional(&row[1]),
                description: optional(&row[2]),
                version: optional(&row[3]),
                branch: optional(&row[4]),
                arch: optional(&row[5]),
                origin: optional(&row[6]),
                runtime: optional(&row[7]),
                scope,
            })
        })
        .collect()
}

fn parse_search_results(output: &str, scope: FlatpakScope) -> io::Result<Vec<FlatpakSearchResult>> {
    parse_rows(output, 6)?
        .into_iter()
        .map(|row| {
            let app_id = optional(&row[2]).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "flatpak search result is missing its application ID",
                )
            })?;
            Ok(FlatpakSearchResult {
                app_id,
                name: optional(&row[0]),
                description: optional(&row[1]),
                version: optional(&row[3]),
                branch: optional(&row[4]),
                remotes: row[5].split(',').filter_map(optional).collect(),
                scope,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_remotes_and_preserves_scope() {
        let parsed = parse_remotes(
            "flathub\tFlathub\thttps://dl.flathub.org/repo/\nlocal\t-\tfile:///srv/repo\n",
            FlatpakScope::User,
        )
        .unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, "flathub");
        assert_eq!(parsed[0].title.as_deref(), Some("Flathub"));
        assert_eq!(parsed[0].scope, FlatpakScope::User);
        assert_eq!(parsed[1].title, None);
    }

    #[test]
    fn installed_app_items_use_exact_full_flatpak_refs_for_metadata() {
        let catalog = MetadataCatalog::from_xml(
            r#"<components><component><id>org.example.Editor</id><name>Editor</name><bundles><bundle type="flatpak">app/org.example.Editor/x86_64/stable</bundle></bundles></component></components>"#,
        ).unwrap();
        let reference = FlatpakRef {
            ref_id: "app/org.example.Editor/x86_64/stable".into(),
            kind: FlatpakRefKind::App,
            app_id: "org.example.Editor".into(),
            name: Some("Editor".into()),
            description: None,
            version: Some("2.0".into()),
            branch: Some("stable".into()),
            arch: Some("x86_64".into()),
            origin: Some("flathub".into()),
            runtime: None,
            scope: FlatpakScope::User,
        };
        let item = installed_app_item(reference, FlatpakScope::User, &catalog).unwrap();
        assert_eq!(item.id.native_id, "app/org.example.Editor/x86_64/stable");
        assert_eq!(item.installed_state, InstalledState::Installed);
        assert_eq!(item.install_scope, InstallScope::User);
        assert_eq!(item.metadata.unwrap().component_id, "org.example.Editor");
    }

    #[test]
    fn parses_app_and_runtime_refs() {
        let parsed = parse_installed_refs(
            "app/org.example.Editor/x86_64/stable\tEditor\tText editor\t2.0\tstable\tx86_64\tflathub\torg.freedesktop.Platform/x86_64/24.08\nruntime/org.freedesktop.Platform/x86_64/24.08\tPlatform\tRuntime\t24.08\t24.08\tx86_64\tflathub\t-\n",
            FlatpakScope::System,
        )
        .unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].kind, FlatpakRefKind::App);
        assert_eq!(parsed[0].app_id, "org.example.Editor");
        assert_eq!(
            parsed[0].runtime.as_deref(),
            Some("org.freedesktop.Platform/x86_64/24.08")
        );
        assert_eq!(parsed[1].kind, FlatpakRefKind::Runtime);
        assert_eq!(parsed[1].scope, FlatpakScope::System);
    }

    #[test]
    fn parses_search_results_and_multiple_remotes() {
        let parsed = parse_search_results(
            "Editor\tA useful editor\torg.example.Editor\t2.0\tstable\tflathub,gnome-nightly\n",
            FlatpakScope::User,
        )
        .unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].app_id, "org.example.Editor");
        assert_eq!(parsed[0].remotes, ["flathub", "gnome-nightly"]);
    }

    #[test]
    fn rejects_unexpected_output_shape() {
        let error = parse_rows("only-one-column\n", 2).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn rejects_option_like_or_whitespace_arguments() {
        assert!(validate_argument("--system", "remote name").is_err());
        assert!(validate_argument("flathub stable", "remote name").is_err());
        assert!(validate_argument("org.example.App", "application ID").is_ok());
        assert!(validate_argument("app/org.example.App/x86_64/stable", "Flatpak ref").is_ok());
    }

    #[test]
    fn rejects_oversized_permission_metadata() {
        let output = "x".repeat(MAX_METADATA_BYTES + 1);
        let error = validate_metadata_size(output).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn rejects_empty_search_query() {
        let error = search("  ", FlatpakScope::User).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}
