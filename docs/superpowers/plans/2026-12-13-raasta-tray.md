---
name: Raasta tray app (zapret2, ranked strategies, fallback)
overview: A Rust + Slint tray app built on thinkvision-control's shell. It runs zapret2 (winws2) with the strategy that ranked best on the user's own test sites, falls back down the ranked list when health checks fail, and stays within thinkvision-control's RAM.
todos:
  - id: skeleton
    content: Workspace, crates, release profile, toolchain, licence files; pin the shared types and traits in raasta-core. Blocks everything.
    status: completed
    wave: 1
  - id: ci
    content: .github/workflows/ci.yml from tvc (windows-latest; fmt --check, test, clippy -D warnings, release build with the 12 MB exe check) and .gitattributes. Runs on every push to dev and every PR. Covers A22.
    status: completed
    wave: 1
  - id: engine-files
    content: data/pinned.toml for the zapret2 v1.0.8 archive and its files; download via System32 curl.exe, unpack via System32 tar.exe, SHA-256 check. Settles Q1. Covers A2.
    status: completed
    wave: 2
  - id: catalogue
    content: tools/import_catalogue.py turns zapret2-gui 78bc61e's winws2 strategies into data/strategies.toml, plus the PTCL group; vendor the lists and blobs; catalogue.rs loads, fills placeholders, validates. Settles Q2. Covers A3, A12.
    status: completed
    wave: 2
  - id: scan
    content: "Write the curl prober (outcome mapping, Through on any HTTP code) from the plan's pinned probe mapping, and the ranking runner against the Engine and Prober traits. Covers A6, A7. (Changed 2026-12-13, owner: written from this plan, not ported from Sluis.)"
    status: completed
    wave: 2
  - id: shell
    content: Copy thinkvision-control's app shell (main, tray, instance, efficiency, theme and controls, build.rs, icons) into raasta-app with the monitor code removed; the fixed main window and the resizable Preferences window from specs/ui/UI-SPEC.md, driven by a stub state so every UI-SPEC state can be shown, both freed on close; app scale spike (Q5). Covers A10 (shell part), A15, A17, A18, A20.
    status: completed
    wave: 2
  - id: winws
    content: raasta-engine winws.rs (spawn winws2 on a kill-on-close Job Object, early-exit check, foreign winws/winws2 detection) and sites.rs (write the one site file the mode needs). Covers A1, A4, A9, A13, A14.
    status: completed
    wave: 3
  - id: controller
    content: raasta-app controller wiring the core chain (connect, health check, fallback), ranking with progress and cancel, the site mode and per-mode lists, pin, tray state; maps every chain state to its UI-SPEC row. Covers A1, A4–A8, A10, A13, A14, A16, A19.
    status: completed
    wave: 3
  - id: autostart-installer
    content: Highest-privileges logon task (schtasks), app manifest requireAdministrator, Inno Setup script adapted from ThinkVisionControl.iss, ATTRIBUTION.md, README. Covers A10 (start with Windows), D3, D5. (The manifest is embedded in release builds only, so tests run without admin; changed 2026-12-13.)
    status: completed
    wave: 4
  - id: measure-verify
    content: scripts/measure-ram.ps1; measure thinkvision-control with its window open (Q3); full verification on this PC; RAM against D1. Covers A11 and the verification list.
    status: pending
    wave: 4
  - id: ui-audit
    content: A fresh agent runs specs/ui/AUDIT-PROMPT.md against the release build and writes docs/superpowers/reviews/ui-audit-<date>.md; one fixer applies the findings; the auditor re-checks only the fixed items. Covers A15–A20 and the UI-SPEC.
    status: completed
    wave: 5
  - id: release
    content: scripts/make-windows-setup.ps1 (runs scripts/fetch-engine.ps1 first, which puts the pinned engine files in build/engine for the installer; D9 bundle, 2026-12-14) and .github/workflows/release.yml from tvc (Inno via choco, cargo-about notices, tag = Cargo version check, SHA256SUMS, draft pre-release from docs/releases/<version>.md); CHANGELOG.md; ship 0.0.1 as the test release. Covers A21, A23.
    status: in_progress
    wave: 6
  - id: winget
    content: "0.0.2 only, after 0.0.1 is tested (D10): the D9 decision applied, the .iss checked against A24, PRIVACY.md, the winget manifest validated with winget validate and installed silently in Windows Sandbox, the 0.0.2 submission with wingetcreate new, then the update job in release.yml. Covers A24."
    status: pending
    wave: 7
