use std::pin::Pin;

use archstore_core::{SoftwareItem, SoftwareSource, aur::AurClient, flatpak::FlatpakScope};
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, status)]
        #[qproperty(QString, results)]
        type ArchStoreBackend = super::ArchStoreBackendRust;
        #[qinvokable]
        #[cxx_name = "submitSearch"]
        fn submit_search(self: Pin<&mut Self>, query: &QString);
    }
}

#[derive(Default)]
pub struct ArchStoreBackendRust {
    status: QString,
    results: QString,
}

fn format_items(items: &[SoftwareItem]) -> String {
    items
        .iter()
        .take(80)
        .map(|item| {
            let source = item.id.source.to_string();
            let version = item.version.as_deref().unwrap_or("version unavailable");
            let summary = item\n                .summary\n                .as_deref()\n                .unwrap_or("No description available");
            format!(
                "{}  ·  {}  ·  {}\n{}\n\n",
                item.name, source, version, summary
            )
        })
        .collect::<String>()
}

impl qobject::ArchStoreBackend {
    pub fn submit_search(self: Pin<&mut Self>, query: &QString) {
        let query = query.to_string();
        let query = query.trim();
        if query.is_empty() {
            self.set_status(QString::from("Enter an application name to search."));
            self.set_results(QString::from(""));
            return;
        }
        self.set_status(QString::from("Searching read-only source adapters…"));

        let mut items = Vec::new();
        let mut errors = Vec::new();
        match archstore_core::arch::search(query) {
            Ok(found) => items.extend(found.into_iter().map(|r| r.item)),
            Err(e) => errors.push(format!("Arch: {e}")),
        }
        match AurClient::new().and_then(|client| client.search(query)) {
            Ok(found) => items.extend(found.into_iter().map(|p| p.into_software_item())),
            Err(e) => errors.push(format!("AUR: {e}")),
        }
        for scope in [FlatpakScope::User, FlatpakScope::System] {
            match archstore_core::flatpak::search(query, scope) {
                Ok(found) => items.extend(found.into_iter().map(|p| {
                    let branch = p.branch.unwrap_or_else(|| "stable".to_owned());
                    let native_id =
                        format!("app/{}/{}/{}", p.app_id, std::env::consts::ARCH, branch);
                    let name = p.name.unwrap_or_else(|| p.app_id.clone());
                    let mut item = SoftwareItem::new(
                        archstore_core::SoftwareId::new(SoftwareSource::Flatpak, native_id),
                        name,
                    );
                    item.summary = p.description;
                    item.version = p.version;
                    item.install_scope = match scope {
                        FlatpakScope::User => archstore_core::InstallScope::User,
                        FlatpakScope::System => archstore_core::InstallScope::System,
                    };
                    item
                })),
                Err(e) => errors.push(format!("Flatpak {:?}: {e}", scope)),
            }
        }
        items = archstore_core::catalog::merge_results([items]);
        let count = items.len();
        self.set_results(QString::from(if items.is_empty() {
            if errors.is_empty() {
                "No results found.".to_owned()
            } else {
                "No results available. Source errors are shown in status.".to_owned()
            }
        } else {
            format_items(&items)
        }));
        self.set_status(QString::from(if errors.is_empty() {
            format!("{count} results. Search uses cached Arch databases and configured Flatpak remotes; it does not refresh them.")
        } else {
            format!("{count} results; partial search. {}", errors.join(" | "))
        }));
    }
}
