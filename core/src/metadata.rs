//! Bounded parsing and normalization of untrusted AppStream component metadata.
//!
//! This module parses XML supplied by package sources or local metadata files. It
//! does not fetch images, follow metadata URLs, or treat metadata as publisher
//! verification. Embedded AppImage metadata is not read until a safe image
//! inspection backend is available.

use quick_xml::Writer;
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Take};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;

use crate::{SoftwareItem, SoftwareSource};

const MAX_APPSTREAM_BYTES: usize = 2 * 1024 * 1024;
const MAX_TEXT_BYTES: usize = 32 * 1024;
const MAX_CATEGORIES: usize = 64;
const MAX_SCREENSHOTS: usize = 32;

/// One screenshot reference declared by AppStream metadata.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetadataScreenshot {
    pub url: String,
    pub caption: Option<String>,
    pub is_default: bool,
}

/// Normalized user-facing metadata from one AppStream component.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SoftwareMetadata {
    pub component_id: String,
    /// Exact distro package names from AppStream catalog `<pkgname>` entries.
    pub package_names: Vec<String>,
    /// Exact Flatpak refs from catalog `<bundle type="flatpak">` entries.
    pub flatpak_refs: Vec<String>,
    pub name: String,
    pub summary: Option<String>,
    pub description: Option<String>,
    pub developer: Option<String>,
    pub license: Option<String>,
    pub homepage: Option<String>,
    pub categories: Vec<String>,
    pub icon_name: Option<String>,
    pub icon_url: Option<String>,
    pub screenshots: Vec<MetadataScreenshot>,
}

impl SoftwareMetadata {
    /// Whether a catalog record explicitly names this Arch package.
    #[must_use]
    pub fn matches_arch_package(&self, package_name: &str) -> bool {
        self.package_names
            .iter()
            .any(|candidate| candidate == package_name)
    }

    /// Whether a catalog record explicitly declares this complete Flatpak ref.
    #[must_use]
    pub fn matches_flatpak_ref(&self, reference: &str) -> bool {
        self.flatpak_refs
            .iter()
            .any(|candidate| candidate == reference)
    }

    /// Attach only when the distro catalog explicitly maps this exact package name.
    pub fn attach_to_arch_package(self, item: &mut SoftwareItem, package_name: &str) -> bool {
        if item.id.source != crate::SoftwareSource::Arch
            || item.id.native_id != package_name
            || !self.matches_arch_package(package_name)
        {
            return false;
        }
        self.attach_to(item);
        true
    }

    /// Attach only when the catalog declares this exact Flatpak ref and source identity.
    pub fn attach_to_flatpak_ref(self, item: &mut SoftwareItem, reference: &str) -> bool {
        if item.id.source != crate::SoftwareSource::Flatpak
            || item.id.native_id != reference
            || !self.matches_flatpak_ref(reference)
        {
            return false;
        }
        self.attach_to(item);
        true
    }

    /// Attach metadata after the caller matches its component ID to a source item.
    /// The caller is responsible for matching the AppStream component ID to
    /// the correct package identity; names alone must not be used for matching.
    pub fn attach_to(self, item: &mut SoftwareItem) {
        if item.summary.is_none() {
            item.summary = self.summary.clone();
        }
        item.metadata = Some(self);
    }
}

const MAX_CATALOG_BYTES: usize = 32 * 1024 * 1024;
const MAX_CATALOG_FILES: usize = 256;
const MAX_CATALOG_COMPONENTS: usize = 20_000;
const MAX_CATALOG_DISCOVERY_DEPTH: usize = 5;
const MAX_CATALOG_DISCOVERY_ENTRIES: usize = 10_000;

/// Read-only index of locally cached AppStream components.
///
/// Package and Flatpak mappings are exact catalog identities. Ambiguous
/// mappings are deliberately not selected.
#[derive(Clone, Debug, Default)]
pub struct MetadataCatalog {
    components: Vec<SoftwareMetadata>,
    arch_packages: HashMap<String, Vec<usize>>,
    flatpak_refs: HashMap<String, Vec<usize>>,
}

