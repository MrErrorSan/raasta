<p align="center">
  <img src="docs/superpowers/specs/brand/raasta-logo.svg" width="96" alt="Raasta logo: a winding road on a crimson tile">
</p>

<h1 align="center">Raasta</h1>

<p align="center">
  One-click access to sites your ISP blocks by name, from the Windows tray.<br>
  <em>Raasta</em> (راستہ) is Urdu for "the way through".<br>
  <a href="https://mrerrorsan.github.io/raasta/">Website</a>
</p>

> **Status: in development.** 0.0.1 was the first test build; 0.0.2 adds automatic updates. The
> design is final: see [the spec](docs/superpowers/specs/2026-12-13-raasta-tray.md) and
> [the approved UI](docs/superpowers/specs/ui/UI-SPEC.md).

## What it does

Some ISPs block sites by looking at the name your browser sends when it opens a secure
connection (SNI-based DPI). PTCL in Pakistan blocks DeviantArt this way, for example.
Raasta runs [zapret2](https://github.com/bol-van/zapret2) to get around this, and makes
it something anyone can use:

- **One big Connect button.** Raasta picks the method that works best on your own
  connection.
- **Finds the best method itself.** It tries every known method against your test
  sites and ranks them, first by whether every site opens, then by speed.
- **Fixes itself.** It checks your test sites every few minutes. If the method stops
  working, it switches to the next one that works.
- **You choose the sites.** The default is "All sites except these", and you can
  switch to "Only these sites".
- **Light.** It aims for about 30 MB in the tray, with no browser engine inside. The
  zapret2 engine runs as its own small process next to it.
- **Keeps itself up to date.** It downloads a new version quietly and installs it the next
  time it starts. If that version doesn't start, the old one comes back.
- **Leaves nothing behind.** If you quit Raasta, or it crashes or gets ended, the bypass
  stops with it and your traffic goes direct.

## What it isn't

Raasta doesn't hide your IP or your traffic. It isn't a VPN or a proxy: it only
changes how your own connection's first packets look. It sends no data about you
anywhere. It opens your test sites, and if one can't be reached, it looks up that site's
address at Cloudflare (1.1.1.1). Once a week it asks GitHub whether there is an update
(you can turn that off). Sites that block you by IP address, or that are blocked in other ways, stay blocked.

## What it needs from your PC

- Windows 10 (version 1809 or later) or Windows 11, 64-bit.
- **Administrator rights.** Raasta always runs as administrator, so Windows asks once
  when you open it. "Start with Windows" uses a scheduled task, so there is no prompt at
  sign-in.
- **The WinDivert network driver.** zapret2 needs it to see your connection's packets.
  The setup carries the files from the official zapret2 release, so it works offline.
  Raasta checks every file against a fixed fingerprint and tells you about the driver
  before its first start. If a file goes missing, it downloads the same release again.

## Install

Paste this into PowerShell. It downloads the newest setup, checks it and starts it (for now
that is a test release); Windows asks for permission first:

```powershell
irm https://raw.githubusercontent.com/MrErrorSan/raasta/main/install.ps1 | iex
```

Prefer to download it yourself? Releases are on the
[Releases page](https://github.com/MrErrorSan/raasta/releases) as
`Raasta-Setup-<version>.exe`, with `SHA256SUMS.txt`. Run the setup and open Raasta
from the Start menu. A winget package (`winget install MrErrorSan.Raasta`) will follow
from 0.0.2.

Raasta then updates itself, from **Preferences › General**. Version 0.0.1 can't do that yet, so
run the setup of a newer version over it once.

To remove it, uninstall Raasta from Settings > Apps. The uninstaller stops Raasta,
removes "Start with Windows" and the engine files, and asks whether to delete your
settings in `%ProgramData%\Raasta`.

## Build from source

You need Windows and Rust 1.100 (pinned in `rust-toolchain.toml`; rustup picks it up).
CI builds on `windows-latest` with the MSVC toolchain.

```sh
cargo build --release
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The installer needs [Inno Setup 6](https://jrsoftware.org/isinfo.php) and is built from
[`packaging/windows/Raasta.iss`](packaging/windows/Raasta.iss) by
`scripts/make-windows-setup.ps1`, which passes in the version from `Cargo.toml`.

To check RAM use: `./scripts/measure-ram.ps1` (a running `raasta` and its engine, at
20, 40, 60 and 80 seconds), or `./scripts/measure-ram.ps1 -Exe target\release\raasta.exe`.

**Without MSVC:** the Windows GNU toolchain can't link `windows-sys` 0.61, but you can
cross-build and test from WSL (Ubuntu with rustup and `mingw-w64`; WSL runs the test
`.exe` on Windows):

```sh
rustup target add x86_64-pc-windows-gnu
cargo test --target x86_64-pc-windows-gnu -p raasta-engine
```

## Contributing

- All development happens on the **`dev`** branch.
- **`main`** holds released code only.
- Open pull requests against `dev`. CI must pass: fmt, tests, and clippy with warnings
  as errors.
- Read [CLAUDE.md](CLAUDE.md) for the project's documents and rules (written for
  coding agents, but useful to anyone).

## Credits

Raasta stands on other people's work: [zapret2](https://github.com/bol-van/zapret2) by
bol-van, [WinDivert](https://github.com/basil00/WinDivert) by basil00, the strategy data
from [zapret2-gui](https://github.com/mqclass/zapret2-gui) and kinlay0, the design of
[Sluis](https://github.com/rayytor/sluis)'s site checker and ranking, and the app shell
of [thinkvision-control](https://github.com/MrErrorSan/thinkvision-control). Who made
what, and under which licence, is in [ATTRIBUTION.md](ATTRIBUTION.md).

## License

[GPL-3.0-or-later](LICENSE).
