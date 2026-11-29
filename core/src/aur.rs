//! Read-only client for the official AUR RPC v5 API.
//!
//! This module only discovers package metadata. It does not download or execute
//! PKGBUILDs. AUR build recipes are untrusted user-submitted code and must be
//! inspected before any build step.

use std::error::Error;
use std::io::Read;

use reqwest::blocking::Client;
use serde::Deserialize;

use crate::{InstallScope, InstalledState, SoftwareId, SoftwareItem, SoftwareSource};

const AUR_RPC_BASE: &str = "https://aur.archlinux.org/rpc/v5/";
const MAX_INFO_PACKAGES: usize = 200;
const MAX_AUR_REQUEST_URI_BYTES: usize = 4000;
const MAX_PKGBUILD_BYTES: u64 = 1024 * 1024;

type AurResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// A package record returned by the AUR RPC v5 API.
///
/// Search results omit the dependency and metadata arrays; info results include
/// them when the package has values for those fields.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct AurPackage {
    #[serde(rename = "ID", default)]
    pub id: Option<u64>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "PackageBaseID", default)]
    pub package_base_id: Option<u64>,
    #[serde(rename = "Version", default)]
    pub version: String,
    #[serde(rename = "Description", default)]
    pub description: Option<String>,
    #[serde(rename = "PackageBase", default)]
    pub package_base: Option<String>,
    #[serde(rename = "Maintainer", default)]
    pub maintainer: Option<String>,
    #[serde(rename = "NumVotes", default)]
    pub votes: u64,
    #[serde(rename = "Popularity", default)]
    pub popularity: f64,
    #[serde(rename = "OutOfDate", default)]
    pub out_of_date: Option<i64>,
    #[serde(rename = "URL", default)]
    pub upstream_url: Option<String>,
    #[serde(rename = "URLPath", default)]
    pub package_url_path: Option<String>,
    #[serde(rename = "FirstSubmitted", default)]
    pub first_submitted: Option<i64>,
    #[serde(rename = "LastModified", default)]
    pub last_modified: Option<i64>,
    #[serde(rename = "Depends", default)]
    pub depends: Option<Vec<String>>,
    #[serde(rename = "MakeDepends", default)]
    pub make_depends: Option<Vec<String>>,
    #[serde(rename = "OptDepends", default)]
    pub optional_depends: Option<Vec<String>>,
    #[serde(rename = "CheckDepends", default)]
    pub check_depends: Option<Vec<String>>,
    #[serde(rename = "Conflicts", default)]
    pub conflicts: Option<Vec<String>>,
    #[serde(rename = "Provides", default)]
    pub provides: Option<Vec<String>>,
    #[serde(rename = "Replaces", default)]
    pub replaces: Option<Vec<String>>,
    #[serde(rename = "Groups", default)]
    pub groups: Option<Vec<String>>,
    #[serde(rename = "License", default)]
    pub licenses: Option<Vec<String>>,
    #[serde(rename = "Keywords", default)]
    pub keywords: Option<Vec<String>>,
}

impl AurPackage {
    /// Convert AUR metadata to the common catalog record without losing the
    /// AUR package name as its native identity.
    #[must_use]
    pub fn into_software_item(self) -> SoftwareItem {
        let mut item = SoftwareItem::new(
            SoftwareId::new(SoftwareSource::Aur, self.name.clone()),
            self.name,
        );
        item.summary = self.description;
        item.version = (!self.version.is_empty()).then_some(self.version);
        item.installed_state = InstalledState::Unknown;
        item.install_scope = InstallScope::User;
        item
    }
}

#[derive(Debug, Deserialize)]
struct AurRpcResponse {
    #[serde(rename = "type")]
    response_type: String,
    #[serde(default)]
    results: Vec<AurPackage>,
    #[serde(default)]
    error: Option<String>,
}

/// Small, timeout-bounded client for the AUR RPC v5 API.
#[derive(Clone, Debug)]
pub struct AurClient {
    http: Client,
}

impl Default for AurClient {
    fn default() -> Self {
        Self::new().expect("default HTTP client configuration is valid")
    }
}

impl AurClient {
    pub fn new() -> AurResult<Self> {
        let http = Client::builder()
            .user_agent(concat!("ArchStore/", env!("CARGO_PKG_VERSION")))
            .timeout(std::time::Duration::from_secs(15))
            .build()?;
        Ok(Self { http })
    }

