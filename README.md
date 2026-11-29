# ArchStore

ArchStore is an early-stage software center for Arch Linux and Arch-based distributions. It aims to bring system packages, AUR packages, Flatpak applications, and AppImages into one clear, native desktop experience.

> **Status:** Early development. The Rust core includes read-only Arch/AUR/Flatpak discovery, AppImage file integration primitives, and local AppStream metadata indexing. A standalone Qt 6 / Kirigami shell exists; live UI search and package transactions are not implemented.

## Goals

- Search across supported software sources from one interface.
- Clearly identify each package's source and installation scope.
- Present useful application metadata, categories, and screenshots where available.
- Make install, update, and removal operations understandable before they run.
- Show actionable diagnostics while preserving the underlying package-manager output.
- Keep the interface responsive and integrate naturally with KDE Plasma.

## Planned technology

- **Frontend:** Qt 6 and KDE Kirigami / QML.
- **Core:** Rust.
- **Arch packages:** pacman / libalpm semantics.
- **AUR:** AUR RPC for discovery, with builds performed as an unprivileged user.
- **Other sources:** Flatpak and locally installed AppImages.

The exact architecture may evolve as implementation and testing progress.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Security](docs/SECURITY.md)
- [Technical research and references](docs/RESEARCH.md)
- [Contributing](CONTRIBUTING.md)

## Safety principles

- Never perform partial system upgrades or run `pacman -Sy` as a standalone operation.
- Serialize package manager transactions and respect package database locks.
- Do not build AUR packages as root.
- Show transaction details and require explicit confirmation before system changes.
- Do not execute arbitrary commands with elevated privileges.
- Treat package metadata and AppImage metadata as descriptive information, not proof of publisher identity or safety.

## Development

- Rust core: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- Qt 6 / Kirigami app shell: see [`app/README.md`](app/README.md). It is a separate Cargo crate because building it requires Qt 6 and KDE Kirigami system libraries.
- The QML search control is currently a UI placeholder. It does not yet invoke package-source searches or install/remove software.

Contributions, design feedback, and implementation discussions are welcome; please check the issue tracker for current work.

## License

A license has not yet been selected. Until one is added to this repository, all rights remain with the respective copyright holder.
