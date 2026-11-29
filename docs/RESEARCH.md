# Technical Research

This document records primary references that inform the proposed design. It is not a claim that all integrations have been implemented.

## Arch package management

- [pacman(8)](https://man.archlinux.org/man/pacman.8.en) — command behavior, sync operations, upgrades, and package transactions.
- [libalpm(3)](https://man.archlinux.org/man/libalpm.3.en) — the library underlying pacman.
- [alpm Rust crate documentation](https://docs.rs/alpm/latest/alpm/) — current docs expose the `Alpm`, `Db`, and `Package` APIs; docs.rs reported alpm 5.0.2 (published 2026-11-04) and the upstream README says the bindings target libalpm 15.x. Compatibility with the target distro's installed libalpm must be verified before enabling a direct binding.
- [alpm.rs upstream repository](https://github.com/archlinux/alpm.rs) — binding source and compatibility notes.
- [pacmanconf crate](https://docs.rs/pacmanconf/latest/pacmanconf/) — Rust parser for pacman.conf; investigate alongside libalpm for repository configuration loading.
- [Arch Wiki: AUR helpers](https://wiki.archlinux.org/title/AUR_helpers) — expectations and cautions around helper behavior.
- [Arch Wiki: System maintenance](https://wiki.archlinux.org/title/System_maintenance) — maintenance practices and partial-upgrade warnings.

## AUR

- [AUR RPC interface](https://wiki.archlinux.org/title/Aurweb_RPC_interface) — RPC v5 search and info endpoints.
- [AUR web interface](https://aur.archlinux.org/) — package discovery and package build-file source.
- [AUR cgit plain-file endpoint](https://aur.archlinux.org/cgit/aur.git/plain/PKGBUILD?h=paru-bin) — example of retrieving a PKGBUILD as plain text for inspection.
- [Arch Wiki: Arch User Repository](https://wiki.archlinux.org/title/Arch_User_Repository) — package acquisition, PKGBUILD review, and build workflow.
- [Arch Wiki: makepkg](https://wiki.archlinux.org/title/Makepkg) — makepkg usage; running makepkg as root is disallowed.
- [SRCINFO(5)](https://man.archlinux.org/man/SRCINFO.5.en) — formal `.SRCINFO` sections, split-package overrides, multi-value keys, and architecture-specific metadata.
- AUR packages are build recipes, not official binary repository packages. Their build scripts and sources require review.

## Flatpak

- [Flatpak documentation](https://docs.flatpak.org/en/latest/) — remotes, installations, refs, runtimes, and application permissions.
- [Flatpak command reference](https://docs.flatpak.org/en/latest/flatpak-command-reference.html) — command-line operations and supported `--columns` fields for `remotes`, `list`, and `search`.
- [flatpak-search(1)](https://man7.org/linux/man-pages/man1/flatpak-search.1.html) — search uses AppStream data; available metadata can be stale until refreshed by Flatpak.

## AppImage

- [AppImage documentation](https://docs.appimage.org/) — format and integration guidance.
- [AppImage specification](https://docs.appimage.org/reference/specification.html) — current Type 2 specification; format signature is `AI\\x02` at byte offset 8.
- [AppImage desktop integration](https://docs.appimage.org/reference/desktop-integration.html) — desktop-entry metadata and AppImage-specific keys.
- [Running AppImages](https://docs.appimage.org/user-guide/run-appimages.html) — execution, mounting, and extraction behavior; the documented self-mount/extract switches invoke the AppImage runtime.
- [Desktop Entry Specification: Exec key](https://specifications.freedesktop.org/desktop-entry/latest-single/#exec-variables) — argument quoting, reserved characters, and literal percent escaping.
- [AppStream metadata in AppImages](https://docs.appimage.org/packaging-guide/optional/appstream.html) — optional metadata that can improve software-center discovery. The AppImage specification recommends `usr/share/metainfo/$ID.appdata.xml` for embedded component metadata.
- [AppImage specification draft](https://github.com/AppImage/AppImageSpec/blob/master/draft.md) — AppStream metadata path and optional metadata conventions.
- [AppStream upstream metadata specification](https://www.freedesktop.org/software/appstream/docs/chap-Metadata.html) — component identity, descriptions, icons, categories, and screenshot structure.
- [quick-xml Rust documentation](https://docs.rs/quick-xml/latest/quick_xml/) — bounded pull-based XML event parsing.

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

## Implementation notes (2026-11-29)

- Initial official-repository search currently invokes `pacman -Ss --color never` without shell interpolation. This is read-only and uses the host's configured repositories, but it is a deliberate CLI bridge, not the planned direct libalpm adapter. It does not synchronize databases.
- AUR search and exact-name package info use the official RPC v5 endpoints with a bounded HTTP timeout. Info batches are capped at 200 package names and 4,000 encoded URI bytes, below the documented server URI limit.
- AUR build-file retrieval uses the fixed official cgit plain-file endpoint, validates package-base names and relative paths, and caps each response at 1 MiB. The result is returned as text only; ArchStore does not execute it. `AurClient::fetch_srcinfo` is a convenience wrapper for retrieving the generated metadata file.
- `core/src/srcinfo.rs` parses `.SRCINFO` as inert metadata, validates required sections and fields, retains unknown keys, and merges split-package overrides without evaluating PKGBUILD shell code. Package-specific build/test dependencies and source/checksum declarations are rejected where the format forbids them.
- The shared catalog deduplicates only identical `(source, native_id)` identities, preserving same-named packages from separate sources.
- `core/src/flatpak.rs` adds read-only CLI discovery: configured remotes (`flatpak remotes`), installed refs (`flatpak list`), and searches (`flatpak search`), each explicitly scoped with `--user` or `--system`. It does not refresh AppStream data or perform package mutations. The parser currently expects tab-delimited output from the selected `--columns`; verify this behavior across supported Flatpak versions before relying on it in production.
- Flatpak search reads the local AppStream catalog; results can be stale. The adapter also retrieves installed-app permission metadata with `flatpak info --show-permissions` and remote application metadata with `flatpak remote-info --show-metadata`. The metadata is returned as inert text, with argument validation and a 1 MiB output cap; permission-diff UI and transaction previews remain unimplemented.

## AppImage implementation notes (2026-11-29)

- `core/src/appimage.rs` adds local AppImage discovery by reading only the first 11 bytes and checking the ELF magic plus the AppImage `AI\\x01` / `AI\\x02` signature at offset 8. Directory traversal is bounded (depth 4, 10,000 regular files) and does not follow symlinks. The format does not require a filename extension. Type 2 requires the magic; Type 1's spec says it should contain it, so nonconforming/older Type 1 images may not be identified.
- AppImage discovery does not execute, mount, or extract candidate files. The official user guide documents `--appimage-mount` and `--appimage-extract` as runtime options, so invoking them would execute untrusted code; embedded AppStream extraction remains deferred until a non-executing inspection method is validated.
- The adapter provides explicit launch (direct `Command`, no shell or privilege elevation), user-level desktop registration/unregistration under a supplied XDG data home, and AppImage file removal. Callers must obtain confirmation before launch or deletion. Registration does not move the file or alter system-wide desktop directories; desktop entry Exec arguments follow the FreeDesktop quoting rules. Publisher identity is not verified.

## Revalidation

Before implementing an adapter, verify the current upstream API, supported output formats, compatibility, and licensing. Record any deviations from these references in the relevant design document.
## Metadata implementation notes (2026-11-29)- `core/src/metadata.rs` adds a bounded AppStream component parser (2 MiB XML cap, 32 KiB text cap, 64 categories, 32 screenshots). It extracts component identity, name, summary, description, developer, project license, HTTPS homepage, stock/cached or HTTPS remote icon references, categories, and HTTPS screenshot URLs/captions. DTDs and processing instructions are rejected; metadata URLs are not fetched.- `SoftwareItem` can carry an optional `SoftwareMetadata`. Callers must match the AppStream component ID to a source-specific package identity; display-name matching is not sufficient. Existing package summaries are not overwritten when attaching richer metadata.- AppImage embedded metadata remains unavailable: its filesystem payload is SquashFS, but the official AppImage self-mount/extract options execute the embedded runtime. We are not introducing a shell-out to an arbitrary `unsquashfs` binary or parsing hostile filesystem images without a reviewed, bounded extraction boundary.- AppImage discovery snapshots now include device/inode identity and modification timestamps. `reconcile` detects additions, removals, same-filesystem renames, and in-place changes. Cross-filesystem moves cannot preserve inode identity and are reported as removal plus addition. A persistence layer for snapshots is not yet implemented.

## AppStream source identity research (2026-11-29)

- [AppStream catalog XML specification](https://www.freedesktop.org/software/appstream/docs/chap-CatalogData.html) defines distro catalog package associations with `<pkgname>` and Flatpak bundle associations with bundle metadata. These are explicit source identifiers; display names and upstream component IDs alone are not package mappings.
- [Arch appstreamcli manual](https://man.archlinux.org/man/appstreamcli.1.en) documents a local component index matched to distribution package names, plus read-only `get` and `dump` operations. Refresh commands are separate and require root; ArchStore must not invoke them as part of ordinary discovery.
- `core/src/metadata.rs` now retains bounded, validated `<pkgname>` values and exact `<bundle type="flatpak">` refs. `matches_arch_package`, `matches_flatpak_ref`, and the corresponding attach helpers require exact native IDs and correct source kinds. AUR items are deliberately not treated as Arch repository package matches.
- This is identity-matching support, not a complete catalog ingestion path. ArchStore does not yet load the system AppStream catalog into its adapters, refresh metadata, or enrich Flatpak search results automatically. Do not imply those integrations are complete.


## AppStream catalog loading and Qt 6 / Kirigami (2026-11-29)

- [AppStream catalog metadata specification](https://www.freedesktop.org/software/appstream/docs/chap-CatalogData.html) — distribution catalogs associate components with package names using `<pkgname>` and declare Flatpak refs through `<bundle type="flatpak">`. Component IDs and display names alone are not package-manager identities.
- [appstreamcli manual](https://www.freedesktop.org/software/appstream/docs/re01.html) — the local component index is generated from distributor-provided AppStream XML/DEP-11 data; `get` and `dump` are read operations. `refresh`/ `refresh-cache` are distinct root operations and are not called by ArchStore.
- [Flatpak command reference](https://docs.flatpak.org/en/latest/flatpak-command-reference.html) — Flatpak maintains system-wide and per-user installation data; ArchStore reads local cached AppStream catalogs instead of invoking refresh commands during discovery.
- [CXX-Qt 0.10 getting started](https://github.com/KDAB/cxx-qt/blob/main/book/src/getting-started/4-cargo-executable.md) — official Cargo-only build pattern for a Rust executable that embeds a QML module and exposes Rust QObjects.
- [CXX-Qt 0.10 crate](https://docs.rs/cxx-qt/0.10.0/cxx_qt/) and [cxx-qt-build 0.10](https://docs.rs/cxx-qt-build/0.10.0/cxx_qt_build/) — current binding and build-helper API references.
- [KDE Kirigami](https://develop.kde.org/frameworks/kirigami/) — adaptive Qt Quick framework used by the initial ArchStore window.

### Implemented metadata behavior

- `MetadataCatalog` parses multi-component catalog XML streams and indexes exact package/ref identities. Plain XML and gzip catalogs are supported.
- Catalog file size is capped at 32 MiB per compressed or plain file; decompressed files are also capped at 32 MiB; combined decompressed input is capped at 128 MiB. Discovery is bounded to 256 files, 10,000 directory entries, and depth 5. Parsed components are capped at 20,000.
- Conventional cache roots include `/var/cache/swcatalog/xml`, `/usr/share/swcatalog/xml`, `/var/lib/flatpak/appstream`, and the per-user Flatpak AppStream cache under XDG data home or `~/.local/share`.
- The loader performs no metadata refresh, network request, or remote URL download. Ambiguous package/ref mappings are ignored rather than guessed.
- `arch::search_with_metadata` enriches official Arch results only; AUR is not silently joined to official package metadata. `flatpak::installed_items_with_metadata` creates source-aware installed app items and matches their complete Flatpak refs. Existing package-manager descriptions take precedence.
- Step 6 does not include safe embedded AppImage metadata extraction; executing or mounting an AppImage remains prohibited for inspection.