    /// Search by package name and description using the AUR's name-desc mode.
    pub fn search(&self, query: &str) -> AurResult<Vec<AurPackage>> {
        let query = query.trim();
        if query.chars().count() < 2 {
            return Err("AUR search query must contain at least two characters".into());
        }

        let mut url = reqwest::Url::parse(AUR_RPC_BASE)?;
        url.path_segments_mut()
            .map_err(|_| "AUR RPC URL cannot accept path segments")?
            .push("search")
            .push(query);
        url.query_pairs_mut().append_pair("by", "name-desc");

        let response: AurRpcResponse = self.http.get(url).send()?.error_for_status()?.json()?;
        if response.response_type != "search" {
            return Err(response
                .error
                .unwrap_or_else(|| "AUR returned an unexpected response type".to_owned())
                .into());
        }
        Ok(response.results)
    }

    /// Retrieve detailed metadata for exact AUR package names.
    ///
    /// The AUR API accepts multiple arg[] values. Requests are kept below the
    /// documented URI-size limit by capping a batch at 200 package names.
    pub fn info(&self, package_names: &[&str]) -> AurResult<Vec<AurPackage>> {
        if package_names.is_empty() {
            return Err("AUR info requires at least one package name".into());
        }
        if package_names.len() > MAX_INFO_PACKAGES {
            return Err(format!(
                "AUR info accepts at most {MAX_INFO_PACKAGES} package names per request"
            )
            .into());
        }

        let names: Vec<&str> = package_names
            .iter()
            .map(|name| name.trim())
            .filter(|name| !name.is_empty())
            .collect();
        if names.len() != package_names.len() {
            return Err("AUR package names must not be empty".into());
        }

        let mut url = reqwest::Url::parse(AUR_RPC_BASE)?;
        url.path_segments_mut()
            .map_err(|_| "AUR RPC URL cannot accept path segments")?
            .push("info");
        {
            let mut query = url.query_pairs_mut();
            for name in names {
                query.append_pair("arg[]", validate_package_base(name)?);
            }
        }
        if url.as_str().len() > MAX_AUR_REQUEST_URI_BYTES {
            return Err("AUR info request exceeds the safe URI-size limit; split the batch".into());
        }

        let response: AurRpcResponse = self.http.get(url).send()?.error_for_status()?.json()?;
        if response.response_type != "multiinfo" {
            return Err(response
                .error
                .unwrap_or_else(|| "AUR returned an unexpected response type".to_owned())
                .into());
        }
        Ok(response.results)
    }

    /// Fetch a package build file as plain text for inspection only.
    ///
    /// The fixed AUR cgit host is used, package-base names and relative file
    /// paths are validated, and each response is capped at 1 MiB. Returned
    /// content is never interpreted or executed.
    pub fn fetch_build_file(&self, package_base: &str, file_path: &str) -> AurResult<String> {
        let package_base = validate_package_base(package_base)?;
        let file_path = validate_build_file_path(file_path)?;
        let mut url = reqwest::Url::parse("https://aur.archlinux.org/cgit/aur.git/")?;
        {
            let mut segments = url
                .path_segments_mut()
                .map_err(|_| "AUR cgit URL cannot accept path segments")?;
            segments.push("plain");
            for segment in file_path.split('/') {
                segments.push(segment);
            }
        }
        url.query_pairs_mut().append_pair("h", package_base);

        let response = self.http.get(url).send()?.error_for_status()?;
        if response
            .content_length()
            .is_some_and(|length| length > MAX_PKGBUILD_BYTES)
        {
            return Err("AUR build file exceeds the 1 MiB response limit".into());
        }

        let mut bytes = Vec::new();
        response
            .take(MAX_PKGBUILD_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_PKGBUILD_BYTES {
            return Err("AUR build file exceeds the 1 MiB response limit".into());
        }
        Ok(String::from_utf8(bytes)?)
    }

    /// Convenience wrapper for the package's PKGBUILD.
    pub fn fetch_pkgbuild(&self, package_base: &str) -> AurResult<String> {
        self.fetch_build_file(package_base, "PKGBUILD")
    }

    /// Convenience wrapper for the package's generated source metadata.
    ///
    /// The returned `.SRCINFO` is inert text and should be passed to the
    /// dedicated parser rather than evaluated or interpreted as shell code.
    pub fn fetch_srcinfo(&self, package_base: &str) -> AurResult<String> {
        self.fetch_build_file(package_base, ".SRCINFO")
    }
}

fn validate_package_base(package_base: &str) -> AurResult<&str> {
    let valid = !package_base.is_empty()
        && package_base.len() <= 255
        && package_base
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"@._+-".contains(&byte));
    if !valid {
        return Err("invalid AUR package base name".into());
    }
    Ok(package_base)
}

