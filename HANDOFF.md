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
- `core/src/lib.rs` — shared domain types, optional normalized metadata on `SoftwareItem`, and public source adapter modules.\n- `core/src/metadata.rs` — bounded AppStream XML parser for component identity, descriptions, developer, license, HTTPS homepage/icon/screenshot references, and categories; no automatic URL fetching.
- `core/src/arch.rs` — read-only official repository search via `pacman -Ss --color never`; parser tests included. This is a safe CLI bridge, not direct libalpm yet.
- `core/src/aur.rs` — timeout-bounded AUR RPC v5 search client and normalized AUR records; no PKGBUILD download or execution.
- `core/src/catalog.rs` — deterministic unified catalog merge with source-aware deduplication; tests preserve same-named items from different sources.
- `core/src/srcinfo.rs` — defensive, read-only `.SRCINFO` parser with required-section validation, split-package metadata merging, multi-value extension/unset behavior, and unknown-key retention; no PKGBUILD execution.
- `core/src/appimage.rs` — bounded signature-based local discovery, device/inode snapshot identity, additions/removals/rename/change reconciliation, explicit launch, reversible user-level desktop registration/unregistration, and guarded file removal; unit tests included. Embedded AppStream extraction and real KDE validation remain open.
- `core/Cargo.toml` — `reqwest` (blocking + rustls + JSON), `serde`, and `quick-xml` dependencies.
- `.github/workflows/ci.yml` — CI configuration for formatting, Clippy, and workspace tests.

**Verification caveat:** The files above were fetched back from GitHub and their contents verified. GitHub Actions run `46230306950` passed `cargo fmt --all -- --check`, Clippy with warnings denied, and `cargo test --workspace` for commit `1a8109f00797d03243e976143baa524ac8d36337`. Later PKGBUILD retrieval and documentation commits are newer and must pass their own CI run before those additions are considered validated.

## MVP milestones

The working estimate is 12 major milestones. These are planning milestones, not guaranteed equal-sized tasks.

- [~] 1. Official Arch repository integration — initial read-only search works through pacman CLI; direct libalpm and installed-package metadata remain.
- [x] 2. Unified software catalog — source-aware merge and deduplication primitive implemented; UI integration remains.
- [~] 3. AUR integration — read-only search and package-info lookup implemented; PKGBUILD review and unprivileged build preparation remain.
- [~] 4. Flatpak integration — read-only remotes, installed refs, and scoped search are implemented; permission review, UI, real-installation validation, and all mutation workflows remain.
- [~] 5. AppImage integration — signature-based discovery, explicit launch, reversible user-level desktop registration/unregistration, guarded file removal, and snapshot-based path reconciliation implemented; embedded AppStream extraction and real KDE integration testing remain.
- [x] 6. Metadata and screenshots — bounded AppStream component/catalog parsing, gzip cache loading, exact Arch package and full Flatpak-ref matching, source-aware enrichment helpers, and screenshot URL extraction implemented; UI presentation and consent-based image loading remain in milestone 7.
- [~] 7. Qt 6 / Kirigami interface — standalone CXX-Qt 0.10 Rust/QML app crate, Kirigami Discover shell, and initial QObject bridge are present; live adapter search and remaining views are not wired.
- [ ] 8. Installation and removal — safe previews, confirmations, and transaction execution.
- [ ] 9. Updates manager — detect and manage updates across supported sources.
- [ ] 10. Permissions and security — privilege boundaries, locks, and safe operations.
- [ ] 11. Testing and CI — compile, test, lint, and validate on Arch-based systems.
- [ ] 12. Packaging and first release — installable packages, documentation, and release artifacts.

## Immediate next task

Continue milestone 7: build and run the standalone `app/` crate on an Arch/KDE host with Qt 6 and Kirigami installed; fix any CXX-Qt/QML integration issues; then connect the Discover search UI to asynchronous Rust source adapters. Add result cards and detail views that present source provenance, installation scope, AppStream categories, licenses, icons, and screenshots with bounded, user-consented image loading. Do not wire install/remove actions until safe transaction previews and privilege boundaries are designed. Keep AppImage launch and deletion behind explicit user confirmation; do not execute AppImages for metadata extraction.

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


### 2026-11-29 — Add AUR package information lookup
- **Changed:** Extended `core/src/aur.rs` with exact-name AUR RPC v5 multiinfo lookup and typed optional package detail fields; added JSON fixture and input-validation tests. Updated `core/Cargo.toml` with `serde_json` as a dev dependency and marked AUR details lookup complete in `docs/ROADMAP.md`.
- **Details:** Added dependency, make/optional/check-dependency, conflict, provide, replace, group, license, keyword, maintainer, package-base, timestamp, and identity fields. Info requests encode repeated `arg[]` parameters and cap each batch at 200 names. Search rejects terms shorter than the AUR API's documented two-character minimum. No PKGBUILD is downloaded or executed.
- **Research:** Firecrawl retrieved the ArchWiki AUR RPC v5 specification. It documents the `info` endpoint, `multiinfo` response, optional detailed fields, two-character search minimum, 4,000 requests/day/IP rate limit, and URI-size constraints.
- **Reason:** Complete the next safe AUR discovery slice while keeping package metadata separate from any later review/build workflow.
- **Verification:** GitHub accepted the sequential file commits. Read-back verification and CI execution are pending; no compilation, formatting, unit-test, or live AUR API success is claimed.


