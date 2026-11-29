# Roadmap

This roadmap is a proposed sequence of work. Items are not complete until implemented, tested, and documented in the repository.

## Phase 0 — Project foundation

- [ ] Choose and add a project license.
- [ ] Establish repository contribution and code-style rules.
- [ ] Decide minimum supported Arch environment and KDE/Qt versions.
- [ ] Create the Qt/Kirigami application skeleton.
- [ ] Create the Rust core crate and typed domain models.
- [ ] Add automated formatting, linting, and build checks.

## Phase 1 — Arch repository prototype

- [ ] Prototype libalpm access and document the chosen binding.
- [ ] Display installed packages and repository package metadata.
- [x] Add initial read-only repository search through the pacman CLI (uses configured repositories; direct libalpm adapter remains open).
- [ ] Build transaction previews for install, remove, and full upgrade.
- [ ] Serialize transactions and handle the package database lock.
- [ ] Add integration tests in a disposable Arch environment.

**Exit criteria:** users can inspect packages and review safe, accurate transaction plans without the application performing unsafe partial upgrades.

## Phase 2 — AUR support

- [x] Implement read-only AUR RPC v5 search.
- [x] Implement AUR package details lookup.
- [ ] Detect available AUR helpers and report missing dependencies clearly.
- [x] Add read-only AUR build-file retrieval and defensive `.SRCINFO` parsing (review UI remains).
- [ ] Design an unprivileged build workflow.
- [ ] Show build output and preserve failure diagnostics.
- [ ] Test malicious or malformed build metadata handling.

**Exit criteria:** AUR is clearly distinguished from official repositories, and builds never run as root.

## Phase 3 — Flatpak support

- [x] Add read-only enumeration of configured remotes and installed refs, separated by user/system installation.
- [x] Add read-only application/runtime search scoped to configured user or system remotes.
- [ ] Present app IDs, branches, runtimes, and installation scope in the UI.
- [x] Add read-only retrieval of installed permission metadata and remote application metadata; permission-diff UI and transaction previews remain.
- [ ] Test the adapter on real user and system Flatpak installations.

**Current status:** The Rust CLI adapter and parser tests are in place. No Flatpak mutation commands, metadata refresh, permission editing, or UI have been implemented.

## Phase 4 — AppImage support

**Current status:** Local discovery, snapshot-based file change detection, user-level desktop registration/unregistration, explicit launch, and file removal APIs are implemented. Discovery reads only the ELF/AppImage signature; it does not execute, mount, or extract the file. Embedded AppStream metadata extraction and real KDE desktop integration testing remain.

- [x] Add configurable local discovery using bounded directory traversal and AppImage format signatures.
- [ ] Parse available AppStream metadata without executing files (requires a safe non-executing image inspection path).
- [x] Add explicit, reversible user-level desktop registration and unregistration.
- [x] Add explicit launch and file-removal operations (caller confirmation required).
- [x] Track file identity across discovery snapshots and detect additions, removals, renames, and in-place changes (cross-filesystem moves appear as remove + add).
- [x] Document integrity and publisher-verification limitations.

## Phase 5 — Unified experience

- [x] Add a source-aware catalog merge that preserves same-named packages from different sources.
- [x] Add a bounded AppStream metadata model/parser for descriptions, developer, license, homepage, categories, icon references, and screenshot URLs.- [x] Parse explicit distro package-name and Flatpak-ref identities and expose exact-match metadata attachment helpers.\n- [ ] Load distro AppStream catalogs into the Arch/Flatpak adapters and add source-specific metadata fallbacks.- [ ] Add categories and useful metadata presentation in the UI.
- [ ] Add installed-library and update views.
- [ ] Handle duplicates and source conflicts transparently.
- [ ] Add accessibility, keyboard navigation, and localization.
- [ ] Profile memory use and startup responsiveness.

## Phase 6 — Release readiness

- [ ] Complete security review of privilege and build boundaries.
- [ ] Test upgrades, interrupted operations, lock contention, and recovery.
- [ ] Test on clean Arch and selected Arch-based distributions.
- [ ] Package and document installation.
- [ ] Publish known limitations and support policy.

## Scope discipline

Do not add automatic source switching, unattended privileged changes, or opaque one-click AUR execution to meet feature-count goals. Safety, clear provenance, and reliable transaction behavior take priority over breadth.
