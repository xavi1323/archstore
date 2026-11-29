# ArchStore

ArchStore is a planned software center for Arch Linux and Arch-based distributions. It aims to bring system packages, AUR packages, Flatpak applications, and AppImages into one clear, native desktop experience.

> **Status:** Early development / planning. Features described here are goals, not claims of implemented functionality.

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

ArchStore is currently in its planning stage. Contributions, design feedback, and implementation discussions are welcome; please check the issue tracker for current work.

## License

A license has not yet been selected. Until one is added to this repository, all rights remain with the respective copyright holder.
