# HANDOFF

> Living project handoff for anyone (including a future AI session) continuing ArchStore.
> **Required maintenance rule:** Every repository change must be recorded in this file. This includes creating, editing, deleting, renaming, moving, or otherwise changing files, configuration, workflows, dependencies, or project behavior. Update this handoff in the same work session as the change, and include the affected paths, what changed, and the reason. Do not claim a change is complete until it has been verified.

## Project

**ArchStore** is a native software center for Arch Linux and Arch-based distributions.

Repository: https://github.com/xavi1323/archstore  
Primary branch: `main`

The goal is one coherent application for managing:
- Official Arch repositories through pacman/libalpm
- AUR packages
- Flatpak applications
- AppImages

Proposed stack: Rust core with a Qt 6 / KDE Kirigami (QML) frontend.

## Working rules

1. **Record every change here.** Update the Change log below whenever any repository file or project state is changed. Include this handoff update itself.
2. Read the current file and blob SHA before updating an existing GitHub file. Read it back after writing to verify.
3. Make sequential writes on the same branch; do not race multiple GitHub Contents API writes.
4. Be precise about verification. A file being committed and fetched back does not mean it compiles or tests pass.
5. Do not invent APIs. Research current official documentation and crate APIs before implementation.
6. Keep the core domain model independent of individual package sources where practical.
7. Never perform partial upgrades or run standalone `pacman -Sy`. Serialize package-manager operations and respect pacman database locks.
8. Build AUR packages as an unprivileged user. Do not run AUR build scripts as root.
9. Do not add an arbitrary root-command runner. Use a narrow, auditable privilege boundary and require explicit confirmation for system-changing actions.
10. Preserve original diagnostic output for troubleshooting. Do not treat metadata presence as proof that a publisher is trustworthy.
11. Prefer read-only discovery/search before implementing privileged package transactions.

## Current repository state

The following foundation was previously committed to `main` and verified by fetching the files from GitHub:

- `README.md` — project overview, goals, planned technology, safety principles, and documentation links.
- `docs/ARCHITECTURE.md` — proposed layers, source adapters, transaction lifecycle, privilege boundary, and open design questions.
- `docs/ROADMAP.md` — phased project roadmap.
- `docs/SECURITY.md` — security principles and threat model.
- `docs/RESEARCH.md` — technical references for pacman/libalpm, AUR, Flatpak, AppImage, Qt, and Kirigami.
- `CONTRIBUTING.md` — contribution guidance.
- `.gitignore` — repository ignore rules.
- `Cargo.toml` — Rust workspace configuration; workspace member `core`, edition 2024, Rust version 1.85, unsafe code forbidden, Clippy warnings enabled.
- `core/Cargo.toml` — core crate manifest.
- `core/src/lib.rs` — shared domain types and public source adapter modules.\n- `core/src/arch.rs` — read-only official repository search via `pacman -Ss --color never`; parser tests included. This is a safe CLI bridge, not direct libalpm yet.\n- `core/src/aur.rs` — timeout-bounded AUR RPC v5 search client and normalized AUR records; no PKGBUILD download or execution.\n- `core/src/catalog.rs` — deterministic unified catalog merge with source-aware deduplication; tests preserve same-named items from different sources.\n- `core/Cargo.toml` — added `reqwest` (blocking + rustls + JSON) and `serde` dependencies.
- `.github/workflows/ci.yml` — CI configuration for formatting, Clippy, and workspace tests.

**Verification caveat:** The files above were fetched back from GitHub and their contents verified. Rust compilation, local tests, and a successful GitHub Actions run have not yet been confirmed. Do not describe the project as buildable or CI-green until those checks actually run and pass.

## MVP milestones

The working estimate is 12 major milestones. These are planning milestones, not guaranteed equal-sized tasks.

