//! Defensive, read-only parser for AUR `.SRCINFO` metadata.
//!
//! `.SRCINFO` is generated metadata, not a PKGBUILD interpreter. Parsing it
//! never evaluates shell code or downloads package sources.

use std::collections::BTreeMap;

const MAX_SRCINFO_BYTES: usize = 1024 * 1024;
const MULTI_VALUE_KEYS: &[&str] = &[
    "arch",
    "backup",
    "checkdepends",
    "conflicts",
    "depends",
    "groups",
    "license",
    "makedepends",
    "optdepends",
    "options",
    "provides",
    "replaces",
    "source",
    "validpgpkeys",
    "b2sums",
    "cksum",
    "md5sums",
    "sha1sums",
    "sha224sums",
    "sha256sums",
    "sha384sums",
    "sha512sums",
    "noextract",
];

/// Parsed `.SRCINFO` document with shared package-base metadata and split packages.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SrcInfo {
    pub package_base: String,
    pub base_fields: BTreeMap<String, Vec<String>>,
    pub packages: Vec<SrcInfoPackage>,
}

/// One package emitted by a `.SRCINFO` file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SrcInfoPackage {
    pub name: String,
    /// Fully merged fields after applying package-specific overrides.
    pub fields: BTreeMap<String, Vec<String>>,
}

impl SrcInfoPackage {
    /// Return the first value for a field, if present.
    #[must_use]
    pub fn value(&self, key: &str) -> Option<&str> {
        self.fields.get(key)?.first().map(String::as_str)
    }

    /// Return all values for a field, preserving source order.
    #[must_use]
    pub fn values(&self, key: &str) -> &[String] {
        self.fields.get(key).map_or(&[], Vec::as_slice)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Section {
    PackageBase,
    Package(usize),
}

/// Parse an untrusted `.SRCINFO` string without evaluating or executing it.
///
/// The parser enforces the required single `pkgbase`, one or more `pkgname`
/// sections, and the required base `pkgver`/`pkgrel` fields. Unknown fields
/// are retained so newer metadata does not silently disappear.
pub fn parse_srcinfo(input: &str) -> Result<SrcInfo, String> {
    if input.len() > MAX_SRCINFO_BYTES {
        return Err("SRCINFO exceeds the 1 MiB size limit".into());
    }

    let mut package_base: Option<String> = None;
    let mut base_fields = BTreeMap::<String, Vec<String>>::new();
    let mut package_sections = Vec::<(String, BTreeMap<String, Vec<String>>)>::new();
    let mut section: Option<Section> = None;

    for (line_index, raw_line) in input.lines().enumerate() {
        let line_number = line_index + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("line {line_number}: expected 'key = value'"))?;
        let key = key.trim();
        let value = value.trim();
        if key.is_empty()
            || !key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            return Err(format!("line {line_number}: invalid key"));
        }

        match key {
            "pkgbase" => {
                if package_base.is_some() || section.is_some() {
                    return Err(format!(
                        "line {line_number}: duplicate or misplaced pkgbase"
                    ));
                }
                validate_name(value, "pkgbase", line_number)?;
                package_base = Some(value.to_owned());
                section = Some(Section::PackageBase);
            }
            "pkgname" => {
                if package_base.is_none() {
                    return Err(format!(
                        "line {line_number}: pkgname appears before pkgbase"
                    ));
                }
                validate_name(value, "pkgname", line_number)?;
                package_sections.push((value.to_owned(), BTreeMap::new()));
                section = Some(Section::Package(package_sections.len() - 1));
            }
            _ => {
                let current = section.ok_or_else(|| {
                    format!("line {line_number}: assignment appears before pkgbase")
                })?;
                if let Section::Package(index) = current {
                    if forbidden_package_field(key) {
                        return Err(format!(
                            "line {line_number}: {key} is not valid in a pkgname section"
                        ));
                    }
                    package_sections[index]
                        .1
                        .entry(key.to_owned())
                        .or_default()
                        .push(value.to_owned());
                } else {
                    base_fields
                        .entry(key.to_owned())
                        .or_default()
                        .push(value.to_owned());
                }
            }
        }
    }

    let package_base = package_base.ok_or_else(|| "missing pkgbase section".to_owned())?;
    if package_sections.is_empty() {
        return Err("SRCINFO must contain at least one pkgname section".into());
    }
    for required in ["pkgver", "pkgrel"] {
        match base_fields.get(required).map(Vec::as_slice) {
            Some([value]) if !value.is_empty() => {}
            _ => {
                return Err(format!(
                    "pkgbase must define exactly one non-empty {required}"
                ));
            }
        }
    }

    let packages = package_sections
        .into_iter()
        .map(|(name, package_fields)| SrcInfoPackage {
            name,
            fields: merge_fields(&base_fields, &package_fields),
        })
        .collect();