impl MetadataCatalog {
    /// Parse a complete AppStream catalog XML document.
    pub fn from_xml(xml: &str) -> Result<Self, String> {
        if xml.len() > MAX_CATALOG_BYTES {
            return Err("AppStream catalog exceeds the 32 MiB size limit".into());
        }

        let mut reader = Reader::from_str(xml);
        let mut writer: Option<Writer<Vec<u8>>> = None;
        let mut component_depth = 0_usize;
        let mut catalog = Self::default();

        loop {
            let event = reader
                .read_event()
                .map_err(|error| format!("invalid AppStream catalog XML: {error}"))?;
            match &event {
                Event::DocType(_) | Event::PI(_) => {
                    return Err(
                        "AppStream catalog DTDs and processing instructions are rejected".into(),
                    );
                }
                Event::Start(start)
                    if writer.is_none() && start.local_name().as_ref() == b"component" =>
                {
                    writer = Some(Writer::new(Vec::new()));
                    component_depth = 1;
                    writer
                        .as_mut()
                        .expect("writer was just created")
                        .write_event(event.into_owned())
                        .map_err(|error| format!("invalid AppStream component: {error}"))?;
                }
                Event::Start(_) if writer.is_some() => {
                    component_depth += 1;
                    writer
                        .as_mut()
                        .expect("active component writer")
                        .write_event(event.into_owned())
                        .map_err(|error| format!("invalid AppStream component: {error}"))?;
                }
                Event::End(_) if writer.is_some() => {
                    writer
                        .as_mut()
                        .expect("active component writer")
                        .write_event(event.into_owned())
                        .map_err(|error| format!("invalid AppStream component: {error}"))?;
                    component_depth = component_depth.saturating_sub(1);
                    if component_depth == 0 {
                        let bytes = writer.take().expect("active component writer").into_inner();
                        let component = String::from_utf8(bytes).map_err(|error| {
                            format!("AppStream component is not UTF-8: {error}")
                        })?;
                        let metadata = parse_appstream_component(&component)?;
                        catalog.push(metadata);
                        if catalog.components.len() > MAX_CATALOG_COMPONENTS {
                            return Err(
                                "AppStream catalog exceeds the 20,000 component limit".into()
                            );
                        }
                    }
                }
                Event::Eof => break,
                _ if writer.is_some() => {
                    writer
                        .as_mut()
                        .expect("active component writer")
                        .write_event(event.into_owned())
                        .map_err(|error| format!("invalid AppStream component: {error}"))?;
                }
                _ => {}
            }
        }

        if writer.is_some() {
            return Err("AppStream catalog ended inside a component".into());
        }
        Ok(catalog)
    }

    /// Load plain XML or gzip-compressed XML catalogs from explicit paths.
    pub fn load_files(paths: &[PathBuf]) -> Result<Self, String> {
        if paths.len() > MAX_CATALOG_FILES {
            return Err("too many AppStream catalog files (maximum 256)".into());
        }
        let mut catalog = Self::default();
        let mut total_bytes = 0_usize;

        for path in paths {
            let file = fs::File::open(path).map_err(|error| {
                format!("cannot open AppStream catalog {}: {error}", path.display())
            })?;
            if file
                .metadata()
                .map_err(|error| {
                    format!(
                        "cannot inspect AppStream catalog {}: {error}",
                        path.display()
                    )
                })?
                .len()
                > MAX_CATALOG_BYTES as u64
            {
                return Err(format!(
                    "AppStream catalog {} exceeds the 32 MiB file limit",
                    path.display()
                ));
            }
            let mut bounded_file = file.take((MAX_CATALOG_BYTES + 1) as u64);
            let mut compressed = Vec::new();
            bounded_file.read_to_end(&mut compressed).map_err(|error| {
                format!("cannot read AppStream catalog {}: {error}", path.display())
            })?;
            if compressed.len() > MAX_CATALOG_BYTES {
                return Err(format!(
                    "AppStream catalog {} exceeds the 32 MiB file limit",
                    path.display()
                ));
            }
            let is_gzip = path.extension().is_some_and(|extension| extension == "gz");
            let bytes = if is_gzip {
                let decoder = GzDecoder::new(compressed.as_slice());
                let mut bounded: Take<GzDecoder<&[u8]>> =
                    decoder.take((MAX_CATALOG_BYTES + 1) as u64);
                let mut output = Vec::new();
                bounded.read_to_end(&mut output).map_err(|error| {
                    format!(
                        "cannot decompress AppStream catalog {}: {error}",
                        path.display()
                    )
                })?;
                output
            } else {
                compressed
            };
            if bytes.len() > MAX_CATALOG_BYTES
                || total_bytes.saturating_add(bytes.len()) > MAX_CATALOG_BYTES * 4
            {
                return Err(
                    "combined AppStream catalogs exceed the 128 MiB decompressed limit".into(),
                );
            }
            total_bytes += bytes.len();
            let xml = std::str::from_utf8(&bytes).map_err(|error| {
                format!("AppStream catalog {} is not UTF-8: {error}", path.display())
            })?;
            let parsed = Self::from_xml(xml)?;
            for component in parsed.components {
                catalog.push(component);
                if catalog.components.len() > MAX_CATALOG_COMPONENTS {
                    return Err(
                        "combined AppStream catalogs exceed the 20,000 component limit".into(),
                    );
                }
            }
        }
        Ok(catalog)
    }