### 2026-11-29 — Fix workspace formatting reported by CI
- **Changed:** Applied the exact rustfmt changes reported by GitHub Actions to `core/src/arch.rs`, `core/src/aur.rs`, and `core/src/lib.rs`.
- **Details:** Corrected import ordering and line wrapping in the Arch adapter, AUR adapter, and shared domain models.
- **Reason:** The previous CI run stopped at `cargo fmt --all -- --check`, so Clippy and tests were skipped. Fix the reported formatting failures before using CI to assess compilation and tests.
- **Verification:** The three sequential GitHub updates were accepted. The latest CI run after these changes is pending; no formatting, Clippy, or test pass is claimed until that run completes.


### 2026-11-29 — Add read-only AUR PKGBUILD retrieval
- **Changed:** Extended `core/src/aur.rs` with `AurClient::fetch_pkgbuild`, a plain-text retrieval method for the package base's PKGBUILD. Updated `docs/ROADMAP.md` and `docs/RESEARCH.md` to record the implementation and its research basis.
- **Details:** Uses the fixed official AUR cgit host and the documented `plain/PKGBUILD?h=...` route. Validates package-base names before constructing the request, enforces a 1 MiB response cap, and returns text without interpreting or executing it.
- **Research:** Firecrawl fetched an actual AUR cgit plain-file response for `paru-bin`, confirming that the endpoint returns PKGBUILD text. ArchWiki warns that AUR PKGBUILDs and related files are unofficial and must be inspected before building.
- **Reason:** Add the source-material retrieval foundation needed for a future explicit PKGBUILD review experience, without introducing a build or privileged execution path.
- **Verification:** The preceding commit's GitHub Actions run passed formatting, Clippy, and workspace tests. The PKGBUILD implementation and documentation commits are present; their latest CI run and final read-back verification are pending. Documentation line-break artifacts in `docs/RESEARCH.md` and `docs/ROADMAP.md` were corrected in follow-up commits.


### 2026-11-29 — Clean up research and roadmap formatting
- **Changed:** Corrected literal escaped newline sequences in `docs/RESEARCH.md` and `docs/ROADMAP.md`; added the AUR cgit plain-file reference and current adapter implementation notes to research.
- **Reason:** Make the research and roadmap readable Markdown and ensure the PKGBUILD retrieval endpoint and constraints are documented accurately.
- **Verification:** GitHub accepted the sequential documentation commits. Final read-back and the CI run for the newest commits remain pending.


### 2026-11-29 — Generalize safe AUR build-file retrieval
- **Changed:** Extended `core/src/aur.rs` with `AurClient::fetch_build_file(package_base, file_path)`; kept `fetch_pkgbuild` as a convenience wrapper. Updated `docs/RESEARCH.md` to cover retrieval of related AUR build files.
- **Details:** Supports safe relative paths such as `PKGBUILD`, `.SRCINFO`, and nested files. Rejects absolute paths, empty/dot/dot-dot segments, query injection, whitespace, and overlong paths. Keeps the fixed official cgit host and 1 MiB response cap.
- **Reason:** Allow future review UI to inspect package build metadata and companion files without cloning repositories or executing untrusted content.
- **Verification:** GitHub accepted the source and documentation commits. Formatting, Clippy, tests, and final read-back for this addition are pending CI.


### 2026-11-29 — Bound AUR RPC info request URI size
- **Changed:** Updated `core/src/aur.rs` to validate each requested package name and reject encoded AUR info request URLs over 4,000 bytes, in addition to the 200-name batch cap. Added a regression test for long package-name batches. Updated `docs/RESEARCH.md` with the URI bound.
- **Reason:** The AUR RPC documentation describes a server URI limit; a package-count cap alone cannot guarantee a batch of unusually long names stays below it.
- **Verification:** GitHub Actions run `46230589027` passed `cargo fmt --all -- --check`, Clippy with warnings denied, and `cargo test --workspace` for commit `04805f45673ab1b8e522f07911d9b0ee944be690`. The source and research files were fetched back from GitHub.


### 2026-11-29 — Verify AUR discovery and build-file adapters
- **Changed:** Updated this handoff's verification record only.
- **Verification:** GitHub Actions run `46230589027` completed successfully for the current AUR info, URI-size guard, and generic build-file retrieval implementation. Formatting, Clippy, and all workspace tests passed. The run also checked the documentation changes in that commit. This does not verify live AUR network requests or any PKGBUILD's safety.


### 2026-11-29 — Add defensive AUR SRCINFO parsing
- **Changed:** Added `core/src/srcinfo.rs`, exported it from `core/src/lib.rs`, and updated `docs/ROADMAP.md` and `docs/RESEARCH.md`.
- **Details:** Added a bounded, non-executing parser for `.SRCINFO` with one required `pkgbase`, one or more `pkgname` sections, required `pkgver`/`pkgrel`, split-package metadata merging, multi-value extension and empty-value clearing, architecture-specific key retention, and rejection of forbidden package-section build/source fields. Unknown metadata keys are retained for forward compatibility.
- **Research:** Firecrawl retrieved the current Arch `SRCINFO(5)` specification and ArchWiki guidance. The format exists specifically to expose package metadata without parsing PKGBUILD shell code.
- **Reason:** Enable meaningful AUR package review metadata without evaluating untrusted PKGBUILD files or introducing a build/privilege path.
- **Verification:** GitHub accepted the sequential source and documentation commits. Files are being fetched back for persistence verification. CI has not yet been run for this parser; do not claim compilation or tests pass.

### 2026-11-29 — Apply CI formatting feedback to SRCINFO parser
- **Changed:** Reformatted `core/src/srcinfo.rs` and made metadata test comparisons explicitly compare string slices.
- **Reason:** The first GitHub Actions run for the parser stopped at rustfmt before Clippy or tests. Apply formatting and reduce ambiguity in test types.
- **Verification:** The failing run identified formatting differences only; Clippy and tests were skipped. The formatting fixes were committed and are awaiting a fresh CI result.

