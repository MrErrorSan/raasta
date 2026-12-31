# Raasta: a light tray app for zapret that ranks strategies on your own sites and falls back on its own

**Path:** Spec first, built in a new session from the plan
([2026-12-13-raasta-tray.md](../plans/2026-12-13-raasta-tray.md)).
**Status:** approved 2026-12-13, with the user's changes: copy zapret2-gui's strategy
catalogue, add a PTCL profile from our scan, rank on first start and on demand, test
sites set by the user, and RAM as the top constraint.
**Mode:** new build.
What **stays** from Sluis (`upstream/sluis`, commit `424218a`, GPL-3.0+): the site
checker (`crates/scan/src/probe.rs`: curl prober, result mapping, encrypted DNS check)
and the ranking logic in `crates/scan/src/engine.rs` (diagnose, "every blocked site,
every round, nothing broken", rank). The app shell comes from thinkvision-control (your
repo): tray, single instance, efficiency mode, theme and controls, window dropped on
close, installer. From zapret2-gui only **data** is taken (strategy arguments, lists,
blobs), no code. Everything else is built as described here.

## Why build it

zapret2-gui (mqclass, v1.6.0) works on PTCL and has most of the features, but
(from the owner's research notes, kept locally and not in the repo):

- **RAM:** 409 MB working set and 280 MB private sitting idle in the tray, and about
  677 MB with the bypass on. Many Pakistani PCs can't spare half a GB.
- **Auto-pick tests only YouTube and Discord,** never the user's own sites.
- **Closing the GUI** from Task Manager leaves the engine running with no way to stop
  it. A second launch starts a second copy.

Raasta keeps its strategies and fixes those three.

## Calls (decided)

| # | Call | Decision | Alternative not taken |
|---|---|---|---|
| D0 | Engine | **zapret2 only: `winws2.exe`** (user, 2026-12-13). The catalogue holds zapret2-gui's zapret2 strategies (the kinlay0 set, which is Flowseal's presets rewritten for zapret2, plus the zapret2 Lua presets) and the PTCL group. zapret2-gui's 5 Flowseal presets run on zapret v1 `winws.exe` and are **left out**, including "Flowseal ALT", which opened DeviantArt here. Each catalogue entry still carries `engine = "winws2"`, so v1 can be added back if ranking ever finds nothing that works | Shipping `winws.exe` too, for the exact Flowseal presets (a second download and its own DLL) |
| D1 | RAM budget | In the tray **≤ 35 MB working set and ≤ 10 MB private** for Raasta itself. With the window open, no more than thinkvision-control with its window open, plus 10%. `.exe` ≤ 12 MB. No WebView or browser engine. The engine is counted separately (`winws` measured at 12.7 MB) | — |
| D2 | Toolkit | Rust + Slint 1.18.1, software renderer, Slint's own tray: thinkvision-control's setup and release profile | Tauri (WebView2 is where zapret2-gui's RAM goes) |
| D3 | Admin rights | The whole app runs elevated (manifest). "Start with Windows" uses a highest-privileges Task Scheduler logon task, so there's no UAC prompt at logon | A SYSTEM helper service plus a named pipe (two processes, more code) |
| D4 | Editing | Sites are edited in the app. Strategies and settings live in TOML. Advanced → "Open config folder" | An in-app strategy editor |
| D5 | Licence | GPL-3.0-or-later (Sluis port). Copied strategy data and fake-payload blobs from zapret2-gui, Flowseal and kinlay0 are MIT, kept with attribution in `ATTRIBUTION.md` | — |
| D6 | Engine lifetime | Engines are children on a Job Object with kill-on-close, so ending Raasta in any way (Quit, crash, Task Manager) ends the engine and traffic goes direct | A detached service (zapret2-gui's behaviour, the cause of the Task Manager bug) |
| D7 | Branches | **`main` holds released code only; all development happens on `dev`** (owner, 2026-12-13). A release is a pull request from `dev` into `main`, then a tag `vX.Y.Z` on `main` | Trunk-only `main` |
| D8 | Distribution | thinkvision-control's path: an Inno Setup installer built by GitHub Actions on the tag, attached to the GitHub release with `SHA256SUMS.txt`, then winget as `MrErrorSan.Raasta` (like `MrErrorSan.ThinkVisionControl`, winget-pkgs PR #447030). Unlike tvc, later winget updates are automated (tvc's 0.0.8 manifest was never submitted). From 0.0.2, an installed Raasta also updates itself from the signed GitHub release (added 2026-12-30, [auto-update](2026-12-30-auto-update.md)) | Microsoft Store; Scoop only |
| D9 | Engine files vs winget | **Bundle** (owner, 2026-12-14). One installer for everyone, GitHub and winget alike: it carries the pinned engine files (A2) and puts them in `%ProgramData%\Raasta\engine\`, so setup works offline and the winget package downloads nothing (winget policy 1.2.1 bars downloading code that changes behaviour). The app's download stays only as the repair path, when files are missing or damaged. Cost: the installer grows from about 4.0 to 5.4 MB | Two installers (a small one that downloads at first run, plus an offline one): two builds, two checksums and twice the testing to save 1.3 MB; and the small one is the kind winget's policy bars. Download-only, disclosed: same policy risk |
| D10 | Release order | **Development first, submission second** (owner, 2026-12-13). `0.0.1` is the test release: it proves the app and the release pipeline, with no winget work required. `0.0.2` makes the winget fixes (A24, D9), and only when they're all in is `0.0.2` submitted to winget. winget checks never block development work before then | Making winget rules a gate from the first commit |
| D11 | First start and ranking | **Quick start; the full ranking only on request** (owner, 2026-12-14). After the driver notice, Raasta tries methods in catalogue order, PTCL group first, and keeps the first that opens every test site: seconds, not minutes. That method stays until a health check fails, then fallback walks on (A5). The full ranking runs only when the user presses **Find the best method**: the Best method icon button on the main window, or the button in Preferences. The icon button carries an accent **reminder dot** when a search is due (Preferences › General › "Remind me to find the best method", after 15 days by default). Reason: ranking all 33 methods on first start took 5–8 minutes before the user could do anything, and was the first thing a new user saw. Details: [2026-12-14-quick-start.md](2026-12-14-quick-start.md) | Ranking on first start (5–8 minutes, longer on a slow line); a ranking in the background after the quick start (owner: no) |

## Intent

One click, like WARP: press Connect and blocked sites open. Underneath, Raasta runs
the strategy that **ranked best on your own test sites on this line**. When it stops
working, it moves down the ranked list on its own (if fallback is on). "Find the best method" checks
every method again whenever you want.

**What it is not:** a VPN. Your IP doesn't change, and the ISP can still see which sites
you visit. It defeats blocks based on the site name (DPI). IP blocks are out of scope.

## Goals

- Connect and Disconnect in one click, from the window or the tray.
- Every zapret2-gui strategy, plus a PTCL profile from our scan, in one catalogue.
- Rank all of them against the user's test sites on "Find the best method". First start
  keeps the first method that opens every test site instead (D11, changed 2026-12-14).
- Fallback down the ranked list when health checks fail.
- RAM within D1. A clean, simple screen.

## Non-goals (v1)

- ByeDPI, proxy mode, tunnels or VPNs; Telegram bridge, DNS switcher, speed test,
  per-app routing (zapret2-gui extras).
- Learning blocked sites automatically (zapret2-gui's auto hostlist). Planned for v1.1.
- Linux and macOS builds; translations. (Auto-update left this list on 2026-12-30: see
  [2026-12-30-auto-update.md](2026-12-30-auto-update.md).)

## Anti-goals

- Never leave the machine without internet: any exit of Raasta ends its engines (D6).
- Never run an engine file, Lua file or blob whose SHA-256 doesn't match the pinned list.
- Never report *Connected* without checking: green only after the test sites open.
- Never fight another zapret: if a `winws` or `winws2` that Raasta didn't start is
  running (for example zapret2-gui), refuse to connect or rank, and say which process it
  is.
- Never run two copies of Raasta: a second launch shows the first one's window.

## Acceptance lines

- **A1 Connect.** One click starts the top-ranked strategy (or the pinned one) on its
  engine, then checks the test sites. *Connected* (a green tray badge; the button takes the
  accent, per UI-SPEC; wording fixed 2026-12-13) only when every test site gets
  through. Otherwise, if fallback is on, A5 runs. *Disconnect* ends the engine.
  - While connecting, the main window says only "Connecting…", naming no sites.
  - **Connected, but not every test site opens** (a pinned method, or fallback off or
    exhausted):
    - The state stays *Connected*, with a grey link, "Some test sites don't open ›", that
      opens Preferences at the test-site tiles. The main window names no sites.
    - Find the best method stays on the main window's Best method icon button. Try again
      goes: health checks retry on their own (A6), and Preferences has Check now.
    - The tray shows a warning badge.

  (Owner, 2026-12-13; amended 2026-12-14: the main window lost its message bubbles and
  names no sites, quick-start spec QS11 and D-d.)
- **A19 Speed colours.** Every site result and method speed uses three levels. The
  colour is always paired with the time in ms, and the "Using" row also shows the word:
  - green "Fast" under 200 ms;
  - yellow "A little slow" from 200 to 499 ms;
  - red "Slow" from 500 ms.

  This applies to the test-site tiles, the "Using" row and Choose ▾. A site that doesn't
  open uses a separate red ✕ with the reason ("Connection cut", "DNS block", "No
  connection" or "Doesn't open"), never a speed colour. A 5xx answer shows amber "Site
  error". (Owner, 2026-12-13; amended 2026-12-14: tiles say why a site doesn't open,
  quick-start spec D-m.)
- **A20 App scale.** Preferences → General has "Size of Raasta":
  - Choices: 0.9×, 1× (the default), 1.1×, 1.25× and 1.5×.
  - It scales everything in both windows, multiplying the fixed main-window size and
    Preferences' minimum and maximum. It works on top of Windows display scaling.
  - A choice that would make the main window bigger than the screen's work area is
    disabled.
  - It's stored as `ui_scale` in `config.toml`.
  - Picking a new value shows **Apply** ("Raasta's windows will reopen at the new size.
    The connection stays on."). Apply closes and reopens Raasta's windows at the new
    scale. The engine keeps running, and the app is **never restarted**: a restart would
    bring up a UAC prompt, because Raasta runs elevated. If the build shows the scale can
    change on an open window, Apply may become instant (plan Q5).

  (Owner, 2026-12-13.)
- **A2 Setup.** The installer puts the pinned zapret2 v1.0.8 engine files in
  `%ProgramData%\Raasta\engine\` (D9, changed 2026-12-14). On first run the app checks
  them and skips the download when they all match. When any is missing or doesn't match,
  it downloads the pinned release archive
  into the same folder, checks the archive and every extracted file
  (`winws2.exe`, `WinDivert.dll`, `WinDivert64.sys`, `cygwin1.dll`, `lua/*`; Q1 settled
  2026-12-13: `winws2.exe` imports `cygwin1.dll` and won't load without it)
  against `data/pinned.toml`, and refuses on any mismatch.
  It says plainly that WinDivert is a kernel driver **before** the first start, whether or
  not anything is downloaded. The notice ends "Nothing changes until you continue."
  (amended 2026-12-14: the files usually come with the installer now, so the old "Nothing
  is downloaded until you continue" no longer fit.)
  Vendored blobs ship inside the app and are rewritten from the exe before every start (no
  lists are needed: A14 strips them; changed 2026-12-13). Failures each get their own panel
  with Retry (wording in UI-SPEC):
  - "Couldn't download the engine" (offline, or GitHub unreachable);
  - "Your antivirus removed a file" (with how to restore it);
  - "The engine files are damaged" (a hash mismatch; nothing is changed).

  **First start ends in a quick start (D11), not a ranking.** Setup shows one grey line,
  "Checking the files", then "Finding a method that works · 3 tried", with progress on a
  ring, and no step list. The quick start walks the methods in catalogue order (PTCL
  first), even with "Switch automatically" off, and keeps the first that opens every test
  site: the state is *Connected*. If none does, it ends as A5's "none passes". No bypass
  needed and No internet end it as they do on Connect. `state.toml` records
  `quick_start = true`, so the driver notice doesn't come back at the next launch.
  (Amended 2026-12-14: the first-start ranking took 5–8 minutes before the user could do
  anything.)
- **A3 Catalogue.** `data/strategies.toml` holds every zapret2-gui v1.6.0 strategy that
  runs on `winws2` (the kinlay0 set and the zapret2 Lua presets; not the 5 Flowseal v1
  presets, per D0), each with its engine and arguments, plus a **PTCL** group (A12). Placeholders (`{bin}`, `{lists}`, `{lua}`,
  `{blobs}`, `{game_tcp}`, `{game_udp}`) are filled in at launch. A strategy with an
  unknown placeholder or a missing file is rejected when the catalogue loads.
  - *Settled at import (2026-12-13):* 33 methods, 26 kinlay0, 2 zapret2 (Ultimate, antidpi)
    and 5 PTCL.
  - Eight zapret2-gui Lua presets are left out, because they need zapret2-gui's own Lua code,
    not data (discord-light, extsplit, firstbyte, ipfrag, sites-light, syndata, tspu-max,
    yt4k).
  - kinlay0's game sections are dropped: they were ipset-only, and with the ipset stripped
    (A14) they'd hit every port from 1024 to 65535. `{game_tcp}`/`{game_udp}` stay supported
    but unused.
  - zapret2-gui's builders leave an empty first profile, which matches all traffic and does
    nothing. The import renames that first `--new` to `--name`, as the original `.bat` files
    do.
  - With the hostlists stripped, a profile that used to apply only to YouTube or Discord
    sites can catch all port-443 traffic ahead of the general one. Ranking measures what
    runs, so it stays honest.
- **A4 Test sites** (Preferences, Method card). The sites that ranking and health checks
  open. Defaults, for a new `config.toml` only (an existing config keeps its own list):
  - guards, which open in Pakistan and catch a method that breaks normal sites:
    `www.google.com`, `www.youtube.com`, `discord.com`, `x.com`, `www.wikipedia.org`,
    `archlinux.org`;
  - blocked but openable, which prove the bypass works: `www.deviantart.com`,
    `proton.me`.

  (Amended 2026-12-14: Raasta is for anyone's blocked sites, not only DeviantArt on PTCL;
  quick-start spec D-l. Telegram and torrent sites are left out on purpose: no method
  opens them.)
  - Each is first checked **without** any bypass. Raasta keeps that baseline for A6 and
    A16, but a tile says only whether the site opens right now, and why not when it
    doesn't (amended 2026-12-14: "Opens without Raasta" and "Blocked" left the tiles,
    quick-start spec D-g and D-m).
  - They're shown as tiles. **Each tile shows its own result and has its own remove
    button, so a site is added, checked and removed in the same place.** (Owner,
    2026-12-13.)
- **A14 Sites: one mode, one list** (Preferences, Sites card). This replaces the
  earlier "Bypass these sites" and "Never bypass" pair (owner, 2026-12-13). The mode is a
  segmented control with one line describing it:
  - **All sites except these** (the default): the trick runs on all port 80/443 traffic
    (no `--hostlist`). The list holds the sites to leave alone, written to
    `list-exclude-user.txt` and read as `--hostlist-exclude`. A test site can't be added
    here: "This is one of your test sites. Remove it there first."
  - **Only these sites:** the trick runs only on the list, written to
    `list-general-user.txt` and read as `--hostlist`. The blocked test sites are always
    included, marked "added automatically".
  - **Each mode keeps its own list** ("Leave these alone" and "Your sites"), so
    switching modes never turns an excluded bank into a site to bypass. The UI says
    "Each mode keeps its own list". (Owner accepted, 2026-12-13.)
  - Changes apply right away: the engine restarts with the same method, then the sites
    are re-checked.
  - The catalogue import **removes `--ipset` and the shipped hostlists** from every
    strategy, so the mode is honest. Each profile gets only the mode's one argument.
- **A16 "No bypass needed".** When every test site opens without Raasta, the main
  window says so and offers **Turn on anyway**. The state is "Not needed", with a grey
  link "Your test sites already open ›" to the test-site tiles, where a site that is still
  blocked can be added (amended 2026-12-14: no message bubble on the main window,
  quick-start spec D-f).
- **A17 Collapsed by default.** The site list starts collapsed. The ranked methods sit
  behind **Choose ▾**, not on screen.
- **A15 Window sizes** (owner, 2026-12-13).
  - The **main window** is 360 logical px wide, with no maximize and no resize. Its
    height fits its content, at most 520 px. When the screen's work area is under 560 px
    tall (480p), it uses the compact layout, at most 420 px. When the height changes, the
    window keeps its bottom edge above the tray and grows upward. (Amended 2026-12-14: with
    the message bubbles gone, Off and Connected need only about 320–360 px; quick-start
    spec D-e.)
  - **Preferences** is its own resizable window, freed on close.
    - Size: minimum 420×400, maximum 1000×900, no maximize button.
    - It opens filling the work area when that's under 560 px tall (480p).
    - One column below 900 px; two from 900 px (lists stay collapsed).
  - Windows display scaling handles DPI: 360×520 becomes 540×780 px at 150%.
  - The main window's height cap is multiplied by the app scale (A20) like every size.
- **A5 Fallback.** On a failure (A6) with `fallback = true`, the app tries the next
  strategies in rank order and keeps the first under which every test site gets
  through. A tray notification names it. With `fallback = false`, it shows *Trouble*
  (amber) and changes nothing. If none passes: *Trouble*, plus "Find the best method".
  In Trouble the last method keeps running, so sites that still open stay open. A method
  that fails a health check moves down the ranking until the next search; fallback may
  come back to it later.
  - **Before the first full ranking** (after a quick start, D11), the order is catalogue
    order, PTCL group first, and every method is a candidate, not only ones that passed a
    ranking. Once a full ranking exists, the walk takes passing methods in rank order as
    above. (Amended 2026-12-14: with no first-start ranking, there may be no ranking to
    walk.)
  - On the main window, *Trouble* reads like Connected with sites that fail (A1): the
    amber tray badge, the grey link "Some test sites don't open ›", and, when no method
    opens them, the reminder dot on Best method whatever the reminder setting says
    (amended 2026-12-14, quick-start spec D-f and QS6).
- **A6 Health check.** Every hour by default, automatically, every test site
  that was blocked without Raasta is probed, plus the sites in "Only these sites" mode (A14).
  - "Check every" in Preferences › General offers 15 minutes, 30 minutes, 1 hour (the
    default), 2 hours and 3 hours, stored as `check_minutes` (15–180, default 60).
  - Each check probes every site 3 times in quick succession. **A site opens when at
    least 2 of the 3 get through**; with 0 or 1 it doesn't. **One check decides**: a
    failing site is a failure at once, so at 1 hour a broken method is noticed and
    switched within about an hour.
  - Any HTTP answer is through, **a 5xx included**: the site has a problem of its own,
    the method did its job, and Raasta doesn't switch methods over it.
  - The same 2-of-3 rule applies to the check after Connect or a fallback step, and to
    **Check now** in Preferences (D-i in the quick-start spec), which probes every test
    site once at a press.
  - If every probe fails with no TCP connection at all, the state is **No internet**:
    there's no fallback and no method is marked down, and checks carry on until the line
    is back.

  (Amended 2026-12-14: every 5 minutes and "two misses in a row" become every hour and
  2 of 3 in one check, quick-start spec D-j; a 5xx counts as through, D-m; Check now comes
  back, D-i, reversing the 2026-12-13 call that removed it.)
- **A7 Ranking.** Only when the user presses **Find the best method** (the Best method
  icon button on the main window, or the button in Preferences), every valid strategy is
  tried one at a time with the bypass off. It never runs on its own; first start uses the
  quick start instead (D11). (Amended 2026-12-14: the first-start ranking took 5–8
  minutes. The main window's Best method button reverses the 2026-12-13 call "Re-rank
  moves off Home"; it's one icon in a row of three, not the old control.)
  - Each test site is probed in 3 rounds (amended 2026-12-14 from 2: "2 of 2 is strict
    and fails working ones sometimes", owner). The baseline (bypass off) stays one round.
  - **Through** means curl got any HTTP response (200, 403, a 5xx and so on: DeviantArt's
    CloudFront answers 403 to rapid requests). **Blocked** means a curl transport error
    after TCP connected (for example exit 35).
  - A strategy **passes** when every test site gets through in at least 2 of the 3
    rounds, including the ones that opened without Raasta (so a strategy that breaks a
    working site fails). (Amended 2026-12-14, quick-start spec D-j.)
  - **The rule, as the user sees it:** first, every test site must open; then the
    fastest. Rank key: passes first, then the share of probes that got through, then
    median TLS time, then catalogue order. This sentence is shown under Find the best method.
  - With no test sites, ranking can't run, and Find the best method is disabled.
    **Connect still works** with the last ranking, but the state is "On", never
    "Connected": the main window shows the grey link "Not checked: add test sites ›",
    which opens Preferences with the add box ready (amended 2026-12-14, quick-start spec
    D-f). Health checks pause.
  - Protection is off while the search runs (one engine at a time). The confirmation
    says "Raasta tests 33 methods, about 5–10 minutes" and that blocked sites won't open
    meanwhile (UI-SPEC has the words; amended 2026-12-14 from "about 5–8 minutes", the
    owner's figure for slow lines). Afterwards Raasta returns to the state it was in (Off
    stays Off).
  - Progress shows "17 of 33 methods tested · about 4 min left", as UI-SPEC words it
    (example changed 2026-12-13 to match UI-SPEC, and 2026-12-14 to the 33-method
    catalogue). It can be cancelled. Results are saved after each strategy, and the
    previous strategy is reconnected at the end.
  - **Reminder.** The Best method icon button carries an accent dot when a search is
    due, per Preferences › General › "Remind me to find the best method": Always, After
    7 days, After 15 days (the default), After 30 days or Never, stored as `remind_days`.
    With After N days, the dot shows when no full ranking has finished yet, or when Raasta
    hasn't been used (launched or connected) for N days or more. With Never it's hidden,
    except when no method works. (Added 2026-12-14, quick-start spec QS6.)
- **A8 Results kept.** Each strategy stores `ranked_at`, through and total counts, the
  failed sites, median TLS time and pass/fail in `state.toml`. **Choose ▾** in
  Preferences lists every method in rank order. Each can be picked, and a failing one
  is named as such ("doesn't open X"). Picking one pins it, which turns "Switch
  automatically" off until it's unpinned.
- **A9 Engine lifetime.** Engines run on a kill-on-close Job Object. Quit, Disconnect,
  a crash or ending the process in Task Manager leaves no `winws`/`winws2` running
  (`tasklist`).
  Quit also unloads the WinDivert driver when it is Raasta's copy, and the installer and
  uninstaller do the same before they touch any file (added 2026-12-14: the driver stays
  loaded after its last user exits and locks `WinDivert64.sys`, which made an upgrade roll
  back in the 0.0.1 install test). Another app's WinDivert is left alone. An update does
  the same before it replaces files, and before it goes back to the old version (added
  2026-12-30).
- **A10 Tray and window.** The tray icon shows Off, Connected or Trouble. Its menu has
  Connect/Disconnect, Open and Quit. Closing the window keeps the app in the
  tray **and frees the window's memory** (no hidden window kept alive). A second launch
  focuses the first copy. "Start with Windows" (off by default) starts in the tray,
  connected if it was connected before. While an update is ready, the menu starts with
  "Restart to update to `<version>`", which connects again afterwards if Raasta was on
  (added 2026-12-30).
- **A11 RAM.** Release build, measured with `scripts/measure-ram.ps1` (the method used
  on zapret2-gui): within D1 in the tray (connected and idle) and with the window open.
  The engine is listed separately.
- **A12 PTCL profile.** Catalogue group "PTCL (tested 2026-12-13)" with the five methods
  that got DeviantArt through 4 of 4 times on PTCL:
  - `fake:blob=fake_default_tls:tcp_md5:repeats=6`
  - `hostfakesplit:tcp_md5:repeats=6`
  - `fakedsplit:pos=midsld:tcp_md5`
  - `fake:blob=fake_default_tls:ip_ttl=6:repeats=6`
  - `multisplit:pos=10,midsld:seqovl=1`

  Each runs on `winws2` with the same hostlists as the other presets. They take part in
  ranking like any other strategy.
- **A13 Conflict guard.** Connect and Find the best method refuse while a foreign `winws`/`winws2`
  runs, and say so plainly: "zapret2-gui is running. Raasta can't start while it does."
  The process name and PID appear only in the expandable details. A panel replaces the
  giant button (amended 2026-12-14, UI-SPEC). The main
  action is **Stop it for me**: after a confirmation ("This ends zapret2-gui's engine.
  zapret2-gui itself stays installed."), Raasta ends the foreign `winws`/`winws2`
  processes (it runs elevated), then connects. A secondary link explains how to stop it
  by hand. (Owner, 2026-12-13.)
- **A21 Versioning.** One version, `[workspace.package] version` in `Cargo.toml`,
  starting at `0.0.1`:
  - It shows in the exe's file properties, the installer name
    (`Raasta-Setup-<version>.exe`), Add/Remove Programs, Preferences › General and the winget
    `PackageVersion`.
  - The release workflow fails when the tag `vX.Y.Z` doesn't match it.
  - Every release has notes in `docs/releases/<version>.md` and a line in
    `CHANGELOG.md`.
- **A22 CI.** Every push and pull request runs these on `windows-latest`:
  - `cargo fmt --check`;
  - `cargo test --workspace --locked`;
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`;
  - a release build that fails when `raasta.exe` is over 12 MB (D1).

  `main` takes changes only by pull request from `dev`, with CI green.
- **A23 Release.** Pushing a tag `vX.Y.Z` on `main` does four things:
  - builds the setup with `scripts/make-windows-setup.ps1`, copied from tvc;
  - writes `THIRD-PARTY-NOTICES.txt` with cargo-about;
  - writes `SHA256SUMS.txt`;
  - makes a **draft** release from the notes file (a normal one since 2026-12-30: installed
    copies are never offered a pre-release).

  The owner tries that setup, signs it and publishes it with `scripts/release.ps1` (changed
  2026-12-30, auto-update). Running the workflow by hand is a dry
  run: it builds and keeps the files as artifacts.
- **A24 winget (target: 0.0.2; not a gate before it).** Per D10, the installer and
  package meet winget's rules by `0.0.2`:
  - Silent install and identity:
    - Inno silent install, machine scope, `PrivilegesRequired=admin`;
    - a fixed `AppId` GUID, so the ARP ProductCode is `{GUID}_is1`;
    - `CloseApplications=force`, as in tvc;
    - `AppPublisher` and the ARP name match the manifest's `Publisher` (`MrErrorSan`)
      and `PackageName` (`Raasta`).
  - The manifest:
    - multi-file, schema 1.12.0, `MrErrorSan.Raasta`, moniker `raasta`;
    - License `GPL-3.0-or-later`, with `LicenseUrl`;
    - `PrivacyUrl` pointing at `PRIVACY.md`;
    - a `Description` that names the WinDivert driver and the engine files (D9);
    - at most 16 tags.
  - `0.0.2` is submitted with `wingetcreate new`. Later releases are submitted with
    `wingetcreate update … --submit`, in a workflow job that uses the `WINGET_TOKEN`
    secret.
- **A18 Words.** The UI says **method**, not "strategy" ("Find the best
  method", "Using method: …"). Code and files keep `strategy`. (Owner, 2026-12-13.)

## The screens

Two windows, in thinkvision-control's Fluent style and theme tokens. **Colours:** the
accent is the brand crimson by default, `#c8324b` in light mode and `#f27a8c` in dark
mode. Preferences › General › **Use the Windows accent colour** (off by default, stored
as `system_accent`) switches to the Windows accent (Slint's `Palette.accent-background`).
Light or dark always follows the Windows setting, and the fixed status colours (success,
warning, error) stay as they are. (Amended 2026-12-14, owner: the crimson accent reverses
"colours come from the system"; quick-start spec D-c. Crimson is close to the error red,
so states never rely on colour alone: icons and words tell them apart.) The reference mock
is [ui/raasta-ui.html](ui/raasta-ui.html), the one mock (updated 2026-12-14). **Every
screen text, state and size is written out in [ui/UI-SPEC.md](ui/UI-SPEC.md): build from
that.** The design history is in [ui/history/](ui/history/). The UI says "method", never
"strategy" (A18).

- **Main window** (360 wide, height fits the content, Cloudflare WARP style):
  - the logo and "Raasta" top left, Minimize and Close top right (no ≡, amended
    2026-12-14);
  - a giant round Connect button, in the accent colour when on, with the state and at
    most one grey line or grey link under it, naming no sites;
  - where the button can't do anything (driver notice, setup, conflict, setup errors,
    not set up), a panel instead: an icon, a title, one sentence and the action;
  - a row of three icon buttons with captions: **Best method** (with the reminder dot),
    **Test sites** and **Preferences**.

  No message bubbles (amended 2026-12-14, quick-start spec D-f and D-k). Nothing else.
- **Preferences** (opened from the gear, the Test sites button or a grey link; its own
  resizable window), with three cards:
  - **Sites:** the mode switch with its one-line description, and one collapsed list
    (A14).
  - **Method:**
    - the method in use, with signal bars and plain words;
    - **Find the best method**, with the rule under it;
    - **Choose ▾** (the ranked methods; picking one pins it);
    - Test sites as tiles, each with its result and its own remove button (A4), and
      Check now;
    - Switch automatically.
  - **General:** Start with Windows, Use the Windows accent colour, check interval,
    Remind me to find the best method, Size of Raasta, Open config folder, About and
    licences.
- **Inspiration:** Clash Verge Rev's card idiom:
  - a mode segmented control with a description line;
  - the current node with a latency label and a dropdown;
  - website-test tiles.

  Everything else of Clash Verge's is left out on purpose (see the direction doc).

## Files on disk

- `%ProgramData%\Raasta\config.toml`: test_sites, mode (`all_except` | `only`), sites_except, sites_only, fallback,
  check_minutes, pinned, start_with_windows, was_connected, ui_scale, remind_days,
  system_accent. (Added 2026-12-14: `remind_days` is a number or `"never"`, default 15;
  `system_accent` defaults to false; `pinned = "none"` is the None pin.)
- `%ProgramData%\Raasta\state.toml`: ranking results (A8), plus `quick_start`,
  `last_used` and `method`, the method last landed on (added 2026-12-14, D11), and
  `restarted` for the one start after Restart now (added 2026-12-30).
- `%ProgramData%\Raasta\updates.json` and `update\`: the updater's settings and state, and
  the setup it downloaded (added 2026-12-30). While an update is being installed,
  `previous\` holds the old engine, `config.toml` and `state.toml`, and
  `%ProgramFiles%\Raasta\previous.exe` the old program.
- `%ProgramData%\Raasta\engine\`: verified engine files (from the installer, or downloaded), plus the lists
  folder (`list-general-user.txt` is written by the app).

ProgramData, not AppData: an elevated app shouldn't load arguments from a folder any
program running as the user can rewrite.

## Assumptions (settled during the build; see the plan)

- **Q1** The zapret2 v1.0.8 release's `binaries/windows-x86_64` has everything
  `winws2` needs (it may need `cygwin1.dll`; zapret2-gui ships one next to it).
  **Settled 2026-12-13:** yes. `winws2.exe` imports `cygwin1.dll`, which is in the archive
  and pinned.
- **Q2** Every catalogue strategy can be expressed as engine plus argument list with the
  placeholders above, including kinlay0's `--blob` definitions. *Settled by:* plan task
  `catalogue`, with a test that every entry loads and every referenced file exists.
  **Settled 2026-12-13:** yes. kinlay0's `blobs.lua` is replaced by explicit
  `--blob=<name>:@{blobs}/<file>.bin` arguments, one for each blob the strategy uses.
- **Q3** thinkvision-control's window-open RAM, for D1. *Settled by:* measuring it once
  with `scripts/measure-ram.ps1`.
- **Q4** Ranking 40 or so strategies takes about 5–8 minutes with a 6 s probe timeout
  and parallel probes per strategy. *Settled by:* the first real ranking. If it's much
  slower, add "quick re-rank" (top 10 plus the PTCL group).

## Decision log

- 2026-12-13: release and distribution (owner).
  - The project follows thinkvision-control: CI, the tag-driven release, Inno Setup,
    then winget (D8, A21–A24).
  - `main` is releases only and `dev` is development (D7).
  - Development comes before submission (D10). `0.0.1` is the test release, `0.0.2`
    holds the winget fixes and is the version submitted.
  - D9 (bundle the engine or download it) is left open until 0.0.2 (settled 2026-12-14:
    bundle).
  - The repo goes public with a clean history.

- 2026-12-13: benchmark measured. thinkvision-control 0.1.0 in the tray: 30.1 MB
  working set, 4.3 MB private, 32.9 MB peak, 10.9 MB `.exe`.
- 2026-12-13: engine is zapret2 only (user). zapret2-gui's 5 Flowseal presets need v1
  `winws.exe`, so they're left out, including "Flowseal ALT", which worked here. The
  `winws2` evidence: the PTCL group passed 4 of 4, and zapret2-gui's auto-pick chose
  kinlay0 DOUBLE FAKE ALT (`winws2`). The kinlay0 set is Flowseal's presets rewritten for
  zapret2 (D0).
- 2026-12-13: zapret2 gate passed. 31 `winws2` methods scanned on PTCL
  (results kept locally in `docs/test-evidence/`, not committed). Five got through
  4 of 4 (A12). Plain splits don't work.
- 2026-12-13: zapret2-gui v1.6.0 measured: 409 MB working set / 280 MB private sitting in
  the tray, 677 MB with the bypass on, no drop after closing to the tray. Its
  `WinDivert.dll` matches no official build. Raasta takes WinDivert only from the
  official zapret2 release (A2).
- 2026-12-13: change request (user): define both the domains that use the engine and
  the domains that don't. A4 becomes "Bypass these sites", and A14 "Never bypass" is
  added, mapped to zapret's own include and exclude lists. Small cost: one more list,
  file and screen section, with no new mechanism.
- 2026-12-13: round-4 mock approved by the owner, with tweaks.
  - Connecting names no sites.
  - Connected with failing test sites shows a warning, with Try again and Find the best
    method (A1).
  - Three speed colours (A19).
  - Each mode keeps its own list (A14).
  - The mock's "Not set up" state (driver notice skipped) is kept: Connect is
    unavailable, with "Set up now".
  - The reference is [ui/raasta-ui.html](ui/raasta-ui.html), written out in
    [ui/UI-SPEC.md](ui/UI-SPEC.md).
- 2026-12-13: round-3 mock review (owner), redesign of the screens.
  - **Main window:** a WARP-style fixed window with one giant Connect button and a ≡
    menu that opens a resizable Preferences window.
  - **Sites:** one site list with a mode, "All sites except these" (the default) or
    "Only these sites", replacing Bypass + Never bypass.
  - **Test sites:** shown as tiles, added, checked and removed in place.
  - **Gone:** Activity, the ranked table, tabs and wide layouts.
  - **Inspiration:** Clash Verge Rev's mode card, current-node dropdown and website-test
    tiles.
  - **Cost:**
    - A14, A15 and A17 are rewritten, and the round-3 layouts are dropped.
    - The plan's catalogue import now strips `--ipset` and the shipped hostlists.
    - `sites.rs` writes one file depending on the mode.
    - Less UI to build and test overall.
- 2026-12-13: round-2 mock review (owner) and UX audit, change request.
  - **Owner's calls:**
    - A dashboard from 2560 px wide.
    - "Stop it for me" for conflicts (A13).
    - "Method" in the UI (A18).
    - Connect works with no test sites (A7).
  - **Calls made for the owner:**
    - What is bypassed by default, and Bypass sites are health-checked (A4b).
    - A failing method moves down; Trouble keeps the last method running (A5).
    - A No internet state (A6).
    - Protection is off during a search (A7).
    - Setup error messages, with the driver notice first (A2).
  - The bigger Connect card, Your sites and Activity cards, and top-aligned pages come
    from the audit.
  - Cost: the plan's runner (Bypass probes, No internet), the chain (demotion) and
    `winws.rs` (ending foreign processes) change. Small.
- 2026-12-13: name and brand (user). The app is named **Raasta** (Urdu راستہ, "the way
  through"), because it no longer resembles Sluis.
  - "Sidestep" was dropped: a Rust Windows SNI-bypass app of that name already exists.
  - Logo: the winding-road tile.
  - Brand colour: truck-art crimson `#c8324b`, deep `#5e1020`, tint `#f8dde2`. It's used
    for the logo, the tray icon and the installer only; the window still follows the
    Windows accent.
  - Assets and rules: [brand/BRAND.md](brand/BRAND.md).
  - Identifiers become `Raasta` / `raasta-*`. The GitHub repo is renamed to
    `MrErrorSan/raasta`, and the spec and plan files to `2026-12-13-raasta-tray.md`.
- 2026-12-13: mock review (user), change request.
  - Variant A chosen.
  - Test sites are separated from the bypass list (A4, A4b), and the controls list is
    dropped: each test site is checked without Raasta instead.
  - The ranking rule is shown in plain words.
  - Re-rank moves off Home to Strategies.
  - "Check now" is removed.
  - Every list is collapsed by default (A17).
  - "No bypass needed" is added (A16).
  - Wide windows fill the width with columns.

  Cost: the plan's `config`, `sites.rs`, `runner` and `chain` contracts change (see the
  plan).
- 2026-12-13: the user approved building it, with ranking on first start and on demand,
  user test sites, the zapret2-gui catalogue, and a PTCL profile. Built in a new session.
- 2026-12-14: D9 settled (owner): bundle the engine in the one installer. The owner first
  proposed two installers, winget without the engine and an offline one with it. Not taken:
  the downloading one is the kind winget's policy 1.2.1 bars, and two builds cost more than
  the 1.3 MB they save. A2 now treats the download as the repair path; the app needed no
  change, since it already checks the files before downloading.
- 2026-12-14: 0.0.1 install test found two bugs, both fixed before the release was
  replaced. The data folder's files became unreadable after the first start (plan,
  `secure_data_dir`), and the WinDivert driver stayed loaded after Quit, blocking upgrades
  and uninstall (A9).
- 2026-12-14: quick start and a lighter main window (owner), from
  [2026-12-14-quick-start.md](2026-12-14-quick-start.md).
  - **D11:** first start keeps the first method that opens every test site (PTCL first)
    instead of ranking all 33 for 5–8 minutes. The full ranking runs only on request, and
    a reminder dot says when one is due (A2, A5, A7).
  - **Main window:** no message bubbles and no ≡. A grey line or link under the state, a
    panel where the round button can't act, three icon buttons (Best method, Test sites,
    Preferences), and a height that fits the content (A1, A15, A16). The main window
    names no sites. The 2026-12-13 call "Re-rank moves off Home" is reversed by the Best
    method button.
  - **Checks:** every hour by default, 2 of 3 probes decide in one check, and ranking
    takes 3 rounds with the same rule (A6, A7). A 5xx counts as through. Check now comes
    back, reversing the 2026-12-13 removal.
  - **Test sites:** 8 new defaults for a new config (A4), and each tile says what came
    back or why the site doesn't open (A19).
  - **None** in Choose ▾ pins "no method": Raasta stays on and runs nothing.
  - **Colours:** the accent is crimson by default; the Windows accent is a setting (§The
    screens, BRAND.md).
  - Cost: the chain, runner, rank, config and state contracts change, and UI-SPEC is
    rewritten to match the mock. RAM is unchanged: nothing new runs.
- 2026-12-30: auto-update (owner), from [2026-12-30-auto-update.md](2026-12-30-auto-update.md).
  Raasta checks GitHub once a week, downloads an update quietly and installs it at its next
  start, or at once with Restart now. If the new version doesn't run, the old one comes back.
  - It leaves the non-goals. D8, A9, A10, A21, A23 and the files on disk change.
  - Releases are signed on the owner's PC, and the draft is a normal release.
  - Cost: Raasta goes online by itself once a week (a switch turns it off), and 0.0.1 must be
    updated by hand once.
