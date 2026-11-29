# Security

ArchStore interacts with system package management and third-party build scripts. Security boundaries are core product requirements.

## Threat model

Relevant risks include:

- Malicious or compromised packages and build scripts.
- Typosquatting and misleading names or metadata.
- Dependency confusion across software sources.
- Privilege escalation through unsafe command construction.
- Concurrent package-manager operations and database corruption.
- Misleading publisher, rating, or integrity claims.
- Malicious local files presented as AppImages or metadata.

ArchStore cannot guarantee that every package is safe. It must communicate provenance and avoid creating unnecessary trust.

## Privilege handling

- Run the UI, search, metadata parsing, and AUR build steps as the ordinary user.
- Never run AUR builds or makepkg as root.
- Do not expose a generic root shell or arbitrary privileged command runner.
- Keep privileged operations narrow, explicit, and auditable.
- Require user confirmation before system-level changes.
- Do not store passwords or attempt to bypass the system authentication mechanism.

## pacman and libalpm

- Never perform a standalone sync-only operation that can create a partial-upgrade state (`pacman -Sy`).
- Prefer coherent full system upgrades.
- Serialize package database mutations.
- Respect the package database lock; do not delete lock files automatically.
- Show the resolved transaction before execution.
- Preserve original error output for diagnosis.

## AUR

- Treat AUR content as untrusted user-contributed code.
- Show PKGBUILD and related files before a build.
- Build as an unprivileged user in a dedicated working directory.
- Do not silently execute install scripts or patches with elevated privileges.
- Clearly label AUR packages and their maintainer information.
- Explain that reviewing a PKGBUILD does not prove its sources or resulting binary are safe.

## Flatpak

- Display remote and installation scope.
- Make permission information visible when available.
- Do not silently add remotes or change scope.
- Explain that sandboxing reduces some risks but does not make every application trustworthy.

## AppImage

- Do not execute, mount, or extract an AppImage merely to inspect its metadata.
- Identify candidate files by format signatures and treat all embedded or sidecar metadata as untrusted.
- Treat AppStream fields, icons, screenshot URLs, and desktop entries as untrusted input. Parse XML with strict input/field/count limits; reject DTDs and processing instructions. Do not fetch metadata-provided URLs automatically.
- Escape metadata before rendering it and follow the Desktop Entry specification when generating launchers.
- Keep desktop integration user-scoped, explicit, and reversible; never write system-wide entries without a separately reviewed privileged workflow.
- Launch and file deletion are consequential actions: require explicit user confirmation in the presentation layer before invoking the core operations.
- Do not equate metadata presence or a format signature with publisher verification.

## Data and logging

- Avoid collecting telemetry by default.
- Do not log authentication secrets or environment variables wholesale.
- Keep logs local unless the user explicitly exports or shares them.
- Sanitize untrusted strings in UI and diagnostic views.
- Preserve useful raw command output without allowing it to become executable input.

## Reporting vulnerabilities

Until a dedicated security contact is configured, do not publish exploit details in public issues. Contact the repository owner privately through a verified channel and include reproduction steps, affected versions, and impact. A formal disclosure policy should be added before a stable release.