- [~] 1. Official Arch repository integration — initial read-only search works through pacman CLI; direct libalpm and installed-package metadata remain.
- [ ] 2. Unified software catalog — merge source results while preserving source-specific identity.
- [ ] 3. AUR integration — search and safely prepare unprivileged builds.
- [ ] 4. Flatpak integration — inspect remotes, search, install, update, and remove.
- [ ] 5. AppImage integration — discover, register, launch, and remove AppImages.
- [ ] 6. Metadata and screenshots — descriptions, icons, screenshots, categories, and source details.
- [ ] 7. Qt 6 / Kirigami interface — implement the native KDE application.
- [ ] 8. Installation and removal — safe previews, confirmations, and transaction execution.
- [ ] 9. Updates manager — detect and manage updates across supported sources.
- [ ] 10. Permissions and security — privilege boundaries, locks, and safe operations.
- [ ] 11. Testing and CI — compile, test, lint, and validate on Arch-based systems.
- [ ] 12. Packaging and first release — installable packages, documentation, and release artifacts.

## Immediate next task

Research the current Rust `alpm` binding and libalpm API, then implement **read-only official Arch repository search**. Verify the crate's current maintenance status and exact API before writing code. Keep this first integration narrow and testable; do not implement privileged install/remove operations as part of the initial search milestone.

Useful references already collected in `docs/RESEARCH.md` include:
- https://man.archlinux.org/man/pacman.8.en
- https://man.archlinux.org/man/libalpm.3.en
- https://docs.rs/alpm/latest/alpm/
- https://wiki.archlinux.org/title/AUR_helpers
- https://wiki.archlinux.org/title/System_maintenance
- https://docs.flatpak.org/en/latest/
- https://docs.appimage.org/
- https://develop.kde.org/frameworks/kirigami/
- https://doc.qt.io/qt-6/

## Change log

### 2026-11-29 — Create and verify project handoff
- **Changed:** Created `HANDOFF.md`, then updated its verification note after fetching it back from GitHub.
- **Details:** Recorded the project purpose, repository workflow, safety requirements, verified foundation, verification caveats, 12 MVP milestones, and immediate next task.
- **Reason:** Establish a durable continuation document and make change logging mandatory for all future repository modifications.
- **Verification:** The file was fetched after creation and after each update. The final fetch returned the expected content and current blob SHA. This verifies the GitHub file contents, not project compilation or tests.


### 2026-11-29 — Implement first source-adapter foundations
- **Changed:** Updated `core/Cargo.toml` and `core/src/lib.rs`; added `core/src/arch.rs`, `core/src/aur.rs`, and `core/src/catalog.rs`; updated `docs/ROADMAP.md` and `docs/RESEARCH.md`.
- **Details:** Added read-only official-repository search via `pacman -Ss --color never` (no sync or system changes), AUR RPC v5 search with a 15-second HTTP timeout, normalized AUR package records, and a source-aware catalog merge that only deduplicates identical source/native IDs. Added unit tests for parsing, AUR normalization, empty queries, and catalog identity behavior.
- **Research:** Used Firecrawl to inspect current `alpm` crate docs (5.0.2), upstream `alpm.rs` compatibility notes, `pacmanconf` docs, AUR RPC v5 docs, and Arch Wiki AUR/makepkg guidance.
- **Reason:** Deliver the first practical search/catalog foundations while avoiding unsafe transaction behavior and keeping AUR build scripts out of process execution.
- **Limitations:** Milestone 1 is partial: current Arch search uses the pacman CLI, not direct libalpm; installed package-state enrichment is not implemented. Milestone 2 has the merge primitive but no UI integration. Milestone 3 has search only; package-info, PKGBUILD review UI, and an unprivileged build workflow remain. No compile, test, or CI success is claimed.
- **Verification:** All eight changed files (`core/Cargo.toml`, `core/src/lib.rs`, `core/src/arch.rs`, `core/src/aur.rs`, `core/src/catalog.rs`, `docs/ROADMAP.md`, `docs/RESEARCH.md`, and `HANDOFF.md`) were fetched back from GitHub after the writes. Their non-empty contents and current blob SHAs were returned. This verifies repository persistence only; Rust formatting, compilation, unit tests, live AUR requests, and GitHub Actions have not been run or confirmed.