---

# Plan: Raasta tray app

Spec: [2026-12-13-raasta-tray.md](../specs/2026-12-13-raasta-tray.md). The acceptance
lines (A1–A24) and calls (D0–D10) are there. **The screens are written out in
[specs/ui/UI-SPEC.md](../specs/ui/UI-SPEC.md)** (the approved mock is
[specs/ui/raasta-ui.html](../specs/ui/raasta-ui.html)). This plan is the build contract for
a new session: read the spec, then UI-SPEC, then this.

## Goal

- One-click Connect from the window or the tray, using the best-ranked zapret2 strategy
  for the user's own test sites.
- Ranking on first start and on demand, fallback on failure, and a pinned strategy as
  an option.
- Within D1: in the tray, ≤ 35 MB working set and ≤ 10 MB private for Raasta itself.

## Sources to copy from (read before building)

| From | What | Licence |
|---|---|---|
| `../thinkvision-control` (your repo, `MrErrorSan/thinkvision-control`, commit `88986b1`) | **The app shell.** `Cargo.toml` (workspace deps, Slint 1.18.1 features, release profile), `rust-toolchain.toml` · `crates/tvc-app/build.rs` (icon and version resource) · `src/main.rs` (start-up, event loop) · `ui/background.slint` (`Tray` inherits `SystemTrayIcon`) · `src/tray.rs` (tray image and status badge) · `ui/theme.slint`, `ui/controls.slint` (Fluent tokens, cards, rows, tabs, dialog) · `src/platform/instance.rs` (single instance: mutex and pipe) · `src/platform/efficiency.rs` (EcoQoS and low memory priority while hidden) · `controller.rs` `show_window` / `on_window_closed` (**drop the window on close**: the main reason it idles at 30 MB) · `crates/tvc-core/src/crash.rs` pattern (marker files) · `packaging/windows/ThinkVisionControl.iss` | GPL-2.0-or-later (yours), used in a GPL-3.0-or-later project |
| `upstream/sluis` (`424218a`) | `crates/scan/src/probe.rs` (curl prober, outcome mapping, DoH) and the ranking rules in `crates/scan/src/engine.rs` (`diagnose_all`, `rank`, the pass rule) and their tests | GPL-3.0+ |
| zapret2-gui (`mqclass/zapret2-gui`, `78bc61e` = v1.6.0) | **Data only, no code:** the winws2 strategy arguments (`src-tauri/src/engine/imported_strategies.rs`, `supervisor.rs` `build_lua_preset_args`), the `.bat` sources in `strategies/imported/kinlay0/`, `lists/*.txt`, and the fake-payload blobs the kept strategies reference | MIT (kinlay0 MIT, bol-van MIT) |
| zapret2 (`bol-van/zapret2`, release v1.0.8) | Downloaded at setup, not vendored: `binaries/windows-x86_64/{winws2.exe, WinDivert.dll, WinDivert64.sys, cygwin1.dll?}`, `lua/*.lua` | MIT; WinDivert LGPL-3/GPL-2 |

Not copied: any zapret2-gui code (Tauri), duckysmacky/zapret-gui, or Flowseal's v1
presets (D0).

## Target Files

- [Cargo.toml](../../../Cargo.toml): workspace (`crates/*`), `[workspace.package]
  version = "0.0.1"` (the one version, A21), GPL-3.0-or-later, Slint
  1.18.1 with tvc's feature set, tvc's release profile (`opt-level = "z"`, LTO, strip,
  `panic = "abort"`). `rust-toolchain.toml` from tvc.
- `crates/raasta-core/src/lib.rs`: shared types and traits (pinned below).
- `crates/raasta-core/src/config.rs`: `config.toml` load and save, with defaults (A4).
- `crates/raasta-core/src/state.rs`: `state.toml` ranking results (A8).
- `crates/raasta-core/src/catalogue.rs`: load `strategies.toml`, fill placeholders, reject
  unknown placeholders or missing files (A3).
