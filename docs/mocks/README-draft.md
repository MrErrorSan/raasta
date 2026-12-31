<!-- DRAFT for README.md, 30 Dec 2026. Written for 0.0.2, as in the working tree. Before it replaces README.md:
     - publish 0.0.2, or keep the "test release" note under Install as it is;
     - replace the 2 window pictures, which come from the approved UI mock, with real screenshots of 0.0.2 in docs/screenshots/;
     - add the website link under the tagline once there is one.
     Links that start with / work on GitHub from any folder. -->

<p align="center"><img src="/docs/superpowers/specs/brand/raasta-logo.svg" width="96" alt="Raasta logo: a white winding road on a crimson tile"></p>

<h1 align="center">Raasta</h1>

<p align="center">
  <b>Open sites your ISP blocks by name, without a VPN.</b><br>
  A free Windows app with one Connect button, on your own connection.<br>
  Raasta (راستہ) is Urdu for "the way through".
</p>

<p align="center">
  <img src="/docs/mocks/site/assets/app/main-off-light.webp" width="300" alt="Raasta's window when it's off: one big round Connect button, with Best method, Test sites and Preferences under it">
  <img src="/docs/mocks/site/assets/app/main-connected-light.webp" width="300" alt="Raasta's window when it's on: the round button is crimson and the state says Connected">
</p>

You open a site and the browser says **"This site can't be reached. The connection was reset."** The site is up. Your internet
provider read its name at the start of the connection and cut it.

Raasta changes how the start of the connection looks, so the filter misses the name and the site opens.

## Before you install

- **It isn't a VPN.** Your IP address stays the same, and your provider can still see which sites you visit.
- **It opens sites that are blocked by name.** A site blocked by its address, or by a false address (a DNS block), stays blocked.
  Raasta tells you which one it is.
- **It needs administrator rights,** every time it runs. Windows asks when you open it.
- **It uses a network driver,** [WinDivert](https://github.com/basil00/WinDivert), to change how your connection starts. Raasta
  tells you before it first loads it. Some antivirus apps warn about this driver or remove it.
- **It's in development.** It has been tried on a real PC, on one line in Pakistan that blocks a site by name. Other providers may block differently.

## Install

You need 64-bit Windows 10 (version 1809 or later) or Windows 11.

1. Download `Raasta-Setup-<version>.exe` from the [Releases page](https://github.com/MrErrorSan/raasta/releases).
2. Run it. It isn't code-signed yet, so if Windows shows "Windows protected your PC", choose **More info**, then **Run anyway**.
3. Open Raasta. It explains the driver first: press **Continue**. It then looks for a method that opens your test sites, and
   connects.

> **0.0.1 is a test release.** Its window looks older than the pictures here, and its first setup takes 5 to 8 minutes, because it
> tries every method. It can't update itself, so run the setup of the next version over it. From 0.0.2, Raasta updates itself.

To remove it, uninstall Raasta in **Settings > Apps**. It stops Raasta, removes its engine and "Start with Windows", and asks
whether to delete your settings.

## Use it

Press **Connect**. Raasta sits in the tray, next to the clock, and its icon shows whether your test sites open.

- **It finds a working method by itself.** There are 33. The first start keeps the first one that opens every test site. **Best
  method** tries them all and picks the fastest, in about 5 to 10 minutes.
- **It switches by itself.** It checks your test sites every hour, or as often as you choose, and moves to another method if the
  current one stops working.
- **You choose the sites.** It works on all sites except the ones you list, or only on the ones you list.
- **It starts with Windows** if you want, without asking for permission at sign-in.
- **It's small.** It aims for about 30 MB of memory in the tray, plus a small engine beside it.
- **Quit it and it's gone.** If you quit Raasta, or it crashes, your connection goes direct, as before.

## Questions

**What does it send about me?**
Nothing. It opens your test sites to see whether they load. Once a week it asks GitHub whether there is a new version, and you
can turn that off in **Preferences > General**.

**How do updates work?**
Raasta downloads a new version quietly and installs it the next time it starts. If that version doesn't start, the old one comes
back with your settings.

**A site still doesn't open. Why?**
Add it under **Test sites** and look at what it says:

| It says | What it means |
|---|---|
| Connection cut | It's blocked by name. Press **Best method**: another one may open it |
| DNS block | Your provider gives a false address for the site. No method can fix this |
| No connection | The site is down, or its address is blocked. No method can fix this |

**My antivirus removed a file.**
Raasta says which one. Restore it from quarantine, then press **Retry**.

**A normal site broke while Raasta is on.**
Add it to **Leave these alone** in **Preferences > Sites**.

**"Another bypass app is running"?**
Raasta can't run beside another zapret app, such as zapret2-gui. It offers to stop it for you.

**Am I allowed to use it?**
That depends on the rules where you live and your provider's terms.

## How it works

When your browser opens a secure site, it sends the site's name unencrypted first (this is called SNI). Some providers run
filters that read it (deep packet inspection, or DPI) and cut the connection. Raasta runs
[zapret2](https://github.com/bol-van/zapret2), which changes those first packets so that the filter misses the name. After
that, your traffic goes as usual.

The setup carries the engine files from the official zapret2 release, so it works offline. Raasta checks every file against a fixed
fingerprint before using it. The engine is tied to Raasta: however Raasta ends, the engine ends too.

## For developers

<details>
<summary>Build from source</summary>

You need Windows and Rust 1.100 (pinned in `rust-toolchain.toml`; rustup picks it up). CI builds on `windows-latest` with the MSVC
toolchain.

```sh
cargo build --release
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The installer needs [Inno Setup 6](https://jrsoftware.org/isinfo.php). `scripts/make-windows-setup.ps1` builds it from
[`packaging/windows/Raasta.iss`](/packaging/windows/Raasta.iss), with the version from `Cargo.toml`.

`./scripts/measure-ram.ps1` measures the memory of a running Raasta and its engine. Add `-Exe target\release\raasta.exe` to start
one.

**Without MSVC:** the Windows GNU toolchain can't link `windows-sys` 0.61, but you can cross-build and test from WSL (Ubuntu with
rustup and `mingw-w64`; WSL runs the test `.exe` on Windows):

```sh
rustup target add x86_64-pc-windows-gnu
cargo test --target x86_64-pc-windows-gnu -p raasta-engine
```

</details>

Development happens on `dev`; `main` holds released code only. Open pull requests against `dev`, with CI passing. The design is in
[the spec](/docs/superpowers/specs/2026-12-13-raasta-tray.md) and [the UI spec](/docs/superpowers/specs/ui/UI-SPEC.md), and the
project's rules are in [CLAUDE.md](/CLAUDE.md). To report a security problem, see [SECURITY.md](/SECURITY.md).

## Credits

Raasta stands on other people's work: [zapret2](https://github.com/bol-van/zapret2) by bol-van,
[WinDivert](https://github.com/basil00/WinDivert) by basil00, the method data from
[zapret2-gui](https://github.com/mqclass/zapret2-gui) and kinlay0, the design of [Sluis](https://github.com/rayytor/sluis)'s site
checker and ranking, and the app shell of [thinkvision-control](https://github.com/MrErrorSan/thinkvision-control). Who made what,
and under which licence, is in [ATTRIBUTION.md](/ATTRIBUTION.md).

[GPL-3.0-or-later](/LICENSE). Not affiliated with Microsoft.