### 2026-11-29 — Add AUR SRCINFO retrieval helper
- **Changed:** Added `AurClient::fetch_srcinfo` in `core/src/aur.rs` and documented it in `docs/RESEARCH.md`.
- **Details:** Provides a typed convenience entry point for retrieving the official AUR cgit `.SRCINFO` plain-text file through the existing fixed-host, path-validation, timeout, and 1 MiB response-limit implementation.
- **Reason:** Connect the AUR source adapter directly to the new inert metadata parser while keeping network retrieval and parsing separate.
- **Verification:** GitHub accepted both sequential commits. CI is running for the parser and retrieval changes; no pass is claimed yet.

### 2026-11-29 — Complete remaining SRCINFO rustfmt corrections
- **Changed:** Reformatted the multi-value key list and remaining error/test assertions in `core/src/srcinfo.rs`.
- **Reason:** A subsequent CI run showed the previous formatting pass had missed three exact rustfmt differences. The affected run stopped at formatting, so Clippy and tests did not run.
- **Verification:** The correction is committed. A new GitHub Actions run is pending; compilation and tests remain unverified.

### 2026-11-29 — Correct SRCINFO multi-value license expectation
- **Changed:** Updated the split-package parser test in `core/src/srcinfo.rs` to expect the base `license` value plus the package-specific extension.
- **Reason:** CI confirmed formatting and Clippy pass, then exposed a test expectation error: Arch's SRCINFO rules extend multi-value fields such as `license`; the parser behavior was correct.
- **Verification:** The test correction is committed. A fresh CI run is pending; no full test pass is claimed yet.


### 2026-11-29 — Add initial read-only Flatpak adapter
- **Changed:** Added `core/src/flatpak.rs`; exported it from `core/src/lib.rs`; updated `docs/ROADMAP.md` and `docs/RESEARCH.md`.
- **Details:** Added typed Flatpak scope, remote, installed-ref, and search-result models. The adapter invokes the Flatpak CLI directly (no shell) for user/system remote enumeration, installed application/runtime listing, and scoped search. It parses the selected `--columns` output conservatively, rejects unexpected row widths, rejects empty search terms, preserves app/runtime IDs and scope, and has parser/input-validation unit tests. No install, update, remove, remote mutation, or metadata-refresh command is exposed.
- **Research:** Firecrawl retrieved the official Flatpak command reference and Flatpak search documentation. The commands support scoped `remotes`, `list`, and `search` with selected columns. Search uses local AppStream data, which can be stale until Flatpak refreshes it.
- **Reason:** Start milestone 4 with safe discovery before introducing any system-changing package operations.
- **Limitations:** Permission metadata inspection and presentation are not implemented. The adapter currently expects tab-delimited output from `--columns`; official docs list the columns but do not guarantee that delimiter across every supported Flatpak version, so verify on target systems before production use. No live Flatpak command was run in this environment.
- **Verification:** GitHub accepted the sequential commits for the adapter, module export, roadmap, and research notes. The first CI run (`46231716725`) stopped at rustfmt; Clippy and tests were skipped. The exact formatting changes reported by that run have since been applied to `core/src/flatpak.rs` and `core/src/srcinfo.rs`. GitHub Actions run `46231793780` passed formatting, Clippy, and workspace tests for commit `c06339416670e3b426515def6a7dc0dce9302284`. That commit included the initial read-only discovery adapter and formatting corrections. The subsequent permission-metadata additions are newer and require their own CI run.


### 2026-11-29 — Apply Flatpak and SRCINFO CI formatting feedback
- **Changed:** Reformatted the affected sections of `core/src/flatpak.rs` and the split-package license assertion in `core/src/srcinfo.rs`.
- **Reason:** GitHub Actions run `46231716725` failed at `cargo fmt --all -- --check`. Its log identified only rustfmt differences; Clippy and tests were skipped. Apply those exact changes before judging compilation or tests.
- **Verification:** Both file updates were accepted sequentially. A new CI run is pending; no formatting, Clippy, compilation, or unit-test pass is claimed yet.


### 2026-11-29 — Add Flatpak permission metadata inspection
- **Changed:** Extended `core/src/flatpak.rs` with `installed_permissions` and `remote_metadata`; updated `docs/ROADMAP.md` and `docs/RESEARCH.md`.
- **Details:** Added read-only calls to `flatpak info --show-permissions` for installed apps and `flatpak remote-info --show-metadata` for remote refs. Both validate arguments to prevent option injection, return metadata as inert text, and enforce a 1 MiB output limit. No install, update, remove, or remote mutation operation was added.
- **Research:** Firecrawl retrieved the official Flatpak command reference confirming the `--show-permissions` and `--show-metadata` options.
- **Reason:** Provide the source data needed for a future permissions review and explicit install-scope/permission-diff UI.
- **Limitations:** Metadata is not yet parsed into a normalized permission model or compared against existing permissions. No live Flatpak command was run.
- **Verification:** GitHub accepted the sequential source and documentation updates. The initial CI run for this addition stopped at rustfmt; Clippy and tests were skipped. The reported line-wrap correction has been applied to `core/src/flatpak.rs`. GitHub Actions run `46231937226` passed formatting, Clippy, and all workspace tests for commit `0b61885ca500ffbe67c354b9827cfab1b53431fe`, including the permission-metadata addition. The changed source and documentation files were fetched back from GitHub and verified.


### 2026-11-29 — Apply Flatpak metadata helper formatting feedback
- **Changed:** Reformatted the `remote_metadata` function signature in `core/src/flatpak.rs`.
- **Reason:** GitHub Actions run `46231877842` stopped at rustfmt and identified this single line-wrap difference. Clippy and tests were skipped.
- **Verification:** The formatting correction was committed. GitHub Actions run `46231937226` passed formatting, Clippy, and workspace tests for commit `0b61885ca500ffbe67c354b9827cfab1b53431fe`. The final changed files were fetched back from GitHub; this confirms repository persistence as well as CI validation.


