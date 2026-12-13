<p align="center">
  <img src="docs/superpowers/specs/brand/raasta-logo.svg" width="96" alt="Raasta logo: a winding road on a crimson tile">
</p>

<h1 align="center">Raasta</h1>

<p align="center">
  One-click access to sites your ISP blocks by name, from the Windows tray.<br>
  <em>Raasta</em> (راستہ) is Urdu for "the way through".
</p>

> **Status: in development.** No release yet. The first test build will be 0.0.1. The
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
- **Light.** About 30 MB in the tray, with no browser engine inside.
- **Leaves nothing behind.** If you quit Raasta, or it crashes or gets ended, the bypass
  stops with it and your traffic goes direct.

Raasta doesn't hide your IP or your traffic. It isn't a VPN or a proxy, and it sends
nothing anywhere: it only changes how your own connection's first packets look.

## Requirements

- Windows 10 or 11, 64-bit.
- Administrator rights. zapret2 uses the WinDivert network driver, and Raasta tells you
  before installing it.

## Install

Releases will be on the [Releases page](https://github.com/MrErrorSan/raasta/releases)
as `Raasta-Setup-<version>.exe`, with `SHA256SUMS.txt`. A winget package
(`winget install MrErrorSan.Raasta`) will follow from 0.0.2.

## Build from source

Rust (the version in `rust-toolchain.toml`) and Windows:

```sh
cargo build --release
cargo test --workspace
```

The installer needs [Inno Setup 6](https://jrsoftware.org/isinfo.php):
`./scripts/make-windows-setup.ps1`.

## Contributing

- All development happens on the **`dev`** branch.
- **`main`** holds released code only.
- Open pull requests against `dev`. CI must pass: fmt, tests, and clippy with warnings
  as errors.
- Read [CLAUDE.md](CLAUDE.md) for the project's documents and rules (written for
  coding agents, but useful to anyone).

## Credits

Raasta stands on other people's work:

- [zapret2](https://github.com/bol-van/zapret2) by bol-van (MIT)
- [WinDivert](https://github.com/basil00/WinDivert) (LGPL-3.0)
- The strategy catalogue from [zapret2-gui](https://github.com/mqclass/zapret2-gui) and
  kinlay0 (MIT)
- The Sluis probe and ranking rules

Full attribution will be in `ATTRIBUTION.md`.

## License

[GPL-3.0-or-later](LICENSE).
