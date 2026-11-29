//! Read-only client for the official AUR RPC v5 search endpoint.
//!
//! This module only discovers package metadata. It does not download or execute
//! PKGBUILDs. AUR build recipes are untrusted user-submitted code and must be
//! inspected before any build step.

use std::error::Error;

use reqwest::blocking::Client;
use serde::Deserialize;

use crate::{InstalledState, InstallScope, SoftwareId, SoftwareItem, SoftwareSource};

const AUR_RPC_BASE: &str = "https://aur.archlinux.org/rpc/v5/";

type AurResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// A package record returned by the AUR RPC v5 API.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct AurPackage {
    #[serde(rename = "Name")]
    pub name: String,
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
    #[serde(rename = "LastModified", default)]
    pub last_modified: Option<i64>,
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
struct AurSearchResponse {
    #[serde(rename = "type")]
    response_type: String,
    #[serde(default)]
    results: Vec<AurPackage>,
    #[serde(default)]
    error: Option<String>,
}

/// Small, timeout-bounded client for AUR search.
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
        if query.is_empty() {
            return Err("AUR search query must not be empty".into());
        }

        let mut url = reqwest::Url::parse(AUR_RPC_BASE)?;
        url.path_segments_mut()
            .map_err(|_| "AUR RPC URL cannot accept path segments")?
            .push("search")
            .push(query);
        url.query_pairs_mut().append_pair("by", "name-desc");

        let response: AurSearchResponse = self.http.get(url).send()?.error_for_status()?.json()?;
        if response.response_type != "search" {
            return Err(response
                .error
                .unwrap_or_else(|| "AUR returned an unexpected response type".to_owned())
                .into());
        }
        Ok(response.results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_aur_result_to_source_aware_catalog_item() {
        let package = AurPackage {
            name: "example-git".into(),
            version: "1.2.3.r4.gabc".into(),
            description: Some("Example package".into()),
            package_base: Some("example-git".into()),
            maintainer: None,
            votes: 4,
            popularity: 0.2,
            out_of_date: None,
            upstream_url: None,
            package_url_path: None,
            last_modified: None,
        };
        let item = package.into_software_item();
        assert_eq!(item.id.source, SoftwareSource::Aur);
        assert_eq!(item.id.native_id, "example-git");
        assert_eq!(item.version.as_deref(), Some("1.2.3.r4.gabc"));
    }

    #[test]
    fn rejects_empty_queries_before_network_access() {
        let client = AurClient::new().unwrap();
        assert!(client.search("  ").is_err());
    }
}
