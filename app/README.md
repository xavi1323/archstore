# ArchStore Qt application

This directory contains the initial Qt 6 / KDE Kirigami interface. It is a standalone Cargo package that depends on the Rust core in `../core`.

## Arch Linux build prerequisites

Install the C++ toolchain, Rust, Qt 6, Qt Quick/QML, and Kirigami:

```sh
sudo pacman -S --needed base-devel rust cmake qt6-base qt6-declarative kirigami
```

CXX-Qt discovers Qt through `qmake`. Depending on the Qt package version, the executable may be named `qmake6` or `qmake`.

Build and launch:

```sh
QMAKE="$(command -v qmake6 || command -v qmake)" cargo run --manifest-path app/Cargo.toml
```

Run from the repository root. If Cargo cannot find `qmake`, set `QMAKE` to the full path reported by `command -v qmake6` or `command -v qmake`.

## Structure

- `Cargo.toml` — standalone CXX-Qt 0.10 package and Rust-core path dependency.
- `build.rs` — compiles the Rust QObject bridge and embeds the QML module.
- `src/main.rs` — creates the Qt GUI application and loads the embedded QML entry point.
- `src/backend.rs` — Rust QObject exposed to QML.
- `qml/Main.qml` — Kirigami application window and initial Discover page.

## Current limitations

- The search action only updates a status message. It does not yet call Arch, AUR, Flatpak, or AppImage adapters.
- Installed and Updates navigation items are placeholders.
- The app crate is intentionally outside the default root Cargo workspace so core CI does not require Qt/Kirigami libraries.
- The application has not yet been built or run on a real Arch/KDE host. The Rust core CI does not verify the Qt build or QML imports.
- No package installation, removal, privilege escalation, or metadata refresh is wired to the UI.

CXX-Qt's generated FFI is the narrow Qt interoperability boundary. Package-source logic remains in the safe Rust core crate.