### 2026-11-29 — Verify Flatpak discovery and permission metadata
- **Changed:** Updated `HANDOFF.md` with final verification status.
- **Details:** Recorded that GitHub Actions run `46231937226` passed `cargo fmt --all -- --check`, Clippy with warnings denied, and `cargo test --workspace` for commit `0b61885ca500ffbe67c354b9827cfab1b53431fe`. The run included the Flatpak discovery adapter and read-only permission metadata methods. All changed source and documentation files were fetched back from `main`.
- **Reason:** Replace pending verification notes with the actual CI and read-back results.
- **Verification:** CI run `46231937226` passed all three Rust checks; 30 unit tests passed. GitHub read-back returned the expected files and blob SHAs. No live Flatpak installation was available for integration testing.


### 2026-11-29 — Implement initial AppImage integration (milestone 5)
- **Changed:** Added `core/src/appimage.rs`; exported `appimage` from `core/src/lib.rs`; updated `docs/ROADMAP.md`, `docs/RESEARCH.md`, and `docs/SECURITY.md`.
- **Details:** Added bounded local discovery (maximum depth 4 and 10,000 regular files), signature-based Type 1/Type 2 identification without executing candidates, executable-bit reporting, explicit direct launch without a shell or privilege elevation, user-level desktop launcher registration/unregistration under a caller-supplied XDG data home, and guarded AppImage file deletion. Registration is reversible and does not move the binary or write system-wide desktop files. Added unit tests for signatures, invalid files, nested discovery, registration/unregistration, deletion guard, and desktop Exec escaping.
- **Research:** Used Firecrawl to read the AppImage format specification, official running/desktop integration docs, and the FreeDesktop Desktop Entry Exec rules. Type 2 requires the `AI\\x02` signature at byte offset 8; Type 1 should contain `AI\\x01`. The AppImage docs describe `--appimage-mount` and `--appimage-extract` as runtime options, so ArchStore does not invoke them to inspect files.
- **Reason:** Begin milestone 5 with local file discovery and explicitly controlled desktop integration while avoiding execution of untrusted files during inspection.
- **Limitations:** Discovery currently recognizes only files with the ELF plus known AppImage magic signature; older/nonconforming Type 1 images may be missed. AppStream/icon extraction is deferred until a non-executing method is validated. No publisher verification is performed. File path changes are not monitored. No real desktop environment or AppImage sample was available for integration testing.
- **Verification:** GitHub accepted the sequential source and documentation commits. The first CI run (`46232780469`) stopped at parsing the test string for a backtick in `core/src/appimage.rs`; formatting, Clippy, and tests were skipped. The test input has been changed to a Rust raw string. A replacement CI run is pending; no validation pass is claimed yet.


### 2026-11-29 — Fix AppImage test-string parsing reported by CI
- **Changed:** Corrected the Exec-escaping test input in `core/src/appimage.rs` to use a Rust raw string literal.
- **Reason:** GitHub Actions run `46232780469` stopped before formatting because the test string used an invalid Rust escape for a backtick. No Clippy or tests ran.
- **Verification:** The corrected source file was committed. A replacement CI run is pending; no formatting, compilation, Clippy, or unit-test pass is claimed.


### 2026-11-29 — Apply AppImage adapter rustfmt feedback
- **Changed:** Reformatted the recursive scan call, launch/register error constructors, desktop filename and marker formatting, file-write chain, display-name expression, and signature assertions in `core/src/appimage.rs`.
- **Reason:** GitHub Actions run `46232840049` reached the formatting check and reported these rustfmt-only differences. Clippy and tests were skipped.
- **Verification:** The exact formatting changes were committed. A fresh CI run is pending; no formatting, compilation, Clippy, or test pass is claimed yet.


### 2026-11-29 — Complete remaining AppImage rustfmt corrections
- **Changed:** Reformatted the second AppImage validation error constructor and desktop filename expression in `core/src/appimage.rs`.
- **Reason:** The next CI run (`46232875974`) passed Rust parsing but still found two rustfmt differences in the registration and unregistration paths. Clippy and tests were skipped.
- **Verification:** Both remaining changes were committed. Another CI run is pending; no validation pass is claimed.


### 2026-11-29 — Fix AppImage discovery Clippy warning
- **Changed:** Replaced the case-insensitive comparator in `core/src/appimage.rs` with `sort_by_key`.
- **Reason:** CI run `46232909782` passed formatting but Clippy rejected the comparator under `-D warnings` as `unnecessary_sort_by`. Tests were skipped.
- **Verification:** The suggested `sort_by_key` correction was committed. A fresh CI run is pending; no complete validation pass is claimed.


### 2026-11-29 — Harden generated AppImage desktop Exec escaping
- **Changed:** Reworked `escape_exec_argument` in `core/src/appimage.rs` to encode backslash, quote, backtick, dollar, and percent characters according to the Desktop Entry string/Exec parsing layers; expanded the regression test to include a backslash.
- **Reason:** Reviewing the current FreeDesktop specification showed that quoted Exec arguments are processed after generic desktop-string escaping; literal backslashes and Exec metacharacters require preserving both layers. The original simpler escaping was insufficient.
- **Verification:** Source update committed. CI for this latest escaping change is pending; do not claim it passes until the run completes.