- `crates/raasta-core/src/rank.rs`: pass rule and rank key, pure (A7).
- `crates/raasta-core/src/chain.rs`: connection state machine and fallback walk, pure,
  driven by events (A1, A5, A6).
- `crates/raasta-scan/src/probe.rs`: Sluis port. `Curl` prober and `Outcome` mapping (A7).
- `crates/raasta-scan/src/runner.rs`: the ranking loop over `&dyn Engine` and `&dyn Prober`,
  with progress callback, cancel flag and save after each strategy (A7).
- `crates/raasta-engine/src/download.rs`: curl download, tar unpack, SHA-256 check against
  `pinned.toml` (A2).
- `crates/raasta-engine/src/winws.rs`: implements `Engine` for winws2. Job Object with
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, 1 s early-exit check, foreign-process scan (A1,
  A9, A13).
- `crates/raasta-engine/src/sites.rs`: one file, depending on `mode` (A14).
  - `only`: writes `list-general-user.txt` from `sites_only` plus every test site whose last
    baseline was Blocked.
  - `all_except`: writes `list-exclude-user.txt` from `sites_except`.
  - One domain per line, written atomically (a temp file, then a rename).
  - `winws.rs` adds the matching argument to every profile when it fills the
    placeholders: `--hostlist={lists}/list-general-user.txt` for `only`, or
    `--hostlist-exclude={lists}/list-exclude-user.txt` for `all_except`.
- `crates/raasta-core/src/domains.rs`: normalize a typed domain (lowercase, strip the
  scheme, path and port, IDN to punycode) and the "in both lists" rule (A4, A14).
- `crates/raasta-engine/src/autostart.rs`: `schtasks /Create /XML` and `/Delete` (A10, D3).
  - *Changed 2026-12-13:* the task is a logon trigger with HighestAvailable, no time limit,
    runs on battery, and normal priority. schtasks' own `/SC ONLOGON` defaults stop the task
    after 72 hours, block it on battery, and run it below normal priority.
  - The XML is written to the data folder, not `%TEMP%`.
- `crates/raasta-engine/src/lib.rs` `secure_data_dir` (added 2026-12-13): at every start,
  `%ProgramData%\Raasta` is made admin-only for writing (owner Administrators; Users read),
  with nothing inherited. By default ProgramData lets any user create files in it, which
  would let a normal program plant arguments for the elevated app.
  Changed 2026-12-14: the grants go on the folder alone, as inheritable entries, and
  everything inside is reset to inherit them. Granting with `/T` left every file with an
  empty access list, so the second start couldn't read `state.toml` and fell back to
  setup (found in the 0.0.1 install test). Guarded by
  `data_dir_stays_readable_across_starts`.
- `crates/raasta-app/`: `build.rs`, `src/main.rs`, `src/controller.rs`, `src/tray.rs`,
  `src/platform/{instance,efficiency}.rs`, `ui/main.slint` (the fixed main window: giant
  button, state, line, message slot), `ui/prefs.slint` (Preferences: Method, Sites,
  General cards), `ui/{background,theme,controls}.slint` (from tvc), and `assets/`
  (`raasta-logo.svg` and tray PNGs from `specs/brand/`). The manifest asks for
  administrator.
- `data/strategies.toml`, `data/pinned.toml`, `data/lists/*.txt`, `data/blobs/*.bin`:
  embedded with `include_bytes!` and written to `%ProgramData%\Raasta\engine\` on
  setup.
- `tools/import_catalogue.py`: one-time, re-runnable import from a zapret2-gui checkout
  (`python -I tools/import_catalogue.py <zapret2-gui dir> > data/strategies.toml`).
- `scripts/measure-ram.ps1`: generalized from the measurement script used on zapret2-gui
  (a process plus its children, working set and private, at set times).
- `packaging/windows/Raasta.iss`: adapted from `ThinkVisionControl.iss`. It carries the
  engine files from `build/engine/` into `%ProgramData%\Raasta\engine\` (D9, 2026-12-14).
- `scripts/fetch-engine.ps1`: downloads the archive `data/pinned.toml` names, checks it
  and every file against the pinned SHA-256, and lays the files out in `build/engine/`.
- `ATTRIBUTION.md`, `README.md`.

## Pinned contracts (land in `skeleton`, before wave 2)

```rust
// raasta-core/src/lib.rs
pub struct Strategy { pub id: String, pub name: String, pub group: String,
                      pub engine: EngineKind, pub args: Vec<String> }   // args already filled