    /// Discover conventional system and per-user cached AppStream catalog roots.
    /// Traversal is bounded and never follows symlinks.
    pub fn discover_system_files() -> Vec<PathBuf> {
        let mut roots = vec![
            PathBuf::from("/var/cache/swcatalog/xml"),
            PathBuf::from("/usr/share/swcatalog/xml"),
            PathBuf::from("/var/lib/flatpak/appstream"),
        ];
        if let Some(data_home) = std::env::var_os("XDG_DATA_HOME") {
            roots.push(PathBuf::from(data_home).join("flatpak/appstream"));
        } else if let Some(home) = std::env::var_os("HOME") {
            roots.push(PathBuf::from(home).join(".local/share/flatpak/appstream"));
        }

        let mut files = Vec::new();
        let mut visited = 0_usize;
        for root in roots {
            collect_catalog_files(&root, 0, &mut files, &mut visited);
            if files.len() >= MAX_CATALOG_FILES {
                break;
            }
        }
        files.sort();
        files.dedup();
        files.truncate(MAX_CATALOG_FILES);
        files
    }

    /// Load catalogs from conventional Arch/AppStream and Flatpak cache locations.
    pub fn load_system() -> Result<Self, String> {
        Self::load_files(&Self::discover_system_files())
    }

    /// Return metadata only when exactly one catalog component maps this package.
    #[must_use]
    pub fn arch_package(&self, package_name: &str) -> Option<&SoftwareMetadata> {
        let indices = self.arch_packages.get(package_name)?;
        (indices.len() == 1).then(|| &self.components[indices[0]])
    }

    /// Return metadata only when exactly one component declares this full Flatpak ref.
    #[must_use]
    pub fn flatpak_ref(&self, reference: &str) -> Option<&SoftwareMetadata> {
        let indices = self.flatpak_refs.get(reference)?;
        (indices.len() == 1).then(|| &self.components[indices[0]])
    }

    /// Enrich an Arch repository item using its exact native package name.
    pub fn enrich_arch_item(&self, item: &mut SoftwareItem) -> bool {
        if item.id.source != SoftwareSource::Arch {
            return false;
        }
        let Some(metadata) = self.arch_package(&item.id.native_id) else {
            return false;
        };
        metadata.clone().attach_to(item);
        true
    }

    /// Enrich an installed Flatpak item using its complete native ref.
    pub fn enrich_flatpak_item(&self, item: &mut SoftwareItem) -> bool {
        if item.id.source != SoftwareSource::Flatpak {
            return false;
        }
        let Some(metadata) = self.flatpak_ref(&item.id.native_id) else {
            return false;
        };
        metadata.clone().attach_to(item);
        true
    }

    fn push(&mut self, metadata: SoftwareMetadata) {
        let index = self.components.len();
        for package in &metadata.package_names {
            self.arch_packages
                .entry(package.clone())
                .or_default()
                .push(index);
        }
        for reference in &metadata.flatpak_refs {
            self.flatpak_refs
                .entry(reference.clone())
                .or_default()
                .push(index);
        }
        self.components.push(metadata);
    }

    /// Number of parsed components, including components without source mappings.
    #[must_use]
    pub fn component_count(&self) -> usize {
        self.components.len()
    }
}

