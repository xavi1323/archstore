//! Local AppImage discovery and explicit user-level desktop integration.
//!
//! Discovery inspects only the ELF header and AppImage signature. It never
//! executes, mounts, or extracts an AppImage. Launch, registration, and removal
//! are separate explicit operations; callers must obtain user confirmation
//! before launching or deleting an application.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

const HEADER_BYTES: usize = 11;
const MAX_SCAN_DEPTH: usize = 4;
const MAX_DISCOVERED_FILES: usize = 10_000;

/// AppImage format identified from the signature at byte offset 8.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppImageFormat {
    Type1,
    Type2,
}

/// A locally discovered AppImage file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppImageRecord {
    /// Canonical path to the local file.
    pub path: PathBuf,
    pub format: AppImageFormat,
    pub size_bytes: u64,
    pub executable: bool,
    /// Display name derived from the filename, not trusted embedded metadata.
    pub name: String,
}

/// Scan configured directories without executing or mounting candidate files.
///
/// Traversal is bounded to four directory levels and 10,000 regular files.
/// Symlinks are not followed. AppImage's format does not require a filename
/// extension; identification is based on its ELF and AppImage magic bytes.
pub fn discover(directories: &[PathBuf]) -> io::Result<Vec<AppImageRecord>> {
    let mut records = Vec::new();
    let mut visited = HashSet::new();
    let mut inspected_files = 0usize;

    for directory in directories {
        scan_directory(
            directory,
            0,
            &mut visited,
            &mut inspected_files,
            &mut records,
        )?;
    }

    records.sort_by_key(|record| record.name.to_lowercase());
    records.dedup_by(|left, right| left.path == right.path);
    Ok(records)
}

fn scan_directory(
    directory: &Path,
    depth: usize,
    visited: &mut HashSet<PathBuf>,
    inspected_files: &mut usize,
    records: &mut Vec<AppImageRecord>,
) -> io::Result<()> {
    if depth > MAX_SCAN_DEPTH {
        return Ok(());
    }

    let canonical = fs::canonicalize(directory)?;
    if !visited.insert(canonical.clone()) {
        return Ok(());
    }

    for entry in fs::read_dir(&canonical)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let path = entry.path();

        if file_type.is_dir() {
            scan_directory(&path, depth + 1, visited, inspected_files, records)?;
        } else if file_type.is_file() {
            *inspected_files += 1;
            if *inspected_files > MAX_DISCOVERED_FILES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "AppImage scan exceeded the 10,000-file limit",
                ));
            }

            if let Some(record) = inspect_file(&path)? {
                records.push(record);
            }
        }
    }

    Ok(())
}

/// Inspect one path using only filesystem metadata and the first 11 bytes.
pub fn inspect_file(path: &Path) -> io::Result<Option<AppImageRecord>> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() < HEADER_BYTES as u64 {
        return Ok(None);
    }

    let mut header = [0u8; HEADER_BYTES];
    File::open(path)?.read_exact(&mut header)?;

    if &header[..4] != b"\x7fELF" {
        return Ok(None);
    }

    let format = match &header[8..11] {
        b"AI\x01" => AppImageFormat::Type1,
        b"AI\x02" => AppImageFormat::Type2,
        _ => return Ok(None),
    };

    let path = fs::canonicalize(path)?;
    let name = display_name(&path);
    let executable = metadata.permissions().mode() & 0o111 != 0;

    Ok(Some(AppImageRecord {
        path,
        format,
        size_bytes: metadata.len(),
        executable,
        name,
    }))
}

/// Launch an AppImage directly, without a shell or elevated privileges.
///
/// The caller must obtain explicit user confirmation before calling this:
/// launching executes the AppImage runtime and its bundled application code.
pub fn launch(record: &AppImageRecord, arguments: &[String]) -> io::Result<Child> {
    let current = inspect_file(&record.path)?.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "path is not a recognized AppImage",
        )
    })?;

    if current.path != record.path || !current.executable {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "AppImage path changed or file is not executable",
        ));
    }

    Command::new(&current.path).args(arguments).spawn()
}

/// Create a reversible, user-level desktop launcher for an AppImage.
///
/// This writes only under the supplied XDG data directory. It does not move
/// the AppImage or modify system-wide desktop files. The caller should ask
/// before registering the application.
pub fn register(record: &AppImageRecord, data_home: &Path) -> io::Result<PathBuf> {
    let current = inspect_file(&record.path)?.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "path is not a recognized AppImage",
        )
    })?;

    if !current.executable {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "AppImage must be executable before desktop registration",
        ));
    }

    let path_text = current.path.to_str().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "AppImage path is not valid UTF-8 for desktop integration",
        )
    })?;
    if path_text.chars().any(char::is_control) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "AppImage path contains control characters",
        ));
    }

    let applications = data_home.join("applications");
    fs::create_dir_all(&applications)?;

    let file_name = format!(
        "archstore-appimage-{:016x}.desktop",
        stable_hash(path_text.as_bytes())
    );
    let desktop_path = applications.join(file_name);
    let contents = desktop_entry(&current, path_text);

    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&desktop_path)
    {
        Ok(mut file) => {
            if let Err(error) = file
                .write_all(contents.as_bytes())
                .and_then(|()| file.sync_all())
            {
                let _ = fs::remove_file(&desktop_path);
                return Err(error);
            }
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            let existing = fs::read_to_string(&desktop_path)?;
            if existing != contents {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "desktop entry path is already occupied by different content",
                ));
            }
        }
        Err(error) => return Err(error),
    }

    Ok(desktop_path)
}

