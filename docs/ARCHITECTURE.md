# Architecture

This document describes the proposed architecture for ArchStore. It is a design baseline, not a claim that these components are implemented.

## Product boundaries

ArchStore should provide one interface over several independent software sources while preserving each source's rules and ownership model.

- **Arch system repositories:** pacman/libalpm owns package resolution, dependency handling, database state, and system transactions.
- **AUR:** the AUR is a build-script and package-discovery ecosystem, not a binary repository. ArchStore must make the build process and PKGBUILD review visible.
- **Flatpak:** Flatpak owns remotes, refs, runtimes, installations, and permission metadata.
- **AppImage:** AppImages are local portable application files. ArchStore may index and integrate them, but must not imply that metadata proves publisher identity.

A package from one source must never silently be substituted with a similarly named package from another source.

## Proposed layers

### 1. Presentation — Qt 6 / Kirigami / QML

Responsibilities:

- Unified search and source filters.
- Application details, screenshots, versions, licenses, and source attribution when available.
- Installed state, available updates, and installation scope.
- Transaction review and explicit confirmation.
- Progress, cancellation state where supported, and useful error explanations.

The UI should remain responsive. Long-running discovery, metadata retrieval, and transactions must not block the main event loop.

### 2. Application service — Rust

A Rust service layer should expose typed operations to the UI rather than arbitrary shell execution. It should normalize search results and installed-state information while retaining source-specific identifiers and metadata.

Suggested domain concepts:

- `SoftwareSource`: Arch, AUR, Flatpak, AppImage.
- `SoftwareItem`: display metadata plus an immutable source-specific identity.
- `InstalledState`: installed, not installed, update available, unknown.
- `InstallScope`: system, user, or source-defined scope.
- `TransactionPlan`: requested actions and the resolved changes to review.
- `TransactionResult`: exit status, structured diagnostics, and original tool output.

Do not collapse distinct package identities into a single name-only key. Use source and native identifier together.

### 3. Source adapters

Each source adapter owns discovery and source-specific operations. Adapters should return typed results and structured errors; they should not make policy decisions for other sources.

#### Arch repositories

- Use libalpm semantics for installed state, dependency resolution, and transactions.
- Respect the local package database and sync database state.
- Run full system upgrades as coherent transactions.
- Never run `pacman -Sy` by itself or encourage partial upgrades.
- Serialize operations and respect pacman's database lock.

The exact Rust binding or FFI boundary should be selected after a small prototype validates API coverage and maintenance.

#### AUR

- Use the AUR RPC interface for search and package metadata.
- Detect supported helpers such as `paru` or `yay`, but do not assume one is installed.
- Retrieve and display the PKGBUILD and related build files before building.
- Build as an unprivileged user in an isolated working directory.
- Never run makepkg or arbitrary AUR build scripts as root.
- Make dependencies, install scripts, patches, and source URLs inspectable.
- Clearly distinguish community-maintained AUR packages from official repository packages.

#### Flatpak

- Enumerate configured remotes and installed refs.
- Preserve application ID, remote, architecture, branch, installation scope, and runtime relationships.
- Show requested permissions and relevant permission changes where available.
- Do not silently change a user's remote or system/user installation scope.

#### AppImage

- Discover files from user-selected folders and configured locations.
- Treat embedded AppStream data as descriptive metadata only.
- Make desktop-entry creation, icons, and update integration explicit and reversible.
- Never execute an AppImage merely to inspect it.
- Display the local file path and available integrity information.

## Search and metadata

Search should merge results without erasing source identity. Results should indicate their source, native ID, version, architecture, license (when known), and installation scope (when relevant).

Metadata can be incomplete or stale. The UI should distinguish unavailable fields from verified facts and should not fabricate ratings, publisher verification, screenshots, or update status.

## Transaction lifecycle

1. Validate the requested item and its source identity.
2. Query current source state.
3. Resolve the operation using the source's native tooling.
4. Produce a transaction plan with additions, removals, upgrades, dependencies, and scope.
5. Present the plan and require explicit confirmation for consequential changes.
6. Execute through the source adapter with a serialized transaction lock.
7. Capture structured status and unmodified diagnostic output.
8. Refresh installed state and report the final result.

Cancellation must be represented honestly: a request to cancel does not mean the underlying package operation was safely interrupted.

## Privilege boundary

The UI and ordinary discovery work should run without elevated privileges. Privileged system operations should use a narrow, auditable mechanism with a fixed set of supported actions. Do not provide a generic “run this command as root” interface.

## Open design questions

- Whether the Rust core should run in-process or as a separate user service.
- Which libalpm binding and privilege broker provide the best maintainability.
- How to sandbox AUR build environments across supported Arch-based distributions.
- Which metadata providers are reliable, permissively licensed, and sustainable.
- How to represent source conflicts and duplicate applications without misleading users.


## Implemented metadata and UI boundaries

- `core/src/metadata.rs` parses individual AppStream components and complete catalog XML streams. It can read plain XML and gzip-compressed catalog files with per-file, combined-size, component-count, file-count, and directory-traversal limits.
- Catalog discovery checks conventional system AppStream cache directories and system/per-user Flatpak AppStream cache roots. It does not refresh metadata or contact repositories.
- Arch package enrichment requires an exact `<pkgname>` mapping and an Arch source identity. Installed Flatpak application enrichment requires an exact complete `app/ID/architecture/branch` bundle ref. Ambiguous mappings are not selected.
- The Arch search adapter preserves pacman's description and uses AppStream only as a missing-field enrichment source. The installed Flatpak item adapter preserves Flatpak descriptions and uses exact-ref AppStream enrichment as a fallback.
- The standalone `app/` crate uses CXX-Qt 0.10 to expose a Rust QObject to QML and a Kirigami Discover shell. It is intentionally outside the default Cargo workspace so core CI does not require Qt/Kirigami system packages. Its QML search action is currently a placeholder, not a package search or transaction.