fn collect_catalog_files(
    directory: &Path,
    depth: usize,
    files: &mut Vec<PathBuf>,
    visited: &mut usize,
) {
    if depth > MAX_CATALOG_DISCOVERY_DEPTH
        || files.len() >= MAX_CATALOG_FILES
        || *visited >= MAX_CATALOG_DISCOVERY_ENTRIES
    {
        return;
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        *visited += 1;
        if files.len() >= MAX_CATALOG_FILES || *visited >= MAX_CATALOG_DISCOVERY_ENTRIES {
            break;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect_catalog_files(&entry.path(), depth + 1, files, visited);
        } else if file_type.is_file() {
            let path = entry.path();
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            if name.ends_with(".xml") || name.ends_with(".xml.gz") {
                files.push(path);
            }
        }
    }
}

/// Parse one AppStream component from untrusted XML.
///
/// Input size, field lengths, category count, and screenshot count are bounded.
/// Only HTTPS homepage, remote-icon, and screenshot URLs are retained. DTDs,
/// processing instructions, and entity declarations are not interpreted.
pub fn parse_appstream_component(xml: &str) -> Result<SoftwareMetadata, String> {
    if xml.len() > MAX_APPSTREAM_BYTES {
        return Err("AppStream XML exceeds the 2 MiB size limit".into());
    }

    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<String> = Vec::new();
    let mut text_buffer = String::new();
    let mut component_id = None;
    let mut package_names = Vec::new();
    let mut flatpak_refs = Vec::new();
    let mut bundle_type: Option<String> = None;
    let mut name = None;
    let mut summary = None;
    let mut description = String::new();
    let mut developer = None;
    let mut license = None;
    let mut homepage = None;
    let mut categories = Vec::new();
    let mut icon_name = None;
    let mut icon_url = None;
    let mut screenshots: Vec<MetadataScreenshot> = Vec::new();
    let mut active_screenshot: Option<usize> = None;
    let mut icon_type: Option<String> = None;
    let mut url_type: Option<String> = None;
    let mut image_type: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let tag = String::from_utf8_lossy(event.local_name().as_ref()).into_owned();
                let parent = stack.last().map(String::as_str).unwrap_or("");
                if tag == "screenshot" && parent == "screenshots" {
                    active_screenshot = None;
                    if screenshots.len() < MAX_SCREENSHOTS {
                        let is_default =
                            event.attributes().filter_map(Result::ok).any(|attribute| {
                                attribute.key.local_name().as_ref() == b"type"
                                    && attribute
                                        .decode_and_unescape_value(reader.decoder())
                                        .is_ok_and(|value| value.as_ref() == "default")
                            });
                        screenshots.push(MetadataScreenshot {
                            url: String::new(),
                            caption: None,
                            is_default,
                        });
                        active_screenshot = Some(screenshots.len() - 1);
                    }
                }
                if tag == "icon" && parent == "icons" {
                    icon_type = event
                        .attributes()
                        .filter_map(Result::ok)
                        .find_map(|attribute| {
                            (attribute.key.local_name().as_ref() == b"type")
                                .then(|| attribute.decode_and_unescape_value(reader.decoder()).ok())
                                .flatten()
                                .map(|value| value.into_owned())
                        });
                }
                if tag == "image" && parent == "screenshot" {
                    image_type = event
                        .attributes()
                        .filter_map(Result::ok)
                        .find_map(|attribute| {
                            (attribute.key.local_name().as_ref() == b"type")
                                .then(|| attribute.decode_and_unescape_value(reader.decoder()).ok())
                                .flatten()
                                .map(|value| value.into_owned())
                        });
                }
                if tag == "bundle" && parent == "bundles" {
                    bundle_type = event
                        .attributes()
                        .filter_map(Result::ok)
                        .find_map(|attribute| {
                            (attribute.key.local_name().as_ref() == b"type")
                                .then(|| attribute.decode_and_unescape_value(reader.decoder()).ok())
                                .flatten()
                                .map(|value| value.into_owned())
                        });
                }
                if tag == "url" && parent == "component" {
                    url_type = event
                        .attributes()
                        .filter_map(Result::ok)
                        .find_map(|attribute| {
                            (attribute.key.local_name().as_ref() == b"type")
                                .then(|| attribute.decode_and_unescape_value(reader.decoder()).ok())
                                .flatten()
                                .map(|value| value.into_owned())
                        });
                }
                stack.push(tag);
            }
            Ok(Event::Empty(_)) => {}
            Ok(Event::Text(event)) => {
                let decoded = event
                    .decode()
                    .map_err(|error| format!("invalid AppStream text: {error}"))?;
                let value = quick_xml::escape::unescape(decoded.as_ref())
                    .map_err(|error| format!("invalid AppStream entity: {error}"))?;
                let path = stack.join("/");
                if is_text_path(&path) {
                    append_text_fragment(&mut text_buffer, value.as_ref());
                }
            }
            Ok(Event::CData(event)) => {
                let value = event
                    .decode()
                    .map_err(|error| format!("invalid AppStream CDATA: {error}"))?;
                append_text_fragment(&mut text_buffer, value.as_ref());
            }
            Ok(Event::GeneralRef(event)) => {
                let value = if let Some(character) = event
                    .resolve_char_ref()
                    .map_err(|error| format!("invalid AppStream character reference: {error}"))?
                {
                    character.to_string()
                } else {
                    match event.as_ref() {
                        b"amp" => "&".to_owned(),
                        b"lt" => "<".to_owned(),
                        b"gt" => ">".to_owned(),
                        b"apos" => "'".to_owned(),
                        b"quot" => "\"".to_owned(),
                        _ => return Err("unknown AppStream XML entity reference".into()),
                    }
                };
                let path = stack.join("/");
                if is_text_path(&path) {
                    append_text_fragment(&mut text_buffer, &value);
                }
            }
            Ok(Event::End(event)) => {
                let value = std::mem::take(&mut text_buffer);
                apply_text_value(
                    &stack.join("/"),
                    value.trim(),
                    icon_type.as_deref(),
                    url_type.as_deref(),
                    image_type.as_deref(),
                    active_screenshot,
                    &mut component_id,
                    &mut package_names,
                    &mut flatpak_refs,
                    bundle_type.as_deref(),
                    &mut name,
                    &mut summary,
                    &mut description,
                    &mut developer,
                    &mut license,
                    &mut homepage,
                    &mut categories,
                    &mut icon_name,
                    &mut icon_url,
                    &mut screenshots,
                );
                let tag = String::from_utf8_lossy(event.local_name().as_ref()).into_owned();
                if tag == "screenshot" {
                    active_screenshot = None;
                }
                if tag == "icon" {
                    icon_type = None;
                }
                if tag == "url" {
                    url_type = None;
                }
                if tag == "bundle" {
                    bundle_type = None;
                }
                if tag == "image" {
                    image_type = None;
                }
                stack.pop();
            }
            Ok(Event::DocType(_)) | Ok(Event::PI(_)) => {
                return Err("AppStream DTDs and processing instructions are not accepted".into());
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(format!("invalid AppStream XML: {error}")),
        }
    }

    let component_id =
        component_id.ok_or_else(|| "AppStream component is missing its ID".to_owned())?;
    let name = name.ok_or_else(|| "AppStream component is missing its name".to_owned())?;
    screenshots.retain(|screenshot| !screenshot.url.is_empty());
    Ok(SoftwareMetadata {
        component_id,
        package_names,
        flatpak_refs,
        name,
        summary,
        description: (!description.trim().is_empty()).then(|| description.trim().to_owned()),
        developer,
        license,
        homepage,
        categories,
        icon_name,
        icon_url,
        screenshots,
    })
}