pub enum EngineKind { Winws2 }                                           // D0; v1 can be added later
pub enum Outcome { Through { code: u16, tls_ms: u32 },                   // any HTTP response
                   Blocked { curl_exit: i32 },                           // TCP connected, then cut
                   DnsSpoofed, Unreachable }
pub trait Prober: Sync { fn probe(&self, site: &str) -> Outcome; }
pub trait Engine { fn start(&mut self, s: &Strategy) -> Result<(), EngineError>;  // Err if it exits within 1 s
                   fn stop(&mut self); fn foreign(&self) -> Vec<(String, u32)>;   // other winws/winws2: name, PID
                   fn end_foreign(&self) -> Result<(), EngineError>; }             // "Stop it for me" (A13)
pub struct RankResult { pub id: String, pub ranked_at: String, pub through: u32, pub total: u32,
                        pub failed_sites: Vec<String>, pub median_tls_ms: u32, pub pass: bool, pub valid: bool }
```

- **`strategies.toml`:** `[[strategy]]` with `id`, `name`, `group` ("kinlay0" | "zapret2"
  | "PTCL"), `engine = "winws2"` and `args = [...]`. Placeholders are `{bin}`, `{lists}`,
  `{lua}`, `{blobs}`, `{game_tcp}` (default `1024-65535`) and `{game_udp}` (same). Anything
  else in braces is a load error. Each `@file` and `=file` path after filling must exist.
- **PTCL entries (A12)** share one base: `--wf-tcp-out=80,443 --wf-tcp-in=80,443
  --wf-tcp-empty=0 --lua-init=@{lua}/zapret-lib.lua --lua-init=@{lua}/zapret-antidpi.lua
  --filter-tcp=80,443 --payload=tls_client_hello`, followed by one of the five
  `--lua-desync=` methods from the spec. The site filter is added at launch (A14).
- **One honest site filter (A14):** the import **removes** every `--hostlist=`,
  `--hostlist-exclude=`, `--ipset=`, `--ipset-exclude=` and `--hostlist-domains=` from
  every profile (each `--new` block). At launch, `winws.rs` adds the mode's one argument
  to each profile. A catalogue test checks that no shipped strategy still carries a list
  or ipset argument, so the mode can't be bypassed by one strategy. The PTCL base drops
  its hostlist arguments in the same way.
- **`config.toml`:** `test_sites` (default `www.deviantart.com`, `x.com`,
  `www.youtube.com`, `discord.com`), `mode = "all_except"` (or `"only"`), and one list per mode: `sites_except`
  and `sites_only` (both empty by default). Then `fallback = true`, `check_minutes = 5`, `pinned` (optional id),
  `start_with_windows = false`, `was_connected = false`, `ui_scale = 1.0` (one of 0.9,
  1.0, 1.1, 1.25, 1.5; A20). Slint applies it as the window scale factor, multiplied by
  the Windows DPI factor. Whether the factor can change while the window is open, or
  only when it's next created, is to be checked in the `shell` task (see Q5).
- **`state.toml`:** `[[result]]` per `RankResult`, plus `last_rank` (ISO date) and
  `[baseline]` (each test site mapped to `blocked` or `open`, from the last check made
  with no bypass running). An absent
  file means "never ranked", which triggers the first-start ranking.
- **Probe mapping (Sluis port, changed for 403):** run System32 `curl.exe -s -o NUL -m 6
  -A <browser UA> -w "%{http_code} %{time_connect} %{time_appconnect}"`. Exit 0 with any
  code means **Through**. A non-zero exit after `time_connect > 0` means **Blocked**. No
  TCP connection means **Unreachable**. A DoH answer that differs from the system answer
  means **DnsSpoofed**.
- **Rank key:** `(pass desc, through/total desc, median_tls_ms asc, catalogue index
  asc)`. Invalid strategies (early exit) go last and are never chosen.
- **Fallback walk:** on failure, try ranked passing strategies after the current one in
  order, then wrap to the ones before it, skipping the current one and invalid ones.
  Keep the first where every test site gets Through in one round. If none: `Trouble`,
  with the last method kept running. A method that fails a health check is marked
  `demoted` in memory and sorts after the passing ones until the next ranking (A5).
- **Health round:** probe the blocked test sites plus, in `only` mode, the listed sites. Only test
  sites count toward failure. If every probe is `Unreachable`, report `NoInternet`: no
  fallback, nothing demoted (A6). With no test sites, health checks pause and Connect
  still uses the last ranking (A7).
- **UI words:** "method" in all Slint strings, `strategy` in code and files (A18).

## Implementation steps

1. **skeleton:** create the workspace and the four crates, copy tvc's profile and
   toolchain, add `LICENSE` (GPL-3.0) and the contract types above. `cargo build` must
   pass with empty modules.
2. **engine-files:** fetch the zapret2 v1.0.8 zip (sha256
   `f2b84934a72536ec0ab4fdf71881a7d596ba67aef3f241dc8c9bc6260e534dd2`), record SHA-256s
   of the files used. Known: `winws2.exe` `9118b6b6…`, `WinDivert.dll` `16abd6a0…`,
   `WinDivert64.sys` `8da08533…`. Find out whether `winws2.exe` needs `cygwin1.dll`
   (run `winws2 --version` from the unpacked folder). Write `download.rs`.
3. **catalogue:** write `import_catalogue.py` against zapret2-gui `78bc61e`. Keep only
   strategies whose binary is `winws2`. Rewrite absolute paths to placeholders. Copy the
   lists and every blob the kept strategies reference into `data/`. Add the PTCL group.
   Write `catalogue.rs`, with a test that the shipped catalogue loads with zero rejects.
4. **scan:** port `probe.rs` and its mapping tests, then write `runner.rs`: for each
   strategy, check `foreign()` (abort if any), `start`, wait 2 s, probe every test site
   twice (parallel threads, one per probe), `stop`, call
   `rank::result`, save, then report progress. Honour the cancel flag between
   strategies. At the end, restart the previous strategy if one was connected.
   Before the first strategy, run the **baseline** with no bypass running (one probe
   per test site) and save it. If every test site is Through, report `NoBypassNeeded`
   and skip ranking (A16). An empty test-site list returns `NoTestSites` at once
   (A7).
5. **shell:** copy the tvc files listed above into `raasta-app`, delete the monitor, DDC,
   hotkey, OSD and CLI parts, rename identifiers (mutex
   `Raasta.Instance.<SID>`, pipe `Raasta.Commands.{user}.{session}`). Build the two
   windows **exactly as [UI-SPEC](../specs/ui/UI-SPEC.md) writes them**, with tvc's
   tokens and controls.
   - **Main window:** fixed size by setting min = preferred = max width and height. With
     `resizable` false, winit disables maximize. The compact size applies when the work
     area is short.
   - **Preferences:** a second `Window` with min 420×400 and max 1000×900.
   - **Text:** every user-visible string comes from UI-SPEC word for word. A
     `UiState` enum mirrors the UI-SPEC state table, plus a debug-only state switcher
     (`--ui-state <name>`), so the audit can reach every state without a real failure.
   - Keep `on_window_closed` dropping the window, and `efficiency::set_window_visible`,
     for both windows.
   - Run the Q5 scale spike here.
6. **winws:** `winws.rs` creates the Job Object once at start-up and assigns each
   spawned `winws2` to it. Foreign detection enumerates processes named `winws.exe` or
   `winws2.exe` whose PID isn't one of ours. `sites.rs` writes the user list before
   every start.
7. **controller:** drive `chain.rs` from the UI thread with `slint::Timer`. Run probes
   and ranking on worker threads that post back with `invoke_from_event_loop` (tvc's
   pattern). Run the first-start ranking right after setup.
   - Map each chain state to its UI-SPEC row: the state text, line, button, message,
     and tray badge and tooltip.
   - **Find the best method** shows progress and Cancel, and returns to the prior
     On or Off.
   - Pinning sets `config.pinned` and turns `fallback` off until unpinned.
   - The tray menu offers Connect/Disconnect, Open Raasta and Quit, and the badge
     follows UI-SPEC (tvc's `tray.rs`).
   - Health checks run on their own timer only.
   - Speed colours follow A19, and the site lists follow A14 (one list per mode).
8. **autostart-installer:** `autostart.rs` (schtasks), the manifest (`requireAdministrator`
   through `winresource`), the `.iss` adapted (no service, plus the uninstall step:
   delete the task, stop engines, remove `%ProgramData%\Raasta` on request),
   `ATTRIBUTION.md` (Sluis, zapret2, WinDivert, zapret2-gui, kinlay0) and `README.md`.
9. **measure-verify:** `measure-ram.ps1`; measure tvc with its window open (Q3, record
   it in the spec's log); then the verification below.
10. **ui-audit:** a fresh agent (not one that built the UI) gets
    [AUDIT-PROMPT.md](../specs/ui/AUDIT-PROMPT.md) unedited, and runs the release build
    with `--ui-state` for each state. One fixer applies its findings, then the same
    auditor re-checks only those items. The owner sees the UI only after this.
11. **release (0.0.1):** copy tvc's `scripts/make-windows-setup.ps1` (reads
    `[workspace.package] version`, runs `scripts/fetch-engine.ps1`, then ISCC, writes
    `build/Raasta-Setup-<version>.exe`)
    and `.github/workflows/release.yml`. The release workflow has two jobs:
    - Windows: install Inno with choco, run cargo-about 0.9.3 for
      `THIRD-PARTY-NOTICES.txt`, build the setup, and upload it.
    - Release: check that the tag equals the Cargo version, write `SHA256SUMS.txt`, and
      run `gh release create --draft --prerelease --verify-tag` with
      `--notes-file docs/releases/<version>.md`.

    Merge `dev` into `main` by PR, tag `v0.0.1` on `main`, and the owner publishes the
    draft. 0.0.1 is the test release: the owner installs it and tries it. Nothing for
    winget is required yet (D10).
12. **winget (0.0.2):** only once 0.0.1 has been tried.
    - Apply the owner's D9 decision.
    - Check the `.iss` against A24: AppId GUID, `CloseApplications=force`, publisher and
      ARP name.
    - Add `PRIVACY.md`: no telemetry; only the test sites and GitHub are contacted.
    - Write the manifest with `wingetcreate new <installer url>`. Run
      `winget validate`, then a silent install and uninstall in Windows Sandbox.
    - Release 0.0.2 and submit it.
    - Then add a `winget` job to `release.yml`, run when a release is published:
      `wingetcreate update MrErrorSan.Raasta --version $v --urls <url> --submit
      --token ${{ secrets.WINGET_TOKEN }}`.

## Execution

Wave 1: `skeleton` pins the contracts; `ci` runs beside it (it writes only `.github/`
and `.gitattributes`). Waves 6 and 7 (`release`, `winget`) run inline, in order, and
`winget` waits until the owner has tried 0.0.1. Wave 2 runs in parallel, one agent
per task, because the write sets are disjoint:

| Task | Writes |
|---|---|
| `engine-files` | `raasta-engine/download.rs`, `data/pinned.toml` |
| `catalogue` | `raasta-core/catalogue.rs`, `data/strategies.toml`, `data/lists`, `data/blobs`, `tools/` |
| `scan` | `raasta-scan/*`, `raasta-core/rank.rs` |
| `shell` | `raasta-app/*` |

Wave 3 (`winws`, then `controller`) runs inline: the controller consumes `winws` and
every wave-2 piece. `domains.rs` lands in `skeleton`: it's a pure helper used by the
`catalogue` tests and the controller. Waves 4 and 5 run inline (wave 5 is the independent UI audit). Spec check after each wave, as
Anvil describes.

## Tests

- **keep** `catalogue`: the shipped `strategies.toml` loads with zero rejects. Every
  filled `@`/`=` path exists in the setup folder layout. An unknown placeholder is
  rejected (A3, Q2; breaks: a strategy that crashes `winws2`). Writer: `catalogue`.
- **keep** `catalogue`: the PTCL group has exactly the five spec methods (A12).
- **keep** `catalogue`: no profile of any shipped strategy carries a hostlist, ipset or
  hostlist-domains argument. With `winws.rs` filling, each profile gets exactly the
  mode's one argument (A14; breaks: an ipset strategy touches sites outside "Only these
  sites", or ignores a "leave alone" site).
- **keep** `domains`: `https://WWW.DeviantArt.com/path:443` normalizes to
  `www.deviantart.com`. A domain already in the other list is reported as a conflict.
  Invalid input is rejected (A4, A14).
- **keep** `probe`: curl mapping. Exit 0 with 200 or 403 is Through. Exit 35 after
  connect is Blocked. No connect is Unreachable. DoH mismatch is DnsSpoofed (A7; breaks:
  DeviantArt's 403 counted as blocked, which happened in the 2026-12-13 scan). Ported
  from Sluis plus the 403 case.
- **keep** `rank`: passes only when every test site gets Through in every round,
  including sites whose baseline was open. Ordering follows the rank key. Invalid strategies go
  last (A7).
- **keep** `runner` with a fake engine and prober: cancel stops between strategies,
  results are saved after each one, a foreign process aborts, and the previous strategy
  is restored at the end (A7, A13).
- **keep** `chain`: all probes Unreachable gives NoInternet with no switch; a failing
  listed (non-test) site never triggers fallback; a failed method sorts after passing ones until
  the next ranking (A5, A6).
- **keep** `chain`: one miss doesn't fail, two in a row do. The walk lands on the first
  passing strategy after the current one and wraps. Fallback off goes to Trouble with no
  change. All failing gives Trouble plus the re-rank offer. A pinned strategy is never
  auto-replaced (A5, A6, A8).
- **keep** `download`: a hash mismatch refuses and leaves nothing half-installed (A2).
- **keep** `config`/`state`: defaults round-trip (the four default test sites,
  `mode = all_except`, both site lists empty), and an absent `state.toml` means never ranked.
- **keep** `runner`: an all-open baseline gives `NoBypassNeeded` and runs no strategy,
  and an empty test-site list gives `NoTestSites` (A7, A16).
- **keep** `sites`:
  - `only` writes `sites` plus the blocked test sites;
  - `all_except` writes `sites` to the exclude file;
  - a test site is refused in `all_except` (A4, A14).
- Not tested: Slint layout, tray wiring, Job Object and schtasks calls. Covered by the
  verification run.

## Commit points

All work happens on **`dev`** (D7), with one commit after each wave once its spec check
is clear. Push `dev` freely, since CI runs on it. `main` changes only by a PR from
`dev` at a release (0.0.1, then 0.0.2), and the tag goes on `main` after the merge.
Never commit straight to `main`. **No Claude co-author trailer** (user's global rule).

## Verification

`cargo test`, `cargo clippy --workspace -- -D warnings`, `cargo build --release`. Then,
on this PC, with zapret2-gui quit and **its engine ended**
(`zapret2-svc.exe`, `winws.exe`):

1. First run: setup downloads and verifies, then the first-start ranking runs with
   progress. The ranked list shows at least one PTCL entry passing.
2. Connect, and confirm DeviantArt and an artwork image open in Edge. A download through
   FDM works.
3. With zapret2-gui running, Connect refuses and names its process. "Stop it for me"
   ends it after a confirmation, then connects (A13).
4. Pin a strategy that fails, Disconnect and Connect: Trouble. Unpin and put a failing
   strategy first: fallback switches and the tray names the new one.
5. In "All sites except these", add `www.deviantart.com` to the list. It's refused while
   it's a test site, so remove it from Test sites first. Then it stops opening while
   connected. Remove it from the list and it opens again, with no reconnect by hand.
   Switch to "Only these sites": a site not in the list (and not a blocked test site)
   is left untouched (A14).
6. Add a test site, then Find the best method and Cancel halfway: partial results are kept and the
   previous strategy is reconnected.
7. Quit, then end Raasta in Task Manager while connected: `tasklist` shows no
   `winws2` either way (A9).
8. Launch twice: the second launch focuses the first window (A10). The site list opens collapsed, and the main
   window can't be maximized or resized (A15, A17).
8b. Set the test sites to two that open without Raasta, then Find the best method: "No bypass
   needed" shows, and "Turn on anyway" connects (A16). Remove every test site: Find the best
   method is disabled, and Connect still works on the last ranking (A7).
9. Start with Windows: reboot, and confirm it's in the tray, connected, with no UAC
   prompt.
10. RAM (`scripts/measure-ram.ps1 raasta`): connected in the tray after 80 s, with the
   main window open, and with Preferences open, against D1. List the engine separately.
   Write the numbers into the spec's decision log.
11. **UI against the mock:** for every UI-SPEC state (`--ui-state <name>`), take a
    screenshot of the main window, and of Preferences at its minimum and at 1000×900.
    Check light and dark, the blue and salmon Windows accents, and 1× and 1.25× scale.
    Put them side by side with `specs/ui/raasta-ui.html` in the same state. Save them in
    `docs/superpowers/reviews/screens/`.
12. **UI audit** (task `ui-audit`): no blocker or major finding is left open.
13. **CI:** the latest `dev` run is green on GitHub (`gh run list --branch dev`).
14. **0.0.1:** pushing tag `v0.0.1` makes a draft pre-release holding
    `Raasta-Setup-0.0.1.exe` and `SHA256SUMS.txt`. The setup installs and uninstalls,
    and Add/Remove Programs shows "Raasta", version 0.0.1, by MrErrorSan. Offline after
    install, the first start shows the driver notice, skips the download and goes to
    Finding the best method (D9, A2). Then the second start (added 2026-12-14): end
    Raasta and open it again. It opens ready (Connect, no driver notice), keeps its
    ranking, and every file in `%ProgramData%\Raasta` is readable. Quit from the tray
    leaves no `winws2` running and no WinDivert service (`sc query WinDivert`, A9). Run the
    setup again while connected: it succeeds (no rollback), and Raasta reopens ready. (Changed
    2026-12-13: the name stays "Raasta" to match winget's PackageName, per A24.)
15. **0.0.2 (winget):** `winget validate` passes. In Windows Sandbox,
    `winget install --manifest <dir>` installs silently, the app runs, and `winget
    uninstall` removes it.

Report each acceptance line as done, not done, or changed, with its evidence.

## Open questions

- **Q5 (A20): settled 2026-12-13 by the spike: the guaranteed path.** On the live path, the
  software renderer panics, because its buffer doesn't follow the new size (`lib.rs:591`).
  Apply saves `ui_scale`, drops the open windows, sets `SLINT_SCALE_FACTOR` = DPI × scale
  and recreates them. The engine keeps running. Original findings from the Slint 1.18.1
  source:
  - The winit backend reads `SLINT_SCALE_FACTOR` **each time a window is created**
    (`i-slint-backend-winit-1.18.1/winitwindowadapter.rs:602`). The value is absolute:
    it replaces the monitor DPI instead of multiplying it.
  - **The guaranteed path:** compute `monitor_dpi_scale × ui_scale` (from
    `GetDpiForMonitor`), set `SLINT_SCALE_FACTOR` on the UI thread, then drop and
    recreate the window. tvc's close-drops-the-window pattern already does the
    recreating. There's no app restart, which would mean a UAC prompt.
    - The cost: while the override is set, winit's per-monitor DPI changes are ignored
      (`:1544`). Handle `WM_DPICHANGED`, or recompute the factor when the window
      reopens.
  - **The live path, to try first:** `Window::dispatch_event(WindowEvent::ScaleFactorChanged
    { scale_factor })` updates an open window's factor (`i-slint-core-1.18.1/api.rs:741`).
    Follow it with `window.set_size(LogicalSize)` for the new fixed size. Untested:
    the risk is winit resetting it on the next DPI event.
  - **A 30-minute spike in the `shell` task picks one.** The UI already has Apply
    (spec A20), so either path fits.

- **D9 (owner, before 0.0.2):** bundle the pinned zapret2 files in the installer, or
  keep the first-run download (winget policy 1.2.1). 0.0.1 keeps the download (A2).
- ~~Q1~~ settled 2026-12-13: `cygwin1.dll` is needed and pinned.
- ~~Q2~~ settled 2026-12-13: explicit `--blob=` arguments (see spec A3).
- **Q3** tvc's window-open RAM, answered in `measure-verify`.
- **Q4** ranking time, answered at the first real ranking. If it takes much over 8
  minutes, add "quick re-rank" (top 10 plus PTCL).
- **The elevated single-instance pipe:** a second launch also asks for UAC because of the
  manifest, before it can forward to the first copy. Acceptable for v1. If it annoys,
  add a small non-elevated launcher (tvc's `tvc-launch` pattern).