### 2026-11-29 — Correct AppImage Exec escaping implementation after CI parse failure
- **Changed:** Replaced the malformed generated match arm in `escape_exec_argument` with a complete character-by-character implementation in `core/src/appimage.rs`.
- **Reason:** CI run `46233025844` stopped at parsing because the previous generated edit accidentally split the dollar-sign match arm. Formatting, Clippy, and tests were skipped.
- **Verification:** The function was rewritten and fetched back for source inspection. GitHub Actions run `46233127611` passed formatting, Clippy, and workspace tests for commit `80130f0e1855c912b4e3c7f51e2b57078f2ff248`; 36 unit tests passed.


### 2026-11-29 — Remove orphaned AppImage escaping fragment
- **Changed:** Removed an orphaned duplicate tail from `core/src/appimage.rs` after the AppImage test module.
- **Reason:** CI run `46233085664` stopped at parsing with an unexpected closing delimiter. The new Exec-escaping function itself was intact, but a stale fragment from the previous replacement remained after the module.
- **Verification:** The file was fetched back and its tail now ends at the test module's closing brace. GitHub Actions run `46233127611` passed formatting, Clippy, and workspace tests for commit `80130f0e1855c912b4e3c7f51e2b57078f2ff248`; 36 unit tests passed.


### 2026-11-29 — Verify AppImage milestone CI and repository read-back
- **Changed:** Updated this handoff's final AppImage verification status.
- **Details:** GitHub Actions run `46233127611` passed `cargo fmt --all -- --check`, Clippy with warnings denied, and `cargo test --workspace` for commit `80130f0e1855c912b4e3c7f51e2b57078f2ff248`. The test suite reported 36 passed, 0 failed.
- **Reason:** Replace the pending verification state with the actual CI result for the AppImage discovery, launch, registration, removal, and desktop escaping code.
- **Verification:** The AppImage adapter and related project files were fetched back from `main`; CI passed all three checks. This does not substitute for testing against real AppImage binaries or a running KDE desktop.


### 2026-11-29 — Add AppImage path reconciliation and begin metadata milestone
- **Changed:** Extended `core/src/appimage.rs` with device/inode file identity, modification timestamps, and a pure snapshot reconciliation API. Added a rename/removal/addition regression test. Updated `core/Cargo.toml` with `quick-xml`; added `core/src/metadata.rs`; exported the module and attached optional `SoftwareMetadata` to `SoftwareItem` in `core/src/lib.rs`.
- **Details:** AppImage reconciliation detects same-filesystem renames, additions, removals, and in-place modifications between discovery snapshots. Cross-filesystem moves are represented as removal plus addition. The AppStream parser is bounded to 2 MiB input, 32 KiB text, 64 categories, and 32 screenshots; it extracts component ID/name/summary/description, developer, project license, HTTPS homepage, icon references, categories, and HTTPS screenshot URLs/captions. It rejects DTDs and processing instructions and does not fetch URLs.
- **Research:** Used Firecrawl to inspect the AppImage format/specification, AppStream metadata specification, AppImage metadata conventions, and current quick-xml reader documentation. AppImage's documented self-mount/extract switches execute the embedded runtime, so embedded AppStream extraction remains deferred rather than invoking untrusted code. A generic external SquashFS utility is not accepted as a trusted parser boundary yet.
- **Reason:** Close the path-change tracking portion of milestone 5 and establish a reusable, source-neutral metadata foundation for milestone 6 without compromising the AppImage inspection boundary.
- **Limitations:** AppImage embedded metadata extraction is not implemented; snapshot persistence is not implemented; no real KDE desktop integration test was possible. Metadata is not yet joined to Arch/Flatpak/AUR results by source-native identity, and screenshots are represented as HTTPS URLs only (not downloaded or cached). AppStream metadata does not establish publisher identity.
- **Verification:** GitHub accepted the sequential source and documentation commits. Rust formatting, Clippy, and workspace tests for these latest changes are pending CI. The changed files must be fetched back after the final handoff update; no compilation or test pass is claimed until the workflow completes.


### 2026-11-29 — Preserve AppStream XML text and apply CI formatting
- **Changed:** Refined `core/src/metadata.rs` to accumulate text fragments across XML entity references, decode the five predefined XML entities and numeric character references, accept CDATA, reject unknown named entities, and preserve whitespace around entity-separated text. Applied rustfmt corrections to `core/src/appimage.rs` and `core/src/metadata.rs`.
- **Reason:** Ensure AppStream values such as names and summaries containing ampersands are not truncated, and resolve the exact formatting differences reported by CI.
- **Verification:** CI run `46234420430` failed only at `cargo fmt --all -- --check`; Clippy and tests were skipped. The formatting corrections are committed. Replacement runs for the AppImage and metadata source commits are in progress; no compile, Clippy, or test pass is claimed yet.


### 2026-11-29 — Finish AppImage and AppStream rustfmt corrections
- **Changed:** Applied the final rustfmt change to the `AppImageChange` enum in `core/src/appimage.rs`. The AppStream parser formatting reported in run `46234475982` was also corrected in the prior commit.
- **Reason:** The first two replacement CI runs still found one formatting difference in each changed Rust source file; this final AppImage adjustment resolves the remaining reported difference.
- **Verification:** GitHub Actions run `46234519595` is running against the latest AppImage source commit. Earlier failures stopped at formatting only; Clippy and tests were skipped. Await the latest run before claiming validation.


### 2026-11-29 — Fix quick-xml entity reference match types
- **Changed:** Updated the predefined XML entity match arms in `core/src/metadata.rs` to compare byte strings, matching quick-xml's `BytesRef::as_ref()` API.
- **Reason:** GitHub Actions run `46234535142` passed formatting but compilation failed with five type mismatches because `BytesRef::as_ref()` returns `&[u8]`, not `&str`.
- **Verification:** The source correction is committed. A new CI run is pending; Clippy and tests have not passed yet.


