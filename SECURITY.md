# Security

Raasta runs elevated and loads a kernel network driver (WinDivert, through zapret2), so
security reports matter.

## Reporting

Please don't open a public issue for a vulnerability. Use GitHub's
[private vulnerability reporting](https://github.com/MrErrorSan/raasta/security/advisories/new)
instead. Expect a reply within a week.

## What's in scope

- Raasta's own code, its installer, and how it downloads, verifies and runs the engine
  files.
- How it checks, downloads and installs its own updates (`crates/updater`).
- Files Raasta reads its settings from (`%ProgramData%\Raasta\`).

Bugs in zapret2 or WinDivert themselves belong upstream:
[bol-van/zapret2](https://github.com/bol-van/zapret2) and
[basil00/WinDivert](https://github.com/basil00/WinDivert).

## Supported versions

Only the latest release.
