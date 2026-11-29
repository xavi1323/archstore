# Contributing

Thanks for your interest in ArchStore. The project is in its planning and early-development stage, so design feedback and small, focused contributions are especially useful.

## Before starting

- Check existing issues and pull requests for related work.
- For substantial changes, open an issue first to discuss scope and design.
- Keep changes focused and explain the user-visible impact.
- Do not present planned functionality as implemented functionality.

## Engineering principles

- Preserve source identity across Arch, AUR, Flatpak, and AppImage results.
- Prefer typed interfaces and source-specific adapters over arbitrary shell commands.
- Keep the UI responsive; do not block the main event loop.
- Treat remote metadata and AUR build files as untrusted input.
- Never run AUR builds as root.
- Avoid partial system upgrades and unsafe package-manager concurrency.
- Include actionable errors while retaining original diagnostic output.

## Pull requests

A useful pull request should include:

1. A concise description of the problem and solution.
2. The relevant issue, if one exists.
3. Tests or a clear explanation of why tests are not applicable.
4. Screenshots for significant UI changes.
5. Notes about security, privilege, or package transaction implications.

Keep unrelated formatting or refactoring out of focused changes.

## Reporting bugs

Include the Arch-based distribution, relevant package versions, reproduction steps, expected behavior, actual behavior, and sanitized logs. Remove usernames, tokens, personal paths, and other private information before posting logs.

## License

The repository license has not yet been selected. Please do not assume that contribution terms or reuse permissions are established until a license is added.