fn is_text_path(path: &str) -> bool {
    matches!(
        path,
        "component/id"
            | "component/pkgname"
            | "component/bundles/bundle"
            | "component/name"
            | "component/summary"
            | "component/developer_name"
            | "component/developer/name"
            | "component/project_license"
            | "component/url"
            | "component/categories/category"
            | "component/icons/icon"
            | "component/screenshots/screenshot/image"
            | "component/screenshots/screenshot/caption"
    ) || path.starts_with("component/description/")
}

fn append_text_fragment(buffer: &mut String, fragment: &str) {
    let remaining = MAX_TEXT_BYTES.saturating_sub(buffer.len());
    if remaining == 0 {
        return;
    }
    let mut end = 0;
    for (index, character) in fragment.char_indices() {
        let next = index + character.len_utf8();
        if next > remaining {
            break;
        }
        end = next;
    }
    buffer.push_str(&fragment[..end]);
}

// Keep the parser's destination fields explicit at this boundary; they are all
// mutable accumulators owned by one bounded parse operation.
#[allow(clippy::too_many_arguments)]
fn apply_text_value(
    path: &str,
    value: &str,
    icon_type: Option<&str>,
    url_type: Option<&str>,
    image_type: Option<&str>,
    active_screenshot: Option<usize>,
    component_id: &mut Option<String>,
    package_names: &mut Vec<String>,
    flatpak_refs: &mut Vec<String>,
    bundle_type: Option<&str>,
    name: &mut Option<String>,
    summary: &mut Option<String>,
    description: &mut String,
    developer: &mut Option<String>,
    license: &mut Option<String>,
    homepage: &mut Option<String>,
    categories: &mut Vec<String>,
    icon_name: &mut Option<String>,
    icon_url: &mut Option<String>,
    screenshots: &mut [MetadataScreenshot],
) {
    if value.is_empty() {
        return;
    }
    match path {
        "component/id" => set_first(component_id, value),
        "component/pkgname" => {
            if package_names.is_empty() && valid_package_name(value) {
                package_names.push(value.to_owned());
            }
        }
        "component/bundles/bundle" => {
            if bundle_type == Some("flatpak")
                && flatpak_refs.len() < 64
                && valid_flatpak_ref(value)
                && !flatpak_refs.iter().any(|item| item == value)
            {
                flatpak_refs.push(value.to_owned());
            }
        }
        "component/name" => set_first(name, value),
        "component/summary" => set_first(summary, value),
        "component/developer_name" | "component/developer/name" => set_first(developer, value),
        "component/project_license" => set_first(license, value),
        "component/url" => {
            if url_type == Some("homepage") && homepage.is_none() && is_safe_https_url(value) {
                *homepage = Some(value.to_owned());
            }
        }
        "component/categories/category" => {
            if categories.len() < MAX_CATEGORIES && !categories.iter().any(|item| item == value) {
                categories.push(value.to_owned());
            }
        }
        "component/icons/icon" => match icon_type {
            Some("remote") if is_safe_https_url(value) => *icon_url = Some(value.to_owned()),
            Some("stock") | Some("cached") => set_first(icon_name, value),
            _ => {}
        },
        "component/screenshots/screenshot/image" => {
            if image_type.is_none_or(|kind| kind == "source") {
                if let Some(index) = active_screenshot {
                    if let Some(screenshot) = screenshots.get_mut(index) {
                        if screenshot.url.is_empty() && is_safe_https_url(value) {
                            screenshot.url = value.to_owned();
                        }
                    }
                }
            }
        }
        "component/screenshots/screenshot/caption" => {
            if let Some(index) = active_screenshot {
                if let Some(screenshot) = screenshots.get_mut(index) {
                    set_first(&mut screenshot.caption, value);
                }
            }
        }
        _ if path.starts_with("component/description/") => {
            let separator = usize::from(!description.is_empty());
            let remaining = MAX_TEXT_BYTES.saturating_sub(description.len() + separator);
            if remaining > 0 {
                if separator == 1 {
                    description.push(' ');
                }
                let mut end = 0;
                for (index, character) in value.char_indices() {
                    let next = index + character.len_utf8();
                    if next > remaining {
                        break;
                    }
                    end = next;
                }
                description.push_str(&value[..end]);
            }
        }
        _ => {}
    }
}