    Ok(SrcInfo {
        package_base,
        base_fields,
        packages,
    })
}

fn validate_name(value: &str, field: &str, line_number: usize) -> Result<(), String> {
    let valid = !value.is_empty()
        && value.len() <= 255
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"@._+-".contains(&byte));
    if valid {
        Ok(())
    } else {
        Err(format!("line {line_number}: invalid {field} name"))
    }
}

fn forbidden_package_field(key: &str) -> bool {
    matches!(key, "epoch" | "pkgver" | "pkgrel" | "validpgpkeys")
        || [
            "checkdepends",
            "makedepends",
            "source",
            "noextract",
            "b2sums",
            "cksum",
            "md5sums",
            "sha1sums",
            "sha224sums",
            "sha256sums",
            "sha384sums",
            "sha512sums",
        ]
        .iter()
        .any(|prefix| key == *prefix || key.starts_with(&format!("{prefix}_")))
}

fn merge_fields(
    base: &BTreeMap<String, Vec<String>>,
    overrides: &BTreeMap<String, Vec<String>>,
) -> BTreeMap<String, Vec<String>> {
    let mut merged = base.clone();
    for (key, values) in overrides {
        if MULTI_VALUE_KEYS.contains(&key.as_str()) || is_arch_specific_multi_value(key) {
            if values.iter().any(String::is_empty) {
                merged.remove(key);
                let remaining: Vec<String> = values
                    .iter()
                    .filter(|value| !value.is_empty())
                    .cloned()
                    .collect();
                if !remaining.is_empty() {
                    merged.insert(key.clone(), remaining);
                }
            } else {
                merged
                    .entry(key.clone())
                    .or_default()
                    .extend(values.clone());
            }
        } else {
            merged.insert(key.clone(), values.clone());
        }
    }
    merged
}

fn is_arch_specific_multi_value(key: &str) -> bool {
    MULTI_VALUE_KEYS.iter().any(|base| {
        key.strip_prefix(base)
            .is_some_and(|suffix| suffix.starts_with('_') && suffix.len() > 1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPLIT_SRCINFO: &str = r#"
pkgbase = sample
    pkgver = 2.0
    pkgrel = 3
    pkgdesc = Shared description
    depends = glibc
    license = MIT
pkgname = sample
    pkgdesc = Main package
    depends = openssl
    optdepends = docs: documentation
pkgname = sample-docs
    pkgdesc = Documentation
    depends =
    license = CC-BY-4.0
"#;

    #[test]
    fn parses_and_merges_split_package_metadata() {
        let parsed = parse_srcinfo(SPLIT_SRCINFO).unwrap();
        assert_eq!(parsed.package_base, "sample");
        assert_eq!(parsed.packages.len(), 2);
        assert_eq!(parsed.packages[0].value("pkgver"), Some("2.0"));
        assert_eq!(parsed.packages[0].value("pkgdesc"), Some("Main package"));
        assert_eq!(
            parsed.packages[0]
                .values("depends")
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["glibc", "openssl"]
        );
        assert!(parsed.packages[1].values("depends").is_empty());
        assert_eq!(
            parsed.packages[1].values("license"),
            ["MIT", "CC-BY-4.0"]
        );
    }

    #[test]
    fn rejects_missing_required_sections_and_fields() {
        assert!(parse_srcinfo("").is_err());
        assert!(parse_srcinfo("pkgbase = sample\npkgname = sample").is_err());
        assert!(parse_srcinfo("pkgbase = sample\npkgver = 1\npkgname = sample").is_err());
        assert!(parse_srcinfo("pkgbase = sample\npkgver = 1\npkgrel = 1").is_err());
    }

    #[test]
    fn rejects_misordered_or_duplicate_sections() {
        assert!(parse_srcinfo("pkgname = sample").is_err());
        assert!(
            parse_srcinfo(
                "pkgbase = sample\npkgver = 1\npkgrel = 1\npkgbase = other\npkgname = sample"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_build_only_fields_in_split_package_sections() {
        let input =
            "pkgbase = sample\npkgver = 1\npkgrel = 1\npkgname = sample\nmakedepends = cmake";
        assert!(parse_srcinfo(input).is_err());
    }

    #[test]
    fn retains_unknown_and_architecture_specific_fields() {
        let input =
            "pkgbase = sample\npkgver = 1\npkgrel = 1\ndepends_x86_64 = zlib\npkgname = sample";
        let parsed = parse_srcinfo(input).unwrap();
        assert_eq!(
            parsed.packages[0]
                .values("depends_x86_64")
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["zlib"]
        );
    }

    #[test]
    fn rejects_oversized_input() {
        let input = "x".repeat(MAX_SRCINFO_BYTES + 1);
        assert!(parse_srcinfo(&input).is_err());
    }
}