### 2026-11-29 — Optimize AppImage snapshot reconciliation
- **Changed:** Replaced nested linear searches in `core/src/appimage.rs` with hash maps keyed by device/inode identity and canonical path.
- **Reason:** Discovery is capped at 10,000 files; a quadratic reconciliation pass could otherwise require roughly 100 million comparisons at the cap. The indexed implementation is expected linear time.
- **Verification:** Source committed; CI run for this change is pending. No new test or lint pass is claimed yet.


### 2026-11-29 — Scope the AppStream parser accumulator lint exception
- **Changed:** Added a narrowly scoped, documented `clippy::too_many_arguments` allowance to the AppStream text-routing helper in `core/src/metadata.rs`.
- **Reason:** CI run `46234630665` passed formatting and compilation but Clippy flagged the parser helper's explicit accumulator parameters. These parameters represent the bounded parse operation's distinct output fields; the exception is limited to that helper.
- **Verification:** The lint adjustment is committed. A fresh CI run is pending; unit tests have not yet run on the current code.


### 2026-11-29 — Bound AppStream text accumulation to recognized fields
- **Changed:** Added a path allowlist in `core/src/metadata.rs` so the XML text buffer only accumulates content from supported AppStream fields and description descendants.
- **Reason:** Avoid allowing irrelevant formatting whitespace elsewhere in an otherwise valid XML document to consume the bounded text buffer before useful metadata is parsed.
- **Verification:** Source committed; CI for this parser hardening is pending.


### 2026-11-29 — Add AppStream whitespace regression test
- **Changed:** Added a regression test in `core/src/metadata.rs` proving large unrelated formatting whitespace does not exhaust the bounded metadata text buffer before component identity is read.
- **Reason:** Lock in the field-path filtering added to the AppStream parser.
- **Verification:** Test committed; CI for the latest source and handoff commits is pending.


### 2026-11-29 — Fix AppStream whitespace test formatting
- **Changed:** Collapsed the long test fixture construction in `core/src/metadata.rs` to the exact rustfmt output.
- **Reason:** CI run `46234775575` found one formatting-only difference; Clippy and tests were skipped for that run.
- **Verification:** Formatting correction committed. A new CI run is pending.


### 2026-11-29 — Verify AppImage tracking and metadata parser CI
- **Changed:** Updated this handoff with the completed verification result for the AppImage reconciliation and AppStream metadata parser changes.
- **Details:** GitHub Actions run `46234821215` passed `cargo fmt --all -- --check`, Clippy with warnings denied, and `cargo test --workspace` for source commit `3286e1228cb71b60a3bba88cf32c48e5c112b34e`. The workspace reported 43 passed, 0 failed.
- **Reason:** Replace the pending verification note with the actual CI result after the entity handling, bounded text accumulation, and whitespace regression test were incorporated.
- **Verification:** The source commit passed all three CI checks. The latest handoff-only commit's own CI run is separate and remains to be checked. No real AppImage or KDE desktop integration test is implied by this CI result.


### 2026-11-29 — Verify metadata milestone handoff commit
- **Changed:** Updated the handoff's verification record after the complete AppImage/metadata change set and preceding handoff update passed CI.
- **Details:** GitHub Actions run `46234891727` passed `cargo fmt --all -- --check`, Clippy with warnings denied, and `cargo test --workspace` for commit `556dd0e198bb7866cd24e4d76a5ad099e06bf8dc`; 43 tests passed, 0 failed.
- **Reason:** Confirm that the handoff documenting the new metadata model, parser hardening, and AppImage reconciliation also passed the repository checks.
- **Verification:** All changed source, roadmap, research, security, and handoff files were fetched back from `main`. CI passed all three checks. This does not verify real AppImage extraction or KDE desktop integration.


### 2026-11-29 — Add exact AppStream source identity matching

- **Changed:** Extended `core/src/metadata.rs` to parse bounded distro `<pkgname>` mappings and exact `<bundle type="flatpak">` refs. Added strict identifier validation, duplicate suppression, exact-match predicates, and source-aware attachment helpers. Arch attachment requires an Arch item with the same native package ID; Flatpak attachment requires the complete native ref. AUR is not implicitly matched to Arch package metadata.
- **Changed:** Updated `docs/ROADMAP.md` to distinguish completed exact-identity matching from the still-pending AppStream catalog loading/source-adapter integration. Updated `docs/RESEARCH.md` with the AppStream catalog specification and Arch `appstreamcli` reference.
- **Reason:** AppStream component IDs and display names are not sufficient to map records safely to package-manager identities. Catalog package names and full Flatpak refs provide explicit matching keys.
- **Verification:** GitHub accepted the sequential metadata, roadmap, research, and handoff commits. Files still require read-back and CI. No local compile, test, or real-system catalog integration is claimed. ArchStore does not refresh AppStream metadata or automatically enrich adapter results yet.


### 2026-11-29 — Tighten AppStream catalog identifier constraints

- **Changed:** Restricted AppStream catalog `<pkgname>` parsing to the single package association allowed by the catalog format, and tightened Flatpak ref segment validation to reject dot segments and unsafe characters.
- **Reason:** Avoid accepting ambiguous multiple package mappings or malformed Flatpak refs as trusted exact identities.
- **Verification:** Correction committed to `core/src/metadata.rs`; GitHub read-back and CI for the latest commit are pending. No tests are claimed yet.


### 2026-11-29 — Apply Rust formatting to AppStream identity helpers

- **Changed:** Applied the exact formatting adjustments reported by CI in `core/src/metadata.rs`.
- **Reason:** CI run `46237314562` and its follow-up detected formatting-only differences; the first run stopped at `cargo fmt --check`, so Clippy and tests were not reached.
- **Verification:** Formatting correction committed. The latest source and handoff commits require a fresh CI run; no test or Clippy pass is claimed yet.