/// Remove only ArchStore's generated desktop entry for this AppImage.
///
/// The AppImage binary itself is left untouched.
pub fn unregister(record: &AppImageRecord, data_home: &Path) -> io::Result<()> {
    let path_text = record.path.to_str().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "AppImage path is not valid UTF-8",
        )
    })?;
    let file_name = format!(
        "archstore-appimage-{:016x}.desktop",
        stable_hash(path_text.as_bytes())
    );
    let desktop_path = data_home.join("applications").join(file_name);
    let contents = fs::read_to_string(&desktop_path)?;
    let marker = format!(
        "X-ArchStore-AppImage-Path-HEX={}\n",
        hex_encode(path_text.as_bytes())
    );

    if !contents.lines().any(|line| line == marker.trim_end()) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "desktop entry is not an ArchStore entry for this AppImage",
        ));
    }

    fs::remove_file(desktop_path)
}

/// Delete a recognized AppImage file. The caller must obtain explicit
/// confirmation first. Any registered launcher should be unregistered first.
pub fn remove_file(path: &Path) -> io::Result<()> {
    if inspect_file(path)?.is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "refusing to delete a file that is not a recognized AppImage",
        ));
    }
    fs::remove_file(path)
}

fn display_name(path: &Path) -> String {
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("AppImage");
    let name = file_name.strip_suffix(".AppImage").unwrap_or(file_name);
    let name = name.strip_suffix(".appimage").unwrap_or(name);
    let cleaned = name
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect::<String>()
        .trim()
        .to_owned();
    if cleaned.is_empty() {
        "AppImage".to_owned()
    } else {
        cleaned
    }
}

fn desktop_entry(record: &AppImageRecord, path_text: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nTerminal=false\nCategories=Utility;\nX-ArchStore-AppImage-Path-HEX={}\n",
        escape_desktop_value(&record.name),
        escape_exec_argument(path_text),
        hex_encode(path_text.as_bytes())
    )
}

