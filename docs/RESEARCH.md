# Technical Research

This document records primary references that inform the proposed design. It is not a claim that all integrations have been implemented.

## Arch package management

- [pacman(8)](https://man.archlinux.org/man/pacman.8.en) — command behavior, sync operations, upgrades, and package transactions.
- [libalpm(3)](https://man.archlinux.org/man/libalpm.3.en) — the library underlying pacman.
- [alpm Rust crate documentation](https://docs.rs/alpm/latest/alpm/) — Rust binding API surface; validate maintenance status and compatibility before selecting it.
- [Arch Wiki: AUR helpers](https://wiki.archlinux.org/title/AUR_helpers) — expectations and cautions around helper behavior.
- [Arch Wiki: System maintenance](https://wiki.archlinux.org/title/System_maintenance) — maintenance practices and partial-upgrade warnings.

## AUR

- [AUR RPC interface](https://wiki.archlinux.org/title/AUR); [AUR web interface](https://aur.archlinux.org/) — package discovery and package build-file source.
- AUR packages are build recipes, not official binary repository packages. Their build scripts and sources require review.

## Flatpak

- [Flatpak documentation](https://docs.flatpak.org/en/latest/) — remotes, installations, refs, runtimes, and application permissions.
- [Flatpak command reference](https://docs.flatpak.org/en/latest/flatpak-command-reference.html) — command-line operations and machine-readable output.

## AppImage

- [AppImage documentation](https://docs.appimage.org/) — format and integration guidance.
- [AppStream metadata in AppImages](https://docs.appimage.org/packaging-guide/optional/appstream.html) — optional metadata that can improve software-center discovery.

## KDE and Qt

- [KDE Discover](https://apps.kde.org/discover/) — existing KDE software-center experience and useful UX reference.
- [Discover on Arch Linux](https://archlinux.org/packages/extra/x86_64/discover/) — package availability in Arch repositories.
- [KDE Kirigami](https://develop.kde.org/frameworks/kirigami/) — adaptive Qt/QML application framework.
- [Qt 6 documentation](https://doc.qt.io/qt-6/) — Qt application framework reference.

## Design implications

1. ArchStore should preserve native source identity and delegate package resolution to each source's supported tooling.
2. System package changes must follow pacman's coherent upgrade model and locking rules.
3. AUR build scripts are executable code and must be treated as untrusted.
4. Flatpak permissions and installation scope are important user-facing information.
5. AppStream metadata improves discovery but does not authenticate an AppImage publisher.
6. Discover is a useful design reference, but ArchStore should not assume PackageKit is the authority for Arch system transactions.

## Revalidation

Before implementing an adapter, verify the current upstream API, supported output formats, compatibility, and licensing. Record any deviations from these references in the relevant design document.