### 2026-11-29 — Include catalog identity tags in the parser allowlist

- **Changed:** Added `component/pkgname` and `component/bundles/bundle` to the AppStream parser's bounded text-path allowlist.
- **Reason:** CI run `46237384221` passed formatting and Clippy but exposed two failing tests: the new identity fields were handled by the value router but were not yet permitted into its text accumulator. This change closes that gap.
- **Verification:** Source correction committed; a fresh CI run is required. The previous run had 43 passing tests and 2 failing identity-mapping tests; no full pass is claimed.


### 2026-11-29 — Complete AppStream catalog loading and source enrichment (milestone 6)

- **Changed:** Extended `core/src/metadata.rs` with a bounded multi-component `MetadataCatalog`, plain XML and gzip file loading, conventional system/per-user cache discovery, exact package/ref indexes, and ambiguity rejection. Added file, decompression, combined-input, component-count, traversal-depth, traversal-entry, and discovered-file limits.
- **Changed:** Updated `core/Cargo.toml` with `flate2`; added `arch::search_with_metadata` for exact Arch package enrichment; added `flatpak::installed_items_with_metadata` for installed applications matched by complete Flatpak ref. Source-provided summaries remain authoritative and AppStream fills missing summaries.
- **Changed:** Rewrote `docs/ROADMAP.md` to correct prior line-break corruption and record milestone 6 backend completion; updated `docs/ARCHITECTURE.md`, `docs/RESEARCH.md`, and `README.md` with cache loading, identity rules, and current limitations.
- **Research:** Used Firecrawl to read the AppStream catalog specification, appstreamcli manual, Flatpak command reference, and CXX-Qt 0.10 documentation. ArchStore does not call appstreamcli refresh or Flatpak metadata refresh commands.
- **Reason:** Complete the backend metadata path before beginning the Qt application milestone, without guessing identity from display names or refreshing metadata behind the user's back.
- **Verification:** GitHub Actions run `46238415670` passed `cargo fmt --all -- --check`, Clippy with warnings denied, and `cargo test --workspace` for source commit `49d924da5d754a1801b239c3a5616bc5f7f1e47d`; 50 tests passed, 0 failed. This run includes the catalog loader, source adapters, and bounded file reads. It predates the later standalone-app CI formatting/manifest checks and does not validate the Qt app build or real-system cache discovery.

### 2026-11-29 — Start Qt 6 / Kirigami UI milestone 7

- **Changed:** Added standalone `app/Cargo.toml`, `app/build.rs`, `app/src/main.rs`, `app/src/backend.rs`, and `app/qml/Main.qml`. The crate uses CXX-Qt 0.10, embeds a QML module, exposes a Rust QObject, and renders an initial Kirigami Discover shell with source labels and placeholder Installed/Updates navigation.
- **Changed:** Added `app/README.md` with Arch build prerequisites and explicit limitations; updated root `README.md`, `docs/ARCHITECTURE.md`, and `docs/ROADMAP.md`.
- **Reason:** Begin the native Qt/QML frontend after the metadata backend milestone. The app crate is intentionally standalone so default core CI does not require Qt/Kirigami system packages.
- **Limitations:** Search only updates a status message. It does not call the package adapters, perform transactions, or refresh metadata. The Qt app has not yet been built or run on a real Arch/KDE host.
- **Verification:** GitHub accepted the sequential file commits. Read-back and the latest core CI are pending. Do not claim the Qt app builds until it is built on a Qt/Kirigami host.


### 2026-11-29 — Apply rustfmt corrections to AppStream catalog loader

- **Changed:** Applied the exact formatting changes reported by GitHub Actions in `core/src/metadata.rs`.
- **Reason:** CI run `46238124620` stopped at `cargo fmt --check`; Clippy and tests were skipped. This commit only applies the reported formatting corrections.
- **Verification:** The formatting correction is committed. A new CI run is required before claiming compilation, lint, or test success.


### 2026-11-29 — Correct import ordering and parser formatting

- **Changed:** Applied the remaining rustfmt-reported import ordering and line wrapping in `core/src/arch.rs`, `core/src/flatpak.rs`, and `core/src/metadata.rs`; removed an unused XML event binding.
- **Reason:** CI run `46238201579` stopped at formatting. These changes address the exact reported differences and the unused binding before Clippy runs.
- **Verification:** Corrections committed sequentially. A new CI run must pass before compilation and tests can be claimed.


### 2026-11-29 — Finish catalog event-writer formatting

- **Changed:** Corrected the remaining repeated writer-chain wrapping and one trailing-comma difference in `core/src/metadata.rs` reported by CI.
- **Reason:** CI run `46238262935` passed earlier stages only as far as formatting and found three remaining formatting differences; Clippy and tests were skipped.
- **Verification:** Formatting-only correction committed. Await a new run for the current source.


### 2026-11-29 — Bound catalog file reads before allocation

- **Changed:** Replaced unbounded `fs::read` for AppStream catalog files with file-size preflight plus a bounded `Read::take` read, retaining the existing compressed and decompressed size caps.
- **Reason:** A post-read size check alone would still allow a very large local file to allocate excessive memory before rejection. The reader now enforces the cap during the read itself.
- **Verification:** Source change committed. CI for the catalog loader is still running on the preceding commit; this change needs its own formatting, Clippy, and test run.


### 2026-11-29 — Format bounded catalog file metadata handling

- **Changed:** Applied the final rustfmt line-wrap correction to the file metadata error mapping in `core/src/metadata.rs`.
- **Reason:** CI runs `46238374086` and `46238382368` both stopped at one formatting-only difference; Clippy and tests were skipped for those commits.
- **Verification:** Formatting correction committed. A fresh CI run is required for the bounded-read implementation.