fn escape_desktop_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn escape_exec_argument(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        match character {
            '\\' => escaped.push_str(r"\\\\"),
            '"' => escaped.push_str(r#"\\\""#),
            '`' => escaped.push_str(r"\\`"),
            '$' => escaped.push_str(r"\\$"),
            '%' => escaped.push_str("%%"),
            other => escaped.push(other),
        }
    }
    format!("\"{escaped}\"")
}
fn stable_hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 0x0f) as usize] as char);
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "archstore-appimage-{label}-{}-{}",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write_appimage(path: &Path, format: AppImageFormat, executable: bool) {
        let mut header = [0u8; HEADER_BYTES];
        header[..4].copy_from_slice(b"\x7fELF");
        header[8..11].copy_from_slice(match format {
            AppImageFormat::Type1 => b"AI\x01",
            AppImageFormat::Type2 => b"AI\x02",
        });
        fs::write(path, header).unwrap();
        let mut permissions = fs::metadata(path).unwrap().permissions();
        permissions.set_mode(if executable { 0o755 } else { 0o644 });
        fs::set_permissions(path, permissions).unwrap();
    }

    #[test]
    fn identifies_type1_and_type2_without_executing() {
        let directory = temp_dir("formats");
        let type1 = directory.join("Legacy.AppImage");
        let type2 = directory.join("Modern");
        write_appimage(&type1, AppImageFormat::Type1, true);
        write_appimage(&type2, AppImageFormat::Type2, true);

        assert_eq!(
            inspect_file(&type1).unwrap().unwrap().format,
            AppImageFormat::Type1
        );
        assert_eq!(
            inspect_file(&type2).unwrap().unwrap().format,
            AppImageFormat::Type2
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn ignores_non_appimages_and_non_executable_files_are_reported() {
        let directory = temp_dir("invalid");
        let invalid = directory.join("not-an-appimage");
        fs::write(&invalid, b"plain text that is not an ELF file").unwrap();
        let non_executable = directory.join("no-permission.AppImage");
        write_appimage(&non_executable, AppImageFormat::Type2, false);

        assert!(inspect_file(&invalid).unwrap().is_none());
        assert!(!inspect_file(&non_executable).unwrap().unwrap().executable);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn discovers_nested_files_without_following_symlinks() {
        let directory = temp_dir("discovery");
        let nested = directory.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let app = nested.join("Editor.AppImage");
        write_appimage(&app, AppImageFormat::Type2, true);

        let found = discover(std::slice::from_ref(&directory)).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Editor");

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn registers_and_unregisters_only_archstore_desktop_entries() {
        let directory = temp_dir("registration");
        let apps = directory.join("Applications");
        fs::create_dir_all(&apps).unwrap();
        let app = directory.join("A $Editor.AppImage");
        write_appimage(&app, AppImageFormat::Type2, true);
        let record = inspect_file(&app).unwrap().unwrap();

        let desktop = register(&record, &apps).unwrap();
        let contents = fs::read_to_string(&desktop).unwrap();
        assert!(contents.contains("Name=A $Editor"));
        assert!(contents.contains("Exec=\""));
        assert!(contents.contains("X-ArchStore-AppImage-Path-HEX="));
        unregister(&record, &apps).unwrap();
        assert!(!desktop.exists());
        assert!(record.path.exists());

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn refuses_to_remove_non_appimage_files() {
        let directory = temp_dir("remove");
        let file = directory.join("important.txt");
        fs::write(&file, "keep").unwrap();

        assert_eq!(
            remove_file(&file).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert!(file.exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn percent_and_exec_metacharacters_are_escaped() {
        let escaped = escape_exec_argument(r#"/tmp/A $B%20`"\\tail.AppImage"#);
        assert!(escaped.starts_with('"') && escaped.ends_with('"'));
        assert!(escaped.contains(r"\\$"));
        assert!(escaped.contains("%%"));
        assert!(escaped.contains(r"\\`"));
        assert!(escaped.contains(r#"\\\""#));
        assert!(escaped.contains(r"\\\\"));
    }
}
 => escaped.push_str(r"\\$"),
            '%' => escaped.push_str("%%"),
            other => escaped.push(other),
        }
    }
    format!("\"{escaped}\"")
}

fn stable_hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 0x0f) as usize] as char);
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "archstore-appimage-{label}-{}-{}",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn write_appimage(path: &Path, format: AppImageFormat, executable: bool) {
        let mut header = [0u8; HEADER_BYTES];
        header[..4].copy_from_slice(b"\x7fELF");
        header[8..11].copy_from_slice(match format {
            AppImageFormat::Type1 => b"AI\x01",
            AppImageFormat::Type2 => b"AI\x02",
        });
        fs::write(path, header).unwrap();
        let mut permissions = fs::metadata(path).unwrap().permissions();
        permissions.set_mode(if executable { 0o755 } else { 0o644 });
        fs::set_permissions(path, permissions).unwrap();
    }

    #[test]
    fn identifies_type1_and_type2_without_executing() {
        let directory = temp_dir("formats");
        let type1 = directory.join("Legacy.AppImage");
        let type2 = directory.join("Modern");
        write_appimage(&type1, AppImageFormat::Type1, true);
        write_appimage(&type2, AppImageFormat::Type2, true);

        assert_eq!(
            inspect_file(&type1).unwrap().unwrap().format,
            AppImageFormat::Type1
        );
        assert_eq!(
            inspect_file(&type2).unwrap().unwrap().format,
            AppImageFormat::Type2
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn ignores_non_appimages_and_non_executable_files_are_reported() {
        let directory = temp_dir("invalid");
        let invalid = directory.join("not-an-appimage");
        fs::write(&invalid, b"plain text that is not an ELF file").unwrap();
        let non_executable = directory.join("no-permission.AppImage");
        write_appimage(&non_executable, AppImageFormat::Type2, false);

        assert!(inspect_file(&invalid).unwrap().is_none());
        assert!(!inspect_file(&non_executable).unwrap().unwrap().executable);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn discovers_nested_files_without_following_symlinks() {
        let directory = temp_dir("discovery");
        let nested = directory.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let app = nested.join("Editor.AppImage");
        write_appimage(&app, AppImageFormat::Type2, true);

        let found = discover(std::slice::from_ref(&directory)).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Editor");

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn registers_and_unregisters_only_archstore_desktop_entries() {
        let directory = temp_dir("registration");
        let apps = directory.join("Applications");
        fs::create_dir_all(&apps).unwrap();
        let app = directory.join("A $Editor.AppImage");
        write_appimage(&app, AppImageFormat::Type2, true);
        let record = inspect_file(&app).unwrap().unwrap();

        let desktop = register(&record, &apps).unwrap();
        let contents = fs::read_to_string(&desktop).unwrap();
        assert!(contents.contains("Name=A $Editor"));
        assert!(contents.contains("Exec=\""));
        assert!(contents.contains("X-ArchStore-AppImage-Path-HEX="));
        unregister(&record, &apps).unwrap();
        assert!(!desktop.exists());
        assert!(record.path.exists());

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn refuses_to_remove_non_appimage_files() {
        let directory = temp_dir("remove");
        let file = directory.join("important.txt");
        fs::write(&file, "keep").unwrap();

        assert_eq!(
            remove_file(&file).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert!(file.exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn percent_and_exec_metacharacters_are_escaped() {
        let escaped = escape_exec_argument(r#"/tmp/A $B%20`".AppImage"#);
        assert!(escaped.starts_with('"') && escaped.ends_with('"'));
        assert!(escaped.contains("\\$"));
        assert!(escaped.contains("%%"));
        assert!(escaped.contains("\\`"));
        assert!(escaped.contains("\\\""));
    }
}