fn validate_build_file_path(file_path: &str) -> AurResult<&str> {
    let valid = !file_path.is_empty()
        && file_path.len() <= 1024
        && !file_path.starts_with('/')
        && file_path.split('/').all(|segment| {
            !segment.is_empty()
                && segment != "."
                && segment != ".."
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"@._+-".contains(&byte))
        });
    if !valid {
        return Err("invalid AUR build-file path".into());
    }
    Ok(file_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_package() -> AurPackage {
        AurPackage {
            id: Some(42),
            name: "example-git".into(),
            package_base_id: Some(41),
            version: "1.2.3.r4.gabc".into(),
            description: Some("Example package".into()),
            package_base: Some("example-git".into()),
            maintainer: None,
            votes: 4,
            popularity: 0.2,
            out_of_date: None,
            upstream_url: Some("https://example.org".into()),
            package_url_path: Some("/cgit/aur.git/snapshot/example-git.tar.gz".into()),
            first_submitted: Some(1_700_000_000),
            last_modified: Some(1_700_000_100),
            depends: Some(vec!["glibc".into()]),
            make_depends: Some(vec!["git".into()]),
            optional_depends: None,
            check_depends: Some(vec!["check".into()]),
            conflicts: None,
            provides: Some(vec!["example".into()]),
            replaces: None,
            groups: None,
            licenses: Some(vec!["MIT".into()]),
            keywords: Some(vec!["example".into()]),
        }
    }

    #[test]
    fn converts_aur_result_to_source_aware_catalog_item() {
        let item = sample_package().into_software_item();
        assert_eq!(item.id.source, SoftwareSource::Aur);
        assert_eq!(item.id.native_id, "example-git");
        assert_eq!(item.version.as_deref(), Some("1.2.3.r4.gabc"));
    }

    #[test]
    fn deserializes_search_records_without_detail_fields() {
        let json = r#"{"type":"search","results":[{"Name":"demo","Version":"1.0-1"}]}"#;
        let response: AurRpcResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.response_type, "search");
        assert_eq!(response.results[0].name, "demo");
        assert_eq!(response.results[0].depends, None);
    }

    #[test]
    fn deserializes_detailed_info_records() {
        let json = r#"{"type":"multiinfo","results":[{"Name":"demo","Version":"1.0-1","Depends":["glibc"],"License":["MIT"]}]}"#;
        let response: AurRpcResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.response_type, "multiinfo");
        assert_eq!(
            response.results[0].depends.as_deref(),
            Some(["glibc".to_owned()].as_slice())
        );
        assert_eq!(
            response.results[0].licenses.as_deref(),
            Some(["MIT".to_owned()].as_slice())
        );
    }

    #[test]
    fn rejects_empty_search_queries_before_network_access() {
        let client = AurClient::new().unwrap();
        assert!(client.search(" ").is_err());
        assert!(client.search("x").is_err());
    }

    #[test]
    fn rejects_empty_info_requests_before_network_access() {
        let client = AurClient::new().unwrap();
        assert!(client.info(&[]).is_err());
        assert!(client.info(&["demo", " "]).is_err());
    }

    #[test]
    fn validates_package_base_before_build_file_request() {
        assert_eq!(validate_package_base("paru-bin").unwrap(), "paru-bin");
        assert!(validate_package_base("").is_err());
        assert!(validate_package_base("../paru-bin").is_err());
        assert!(validate_package_base("paru-bin?x=1").is_err());
        assert!(validate_package_base("bad name").is_err());
    }

    #[test]
    fn rejects_info_batches_that_exceed_uri_size_limit() {
        let client = AurClient::new().unwrap();
        let long_name = "a".repeat(255);
        let names = vec![long_name.as_str(); 20];
        assert!(client.info(&names).is_err());
    }

    #[test]
    fn validates_build_file_paths_without_traversal_or_query_injection() {
        assert_eq!(validate_build_file_path("PKGBUILD").unwrap(), "PKGBUILD");
        assert_eq!(validate_build_file_path(".SRCINFO").unwrap(), ".SRCINFO");
        assert_eq!(
            validate_build_file_path("files/fix.patch").unwrap(),
            "files/fix.patch"
        );
        assert!(validate_build_file_path("").is_err());
        assert!(validate_build_file_path("../PKGBUILD").is_err());
        assert!(validate_build_file_path("/PKGBUILD").is_err());
        assert!(validate_build_file_path("files//fix.patch").is_err());
        assert!(validate_build_file_path("PKGBUILD?x=1").is_err());
        assert!(validate_build_file_path("bad name").is_err());
    }

    #[test]
    fn rejects_oversized_info_batches_before_network_access() {
        let client = AurClient::new().unwrap();
        let names = vec!["demo"; MAX_INFO_PACKAGES + 1];
        assert!(client.info(&names).is_err());
    }
}