### 2026-11-29 — Add standalone Qt app checks to CI

- **Changed:** Updated `.github/workflows/ci.yml` to run rustfmt against `app/Cargo.toml` and validate its standalone Cargo manifest without requiring Qt system libraries.
- **Reason:** The Qt application is deliberately outside the default workspace. Its Rust formatting and package manifest should still be checked automatically, even though a real Qt/Kirigami build requires a host with those libraries installed.
- **Verification:** Workflow change committed. The next CI run will validate both new checks; the application has not been compiled or launched.


### 2026-11-29 — Format the CXX-Qt build script

- **Changed:** Applied the rustfmt-reported line wrapping to `app/build.rs`.
- **Reason:** The new standalone-app CI formatting check found one formatting-only difference and skipped manifest validation and subsequent checks.
- **Verification:** Formatting correction committed. A fresh workflow run will verify both app formatting and manifest metadata.


### 2026-11-29 — Verify metadata completion and Qt app static checks

- **Changed:** Updated this handoff with the final CI result for the metadata loader, source adapters, app scaffold, and CI configuration.
- **Details:** GitHub Actions run `46238569823` passed root workspace formatting, standalone app Rust formatting, standalone app Cargo manifest validation, Clippy with warnings denied, and `cargo test --workspace`; 50 tests passed, 0 failed. The run used source commit `bb449e6b96d8c5ca14de028b20566ac845a99933`.
- **Reason:** Confirm that the completed Step 6 backend and the Step 7 starter files pass all checks that can run without Qt/Kirigami system libraries.
- **Verification limits:** The app manifest and Rust formatting passed, but the Qt application itself was not compiled or launched. Real Arch AppStream cache discovery, Flatpak system integration, QML runtime imports, and GUI behavior still require an Arch/KDE host.


### 2026-11-29 — Start Step 8 transaction-preview groundwork
- **Changed:** Added `core/src/transaction.rs`; exported `transaction` from `core/src/lib.rs`; updated `docs/ROADMAP.md`.
- **Details:** Added bounded validation for data-only transaction previews (non-empty and capped change list, consistent source, duplicate identity rejection, bounded text, and source/scope checks) plus a provisional single-item preview builder with explicit warnings.
- **Reason:** Begin transaction planning without exposing unsafe package-manager execution or implying dependencies/conflicts have been resolved.
- **Limitations:** This is a preview data scaffold, not an executable transaction. Dependency resolution, full-upgrade semantics for official Arch operations, package-manager lock handling, privilege boundaries, conflict/signature/disk-space checks, confirmation UI, recovery, and execution remain unimplemented. The Qt UI's live adapter search/detail wiring in Step 7 also remains incomplete.
- **Verification:** GitHub writes accepted. Read-back and CI verification pending; no build/test pass is claimed for this addition.


### 2026-11-29 — Wire Discover search to read-only adapters (Step 7)
- **Changed:** Updated `app/src/backend.rs` to query cached official Arch search, AUR RPC, and Flatpak searches in both user and system scope; normalized and deduplicated results through the shared catalog. Added a results QString property. Updated `app/qml/Main.qml` to render result text and partial-source status in the Discover page.
- **Reason:** Move the Kirigami shell from placeholder search toward a working unified catalog experience.
- **Safety/limitations:** This search is synchronous and can temporarily block the GUI thread, especially on network latency. AUR RPC is timeout-bounded by its core adapter; Flatpak searches do not refresh remote metadata. Official Arch search does not synchronize databases. AppImage discovery, asynchronous search/threading, source filters, richer result cards, and details/screenshots are not yet integrated. Flatpak refs are currently constructed from the returned app ID, host architecture, and branch; this is provisional identity normalization and requires validation against actual Flatpak output.
- **Verification:** GitHub write accepted; read-back and CI pending. No Qt build or GUI runtime test claimed.


### 2026-11-29 — Correct transaction-preview formatting detected by CI
- **Changed:** Applied rustfmt's required wrapping to `core/src/transaction.rs`.
- **Reason:** GitHub Actions run `46239160152` failed at the workspace formatting check; later checks were skipped. The failure was formatting-only.
- **Verification:** Correction committed as `a7e756ef7563440153656182718979348eee452f`. Read-back and CI verification for this correction are pending. No compile, Clippy, or tests are claimed.


### 2026-11-29 — Apply Discover backend formatting reported by CI
- **Changed:** Formatted `app/src/backend.rs` as required by the standalone app Rust formatting check.
- **Reason:** Run `46239301809` passed workspace formatting but failed the separate app formatting step, so manifest validation and later checks were skipped.
- **Verification:** Backend formatting correction committed as `768ebc5e4a18fb91a7f40e711fe97a04bd6dda0f`; read-back and CI pending. No application build or runtime verification claimed.


### 2026-11-29 — Finish remaining backend rustfmt adjustment
- **Changed:** Wrapped the summary fallback expression in `app/src/backend.rs` to match rustfmt.
- **Reason:** CI run `46239339199` identified one remaining app-formatting discrepancy; later checks were skipped.
- **Verification:** Correction committed as `057464214593a28a137713aa6aea99d987e0828b`; read-back and CI are pending. No Qt build or runtime validation claimed.


### 2026-11-29 — Correct escaped line breaks in backend source
- **Changed:** Fixed the escaped newline characters in the summary fallback expression in `app/src/backend.rs`.
- **Reason:** A previous formatting correction was serialized with literal backslash-n text in that code expression, instead of actual source line breaks. This is a source correctness issue, beyond rustfmt.
- **Verification:** Commit `6d4bc0bae5238e32a8feb0778e266d974e09fc42` accepted; file read-back and fresh CI pending. The standalone app is not yet compiled locally.
