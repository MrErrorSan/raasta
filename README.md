<p align="center"><img src="docs/superpowers/specs/brand/raasta-logo.svg" width="96" alt="Raasta logo: a white winding road on a crimson tile"></p>

<h1 align="center">Raasta</h1>

<p align="center">
  <b>Open sites your internet provider blocks by name, without a VPN.</b><br>
  A free Windows app with one Connect button, on your own connection.<br>
  <em>Raasta</em> (راستہ) is Urdu for "the way through".
</p>

<p align="center">
  <a href="https://mrerrorsan.github.io/raasta/"><img src="https://img.shields.io/badge/website-visit-blue" alt="Visit the website"></a>
  <a href="../../releases"><img src="https://img.shields.io/github/v/release/MrErrorSan/raasta?include_prereleases&label=download" alt="Download the newest release"></a>
  <a href="../../actions/workflows/ci.yml"><img src="https://github.com/MrErrorSan/raasta/actions/workflows/ci.yml/badge.svg?branch=dev" alt="Build status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0--or--later-blue" alt="Licence: GPL 3.0 or later"></a>
</p>

<p align="center">
  <img src="docs/screenshots/off.webp" width="300" alt="Raasta's window when it's off: one big round Connect button, with Best method, Test sites and Preferences under it">
  <img src="docs/screenshots/connected.webp" width="300" alt="Raasta's window when it's on: the round button is crimson and the state says Connected">
</p>

You open a site and the browser says **"This site can't be reached. The connection was reset."** The site is up. Your
internet provider read its name at the start of the connection and cut it.

Raasta changes how the start of the connection looks, so the filter misses the name and the site opens.

## Install

You need Windows 11, or Windows 10 version 1809 or later, 64-bit.

1. **[Download the setup](../../releases)** (`Raasta-Setup-<version>.exe`) and open it.
2. If Windows says it "protected your PC", choose **More info → Run anyway**. It says that because the setup isn't
   code-signed yet.
3. Open **Raasta**. It tells you about its network driver first. Then it looks for a method that opens your test sites, and
   connects.

Prefer a command? Paste this into PowerShell. It downloads the newest setup, checks it and opens it:

```powershell
irm https://raw.githubusercontent.com/MrErrorSan/raasta/main/install.ps1 | iex
```

> **You get 0.0.1, a test release.** The pictures and descriptions here show 0.0.2, which isn't out yet. In 0.0.1 the window
> looks older, the first setup takes 5 to 8 minutes, and there are no automatic updates: install 0.0.2 over it once.

To remove it, uninstall Raasta in **Settings → Apps**. It asks whether to delete your settings too.

## Before you install

- **It isn't a VPN.** Your IP address stays the same, and your provider can still see which sites you visit.
- **It opens sites that are blocked by name.** A site blocked in another way, such as by its address, stays blocked. Raasta
  tells you which one it is.
- **It needs administrator rights** every time it runs. Windows asks when you open it.
- **It uses a network driver,** [WinDivert](https://github.com/basil00/WinDivert), and tells you before it first loads it. Some
  antivirus apps warn about this driver or remove it.
- **It's in development.** It has been tried on one line in Pakistan. Other providers may block differently.

## What it does

- **Finds a working method by itself.** There are 33. **Best method** tries them all and picks the fastest.
- **Switches by itself.** It checks your test sites every hour, or as often as you choose, and moves to another method if the
  current one stops working.
- **Lets you choose the sites:** all except the ones you list, or only the ones you list.
- **Stays in the tray,** and starts with Windows if you want.
- **Stays small.** It aims for about 30 MB of memory, plus a small engine beside it.
- **Leaves nothing running.** If you quit Raasta, or it crashes, your connection goes direct, as before.

## Questions

**What does it send about me?**
No data about you. It opens your test sites to check them. If one can't be reached, it looks up that site's address at
Cloudflare (1.1.1.1). Once a week it asks GitHub whether there is a new version, and you can turn that off in
**Preferences → General**.

**A site still doesn't open. Why?**
Add it under **Test sites** and look at what it says:

| It says | What it means |
|---|---|
| **Connection cut** | It's blocked by name. Press **Best method**: another one may open it |
| **DNS block** | Your provider gives a false address for the site. No method can fix this |
| **No connection** | The site is down, or its address is blocked. No method can fix this |

**A normal site broke while Raasta is on.**
Add it to **Leave these alone** in **Preferences → Sites**.

**My antivirus removed a file.**
Raasta says which one. Restore it from quarantine, then press **Retry**.

**It says "Another bypass app is running".**
Raasta can't run beside another zapret app, such as zapret2-gui. It offers to stop it for you.

**Am I allowed to use it?**
That depends on the rules where you live and your provider's terms.

Something else? [Open an issue](../../issues).

---

## For advanced users and developers

### How it works

When your browser opens a secure site, it first sends the site's name unencrypted (this is called SNI). Some providers run
filters that read it (deep packet inspection, or DPI) and cut the connection. Raasta runs
[zapret2](https://github.com/bol-van/zapret2), which changes those first packets so that the filter misses the name.

The setup carries the engine files from the official zapret2 release, and Raasta checks each one against a fixed fingerprint.
However Raasta ends, the engine ends too.

### Build from source

With [Rust](https://rustup.rs) installed, on Windows:

```powershell
cargo build --release
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

`scripts\make-windows-setup.ps1` builds the setup and needs [Inno Setup 6](https://jrsoftware.org/isinfo.php).
`scripts\measure-ram.ps1` measures the memory of a running Raasta and its engine.

<details>
<summary>Without Microsoft's build tools (MSVC)</summary>

<br>

The Windows GNU toolchain can't link `windows-sys` 0.61, but you can cross-build and test from WSL (Ubuntu with rustup and
`mingw-w64`; WSL runs the test `.exe` on Windows):

```sh
rustup target add x86_64-pc-windows-gnu
cargo test --target x86_64-pc-windows-gnu -p raasta-engine
```

</details>

### Contribute

Open pull requests against `dev`, with CI passing; `main` changes only by pull request from `dev`. The design is in
[the spec](docs/superpowers/specs/2026-12-13-raasta-tray.md) and [the UI spec](docs/superpowers/specs/ui/UI-SPEC.md), and the
project's rules are in [CLAUDE.md](CLAUDE.md). To report a security problem, see [SECURITY.md](SECURITY.md).

## Licence

[GPL-3.0-or-later](LICENSE). Made with [Slint](https://slint.dev), [zapret2](https://github.com/bol-van/zapret2) by bol-van,
[WinDivert](https://github.com/basil00/WinDivert) by basil00, the method data from
[zapret2-gui](https://github.com/mqclass/zapret2-gui) and kinlay0, the design of [Sluis](https://github.com/rayytor/sluis)'s
site checker, and the app shell of [ThinkVision Control](https://github.com/MrErrorSan/thinkvision-control).
[Full credits](ATTRIBUTION.md)

Not affiliated with Microsoft. Windows is a trademark of Microsoft.