fn valid_package_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 255
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"@._+-".contains(&byte))
}

fn valid_flatpak_ref(value: &str) -> bool {
    let parts: Vec<&str> = value.split('/').collect();
    parts.len() == 4
        && parts[0] == "app"
        && parts[1].contains('.')
        && parts[1]
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
        && valid_ref_segment(parts[2])
        && valid_ref_segment(parts[3])
        && value.len() <= 512
        && !value.chars().any(char::is_whitespace)
}

fn valid_ref_segment(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte))
}

fn set_first(target: &mut Option<String>, value: &str) {
    if target.is_none() && value.len() <= MAX_TEXT_BYTES {
        *target = Some(value.to_owned());
    }
}

fn is_safe_https_url(value: &str) -> bool {
    value.starts_with("https://")
        && value.len() <= 4096
        && !value
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_component_metadata_categories_and_screenshots() {
        let xml = r#"<component type="desktop-application">
          <id>org.example.Editor</id><name>Editor</name><summary>A useful &amp; capable editor</summary>
          <description><p>First paragraph.</p><p>Second paragraph.</p></description>
          <developer_name>Example Team</developer_name><project_license>MIT</project_license>
          <url type="homepage">https://example.org</url>
          <categories><category>Utility</category><category>TextEditor</category></categories>
          <icons><icon type="stock">org.example.Editor</icon></icons>
          <screenshots><screenshot type="default"><image type="source">https://example.org/screen.png</image><caption>Main view</caption></screenshot></screenshots>
        </component>"#;
        let parsed = parse_appstream_component(xml).unwrap();
        assert_eq!(parsed.component_id, "org.example.Editor");
        assert_eq!(parsed.name, "Editor");
        assert_eq!(parsed.summary.as_deref(), Some("A useful & capable editor"));
        assert_eq!(parsed.categories, ["Utility", "TextEditor"]);
        assert_eq!(parsed.homepage.as_deref(), Some("https://example.org"));
        assert_eq!(parsed.icon_name.as_deref(), Some("org.example.Editor"));
        assert_eq!(parsed.screenshots.len(), 1);
        assert!(parsed.screenshots[0].is_default);
        assert_eq!(parsed.screenshots[0].caption.as_deref(), Some("Main view"));
    }

    #[test]
    fn loads_multiple_components_and_builds_exact_source_indexes() {
        let xml = r#"<components>
          <component type="desktop-application"><id>org.example.Editor</id><name>Editor</name><pkgname>editor</pkgname></component>
          <component type="desktop-application"><id>org.example.Paint</id><name>Paint</name><pkgname>paint</pkgname><bundles><bundle type="flatpak">app/org.example.Paint/x86_64/stable</bundle></bundles></component>
        </components>"#;
        let catalog = MetadataCatalog::from_xml(xml).unwrap();
        assert_eq!(catalog.component_count(), 2);
        assert_eq!(
            catalog.arch_package("editor").unwrap().component_id,
            "org.example.Editor"
        );
        assert_eq!(
            catalog
                .flatpak_ref("app/org.example.Paint/x86_64/stable")
                .unwrap()
                .component_id,
            "org.example.Paint"
        );
        assert!(catalog.arch_package("Editor").is_none());
    }

    #[test]
    fn catalog_enrichment_requires_the_correct_source_and_exact_identity() {
        let catalog = MetadataCatalog::from_xml(
            r#"<components><component><id>org.example.Editor</id><name>Editor</name><pkgname>editor</pkgname></component></components>"#,
        ).unwrap();
        let mut arch = SoftwareItem::new(
            crate::SoftwareId::new(crate::SoftwareSource::Arch, "editor"),
            "editor",
        );
        assert!(catalog.enrich_arch_item(&mut arch));
        assert_eq!(
            arch.metadata.as_ref().unwrap().component_id,
            "org.example.Editor"
        );

        let mut aur = SoftwareItem::new(
            crate::SoftwareId::new(crate::SoftwareSource::Aur, "editor"),
            "editor",
        );
        assert!(!catalog.enrich_arch_item(&mut aur));
        assert!(aur.metadata.is_none());
    }

    #[test]
    fn refuses_ambiguous_source_identity_mappings() {
        let xml = r#"<components>
          <component><id>org.example.One</id><name>One</name><pkgname>shared</pkgname></component>
          <component><id>org.example.Two</id><name>Two</name><pkgname>shared</pkgname></component>
        </components>"#;
        let catalog = MetadataCatalog::from_xml(xml).unwrap();
        assert!(catalog.arch_package("shared").is_none());
    }

    #[test]
    fn catalog_rejects_dtds_and_oversized_input() {
        assert!(MetadataCatalog::from_xml("<!DOCTYPE components><components/>").is_err());
        let oversized = " ".repeat(MAX_CATALOG_BYTES + 1);
        assert!(MetadataCatalog::from_xml(&oversized).is_err());
    }

    #[test]
    fn matches_arch_and_flatpak_only_by_explicit_catalog_identity() {
        let xml = r#"<component><id>org.example.Editor</id><name>Editor</name>
          <pkgname>editor</pkgname><pkgname>editor-extra</pkgname>
          <bundles><bundle type="flatpak">app/org.example.Editor/x86_64/stable</bundle></bundles>
        </component>"#;
        let metadata = parse_appstream_component(xml).unwrap();
        assert_eq!(metadata.package_names, ["editor"]);
        assert!(metadata.matches_arch_package("editor"));
        assert!(!metadata.matches_arch_package("editor-extra"));
        assert!(!metadata.matches_arch_package("Editor"));
        assert!(metadata.matches_flatpak_ref("app/org.example.Editor/x86_64/stable"));
        assert!(!metadata.matches_flatpak_ref("app/org.example.Editor/aarch64/stable"));

        let mut arch = SoftwareItem::new(
            crate::SoftwareId::new(crate::SoftwareSource::Arch, "editor"),
            "editor",
        );
        assert!(metadata.clone().attach_to_arch_package(&mut arch, "editor"));
        let mut aur = SoftwareItem::new(
            crate::SoftwareId::new(crate::SoftwareSource::Aur, "editor"),
            "editor",
        );
        assert!(!metadata.clone().attach_to_arch_package(&mut aur, "editor"));
        let mut flatpak = SoftwareItem::new(
            crate::SoftwareId::new(
                crate::SoftwareSource::Flatpak,
                "app/org.example.Editor/x86_64/stable",
            ),
            "Editor",
        );
        assert!(
            metadata.attach_to_flatpak_ref(&mut flatpak, "app/org.example.Editor/x86_64/stable")
        );
    }

    #[test]
    fn ignores_invalid_catalog_package_and_bundle_identifiers() {
        let xml = r#"<component><id>x</id><name>X</name>
          <pkgname>../editor</pkgname><pkgname>valid-name</pkgname>
          <bundles><bundle type="flatpak">app/../bad/x86_64/stable</bundle>
          <bundle type="snap">app/org.example.Editor/x86_64/stable</bundle></bundles>
        </component>"#;
        let parsed = parse_appstream_component(xml).unwrap();
        assert_eq!(parsed.package_names, ["valid-name"]);
        assert!(parsed.flatpak_refs.is_empty());
    }

    #[test]
    fn metadata_attaches_without_overwriting_existing_summary() {
        let mut item = SoftwareItem::new(
            crate::SoftwareId::new(crate::SoftwareSource::Arch, "editor"),
            "Editor package",
        );
        item.summary = Some("Package summary".into());
        let metadata = parse_appstream_component(
            "<component><id>org.example.Editor</id><name>Editor</name><summary>App summary</summary></component>",
        ).unwrap();
        metadata.attach_to(&mut item);
        assert_eq!(item.summary.as_deref(), Some("Package summary"));
        assert_eq!(item.metadata.unwrap().component_id, "org.example.Editor");
    }

    #[test]
    fn rejects_missing_identity_and_dtds() {
        assert!(
            parse_appstream_component("<component><name>Only name</name></component>").is_err()
        );
        assert!(parse_appstream_component("<!DOCTYPE component [<!ENTITY x 'bad'>]><component><id>x</id><name>&x;</name></component>").is_err());
    }

    #[test]
    fn unrelated_xml_whitespace_does_not_consume_field_limit() {
        let whitespace = " ".repeat(MAX_TEXT_BYTES + 100);
        let xml = format!("<component>{whitespace}<id>x</id><name>Editor</name></component>");
        let parsed = parse_appstream_component(&xml).unwrap();
        assert_eq!(parsed.component_id, "x");
        assert_eq!(parsed.name, "Editor");
    }

    #[test]
    fn description_limit_does_not_split_utf8_characters() {
        let text = "é".repeat(20_000);
        let xml = format!(
            "<component><id>x</id><name>X</name><description><p>{text}</p></description></component>"
        );
        let parsed = parse_appstream_component(&xml).unwrap();
        assert!(parsed.description.unwrap().len() <= MAX_TEXT_BYTES);
    }

    #[test]
    fn ignores_non_https_image_urls() {
        let xml = r#"<component><id>x</id><name>X</name><screenshots><screenshot><image>http://example.org/a.png</image></screenshot></screenshots></component>"#;
        assert!(
            parse_appstream_component(xml)
                .unwrap()
                .screenshots
                .is_empty()
        );
    }
}
