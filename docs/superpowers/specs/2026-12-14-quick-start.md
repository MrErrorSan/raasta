---
name: Quick start, and a lighter setup screen
overview: First start connects with the first method that opens every test site (seconds, not 5–8 minutes) and keeps it until it stops working. The full ranking runs only when the user asks, from an icon button on the main window, which shows a dot when a search is due. The setup screen shrinks to one grey line.
todos:
  - id: contracts
    content: Pin types.slint and the core API (see Execution) before wave 1.
    status: completed
    wave: 0
  - id: spec-lines
    content: Edit the main spec (D11; A2, A4, A5, A6, A7, A15 amended), UI-SPEC (every window, state, string and the dialogs, to match the mock) and BRAND.md (D-c), dated 2026-12-14.
    status: completed
    wave: 1
  - id: core
    content: PTCL group first in strategies.toml; Verdict and opens() (2 of 3); rank and runner on 3 rounds; Chain without misses, with quick_start, unranked candidates and the None pin; state quick_start/last_used and remind_due; config defaults (D-l sites, check_minutes, remind_days, system_accent); short names. Covers QS2–QS5, D-h, D-j, D-l, D-m.
    status: completed
    wave: 1
  - id: slint
    content: main.slint (round-button layout, panel, dock with the dot, grey link, search ×, breathing border, height fits with fit-changed), theme.slint (crimson unless system-accent), background.slint, prefs.slint (tiles with hover hint, Check now, None row, search block, Check every, Remind me, Use the Windows accent colour, scroll to tiles). Covers QS1, QS6, QS9, QS10, QS11, D-f, D-g, D-h, D-i, D-k, D-m.
    status: completed
    wave: 1
  - id: app
    content: view.rs, app.rs, controller.rs, tray.rs on the pinned contracts - quick start, Check now, None, reminder, verdicts on tiles, accent setting, bottom-anchored window, new strings. Covers QS1–QS11.
    status: completed
    wave: 2
---

# Quick start, and a lighter setup screen

Status: **approved, being built** (owner, 2026-12-14: "start the implementation").
Revised the same day: there's no background ranking (owner). The full ranking runs only
when the user asks for it.

## Why

At first start, Raasta ranks all 33 methods (2 probe rounds each, 6 s timeout) before
the user can do anything: 5–8 minutes, and longer on a slow line. That's the first thing
a new user sees, and it puts them off. The engine download is already skipped when the
installer's files check out (D9), so the ranking is what's slow. The setup screen also
gives a box and a step list to work that now takes seconds.

## What changes, in plain words

1. After the driver notice, Raasta tries methods one at a time, **PTCL group first**,
   and **stops at the first one that opens every test site**. On a PTCL line that's
   usually the first or second method: a few seconds.
2. That method is the one in use **until it stops working**. Then fallback (A5) moves on
   to the next method in the list, as it does today. Nothing ranks on its own.
3. The full ranking runs **only when the user asks**. The main window gets a small text
   button, **Find the best method**, which opens a warning first.
4. **The setup screen shrinks** to one grey line under the state: no box, no step list,
   no thin bar. The progress arc on the round button stays. Bubbles stay only for what
   needs the user: the driver notice (a choice) and errors. *(Amended 2026-12-14 by D-f:
   there are no bubbles; the driver notice, setup and errors are panels.)*

## Decisions

### For the owner to check

- **D-a The warning's wording.** The owner asked for "internet will not work in other
  apps". That isn't what happens: ordinary sites keep opening, because protection is
  only off. Blocked sites stop, and a method under test can drop other sites for a few
  seconds. **Call:** say exactly that (QS7). *Alternative:* the owner's wording, which
  overstates the cost and may put users off a search they need. *Reversal cost:* one string.
- **D-b The text button comes back on Home.** On 2026-12-13 the mock review moved re-rank
  off Home to Preferences. A small text button is far lighter than the old control, and
  without a background ranking it's the only way to the best method that people will see.
  **Call:** show it on Home under the line, in **Off** and **Connected** only. Preferences
  keeps its own button. *Reversal cost:* one element.
  **Superseded by D-k** (owner, 2026-12-14): the text button became an icon button with a
  reminder dot.

- **D-c Crimson accent by default** (owner, 2026-12-14). The app's accent becomes the
  brand crimson. A new switch in Preferences › General, **Use the Windows accent colour**
  (off by default), brings back the Windows accent. Light and dark still follow Windows.
  This reverses BRAND.md ("never hard-coded blue or crimson") and spec §The screens, and
  both get edited first.
  - Light: `#c8324b` with white on it (5.2:1). Dark: `#f27a8c` with black on it (7.9:1).
    `#c8324b` on the dark window is only 3.1:1, so dark mode needs the lighter shade, the
    way Windows lightens its own accent.
  - **Cost to know:** crimson is almost the error red (`#c42b1c`, 1.08:1 between them).
    The Connected button, the busy "–" tray badge and accent buttons share a colour with
    error states (Conflict, Couldn't download, the red "!" badge). Icons and words still
    tell them apart, so nothing relies on colour alone. See the Conflict state in the mock.
    *Alternative:* keep the Windows accent as the default and crimson as the opt-in.
    *Reversal cost:* the default of one setting.

- **D-d A shorter main window** (owner, 2026-12-14).
  - Connected and Off lose their lines ("DeviantArt and X open", "Turn on to open
    DeviantArt and X"): just the state, then the icon buttons (D-k).
  - **The main window names no sites** (owner). The Preferences tiles keep theirs.
    - Trouble (both kinds): "Some test sites are blocked again".
    - Switched: "Method switched".
    - Some fail: no bubble, just a grey link "Some test sites don't open ›" to the
      Preferences tiles (QS11).
    - No bypass needed: no line (the bubble below says it).
- **D-e Generic, for anyone's blocked sites** (owner, 2026-12-14). No string in the UI
  assumes DeviantArt, X or any one site. The bypass is already generic: "All sites except
  these" (A14) runs the trick on all web traffic. Only the default *test sites* are
  specific, and those are just the sites Raasta probes, which the user can change.
  - *Superseded by D-f (grey link, no bubble).* Was: the No bypass needed bubble becomes
    "Your test sites already open on this connection" · "If another site is blocked for
    you, add it as a test site." · **Add test sites** (the same action as on No test
    sites). Without it, someone whose blocked site isn't in the defaults gets a dead end.
  - The method names in Preferences ("PTCL fake (md5)") and the PTCL-first try order stay.
    The names say honestly where those methods were tested. On another ISP, trying PTCL
    first costs a few seconds per failed method, about 5–15 s in all.
  - The main window's height fits its content instead of a fixed 520 (420 compact),
    capped at 520 (420). This changes A15.
  - Measured in the mock: Off, Connected and setup are 320–360 px tall. States with a
    bubble are 426–488. The tallest are the driver notice (504) and Antivirus with
    Details open (510).
  - The window keeps its bottom edge above the tray and grows upward when a bubble
    appears.
  - *Alternative:* a fixed shorter height, which can't fit the bubbles.
  - *Cost:* the window resizes on state changes. Slint sets the height from the layout's
    preferred height, and the controller moves the window so its bottom edge stays put.
- **D-f Fewer states, no bubbles on the main window** (owner, 2026-12-14). The numbers
  here are the mock's state numbers before its cleanup (D-i), which renumbered them.
  - **7 Switched** looks like **5 Connected**. The tray notification names the new method.
  - **8 Trouble, all failing** and **9 Trouble, switching off** look like **6 Some
    fail**: "Connected" plus the grey link "Some test sites don't open ›". In 8,
    **Find the best method** always shows, since it's the only fix left. In 9 the user
    changes the method in Preferences, so "Try the next method" goes.
  - **10 No internet:** no bubble; its line stays.
  - **11 Searching:** no bubble and no thin bar. The ring shows progress, the button has
    no label, and a small × after the line cancels.
  - **3, 4 Connecting:** the button's border breathes (1.6 s), with no bar. It's still
    under reduced motion.
  - **1 First start, 12 Conflict, 13–15 setup errors, Not set up:** a **panel** replaces
    the round button, which can't do anything there. It has an icon in an 88 px circle
    (the progress ring during setup), a title, one plain sentence and the action:
    - driver notice: shield · "Raasta needs a network driver" · the WinDivert text ·
      **Continue**, **Not now**;
    - setup: the ring · "Setting up" · "Checking the files" / "Finding a method that works ·
      3 tried" (download only as repair);
    - Conflict: warning · "Another bypass app is running" · "zapret2-gui is running. Raasta
      can't start while it does." · **Stop it for me** · link "How to stop it yourself";
    - Couldn't download: "Couldn't download the engine" · "Check your internet, then try
      again. Nothing was changed." · **Retry**;
    - Antivirus: "Your antivirus removed a file" · "Restore WinDivert64.sys from quarantine,
      then press Retry." · **Retry** (the Details link goes, because the file name is in
      the text);
    - Damaged: "The engine files are damaged" · "Nothing was changed. Retry downloads them
      again." · **Retry**;
    - Not set up: shield · "Not set up" · "Raasta needs the driver to work." · **Set up now**.
  - **16 No bypass needed:** no bubble; the grey link "Your test sites already open ›"
    goes to the test sites (where another site can be added), and the button keeps "Turn
    on anyway". This replaces my D-e bubble.
  - **17 No test sites** (owner): no bubble. "On" with the grey link "Not checked: add
    test sites ›", which opens Preferences with the add box ready. The main window now
    has **no bubbles at all**.
  - **Button widths** (owner): every main-window button is 136 px wide, centred, with its
    label centred. Two buttons sit side by side with an 8 px gap.
- **D-g Test-site tiles say only whether the site opens** (owner, 2026-12-14). A tile
  reads "Opens · 182 ms" or "Doesn't open" (red ×), for the site as it is right now. "Opens
  without Raasta" goes, and so does the "Blocked · Find the best method" link on a tile.
  The method list says "Opens 3 of 4 · DeviantArt doesn't open" instead of "…blocked".
  Raasta still takes the no-bypass baseline internally: A6's health checks and A16's No
  bypass needed rely on it. Only the wording on the tiles changes.
  **Amended by D-m** (owner, 2026-12-14): the tile now shows the HTTP code and why a site
  doesn't open.
- **D-h "None" in Choose ▾** (owner, 2026-12-14). It's the last entry, under "No method":
  **None** · "Raasta stays on but changes nothing". Picking it pins it like any method
  (Pinned badge, Unpin, switching off) and runs **no engine**: traffic passes untouched.
  - Main window: "On" with the grey link "No method chosen ›". The button stays
    Disconnect. Tray: "–" on the accent, tooltip "On (no method)".
  - Preferences shows "Using: None · No bypass", and the tiles show what opens without a
    bypass. Health checks and fallback pause (nothing is running to check or switch).
  - It survives restarts as `pinned = "none"` in `config.toml`. Find the best method
    unpins it, as with any pin.
  - It's for testing whether Raasta causes a problem. Off already gives the same traffic,
    so the cost is one more case in the chain and the tray.
- **D-i Check now comes back** (owner, 2026-12-14). It reverses the 2026-12-13 call "Check now is
  removed". It's a small refresh icon button to the right of the "Test sites" label in
  Preferences (tooltip "Check now"). Pressing it probes every test site once, and the tiles
  show "Checking…", then "Opens · N ms" or "Doesn't open".
  - During setup, and when Off, it checks without a bypass.
  - It's disabled while connecting, while searching and with no test sites.
  - It replaces the Try again that left the main window (QS11).
- **D-j Health checks: every hour by default** (owner, 2026-12-14). This changes A6's 5
  minutes. "Check every" in Preferences › General offers 15 minutes, 30 minutes, **1 hour**
  (the default), 2 hours or 3 hours.
  - **A site opens when 2 of 3 probes get through** (owner, 2026-12-14). This replaces
    A6's "two misses in a row".
    - Every check probes each site 3 times, in quick succession. The site opens if at
      least 2 of the 3 get through, and it doesn't if 0 or 1 do.
    - One check decides, so at 1 hour a broken method is noticed and switched within about
      an hour.
    - It applies to the health check, Check now (D-i) and the check after Connect or a
      fallback step. Every probe failing with no TCP connection is still No internet (A6).
    - **Ranking uses it too** (owner, 2026-12-14: "2 of 2 is strict and fails working ones
      sometimes"). This amends A7. Each method gets 3 rounds instead of 2, and it passes
      when every test site gets through in at least 2 of the 3. A site that opened without
      Raasta must still open with the method. The rank key is unchanged: passes first,
      then the share of probes that got through, then median TLS time, then catalogue
      order. Among methods that pass, the share still favours the one that missed least.
      The baseline (bypass off) stays one round, as it decides only No internet and No
      bypass needed.
    - **Cost:** one more round per method. Rounds run in parallel across sites, so that's
      about 1 s per method typically and 6 s at worst (the timeout), adding up to about
      3 minutes to a full ranking in the worst case. The warning's "about 5–10 minutes"
      still holds.
    - **Code:**
      - `Chain::check` drops the `misses` counter for a per-site 2-of-3 verdict.
      - `runner::health` probes each site 3 times.
      - `runner` sets `ROUNDS = 3`.
      - `rank::result` fails a site only when it got through in fewer than 2 rounds.
      - One shared helper, `opens(outcomes) -> bool` (at least 2 of 3 through), serves
        all of them.
  - **Check now** (D-i) and the next Connect still check at once.
  - The setting is stored as `check_minutes` in `config.toml`, from 15 to 180, with 60 as
    the default.
- **D-k Three icon buttons replace the text button and the ≡ button** (owner,
  2026-12-14: "here should be icons buttons like rank the methods, test sites,
  preferences/settings (remove from top)… the reminder can be a dot").
  - A row of three buttons sits under the state (and under the grey line or link, when
    there is one). Each button is a 20 px icon with a 12 px caption under it (owner,
    2026-12-14: "show text as well with the buttons"). From left to right:
    - **Best method** (a podium icon): opens the QS7 dialog. Its tooltip and accessible
      name are "Find the best method".
    - **Test sites** (a globe): opens Preferences, scrolled to the tiles.
    - **Preferences** (a gear): it looks pressed while Preferences is open.
  - **≡ leaves the title bar**, which keeps only the logo, the name, Minimize and Close.
  - **The reminder is a dot**: a small accent dot at the top right of the Find button,
    shown when a search is due (QS6). Its accessible name then ends in ", recommended".
  - **Where:** in every state, panels included, so Preferences can always be reached from
    the window. The one exception is the driver notice on first start, which has only
    Continue and Not now.
    - Find is enabled only in Off, Connected, Some fail and No method works with at least
      one test site. It's disabled everywhere else.
    - Test sites and Preferences are always enabled.
  - *Cost:* the captions add about 20 px of height. *Alternative not taken:* icons only,
    with names on hover, which are less clear to someone who isn't technical. *Reversal
    cost:* one row of markup.
- **D-l New default test sites** (owner, 2026-12-14). Raasta is for anyone, not only
  for DeviantArt on PTCL. This changes A4's defaults. Evidence:
  [2026-12-14-pakistan-blocking.md](../../research/2026-12-14-pakistan-blocking.md).
  - **Guards** (open in Pakistan), which catch a method that breaks normal sites:
    `www.google.com`, `www.youtube.com`, `discord.com`, `x.com`, `www.wikipedia.org` and
    `archlinux.org`.
  - **Blocked but openable**, which prove the bypass works: `www.deviantart.com` and
    `proton.me`.
  - Tiles show Google, YouTube, Discord, X, Wikipedia, Arch Linux, DeviantArt and Proton
    (`domains::short_name`). Other sites show their domain.
  - **Left out on purpose:** Telegram (its address is blocked on PTCL and others, so no
    method opens it) and torrent sites (mostly DNS-blocked).
  - Only a new `config.toml` gets these. An existing config keeps its own list.
  - *Cost:* 8 sites instead of 4. Probes run in parallel, so a round takes about as long
    as its slowest site.
- **D-m Every tile says what came back, and why a site doesn't open** (owner,
  2026-12-14: "it fails and says why… if we can detect a site is never gonna open all by
  ourselves then we can show, but not via the list we have"; "if site is down then?… we
  should show the status codes as well, like 403 does not mean the site is not working").
  - **One short line per tile, with the full sentence on hover** (owner, 2026-12-14: "keep
    it short and one liner, and hovering shows the full text"). The dot or the red ×
    already says whether the site opens, so the line gives only the detail.
    - The line never wraps; it's cut with "…" if it ever has to be.
    - The full sentence is the line's hover hint and its accessible description.
    - Slint has no built-in tooltip, so the build adds a small hover popup on the line.
      Touch users read the short line.
  - **Any HTTP answer means Raasta got through**, as A7 already rules (403 included:
    CloudFront answers 403 to quick repeat requests).

    | What came back | Line | Hover hint |
    | --- | --- | --- |
    | 1xx–4xx | Opens · 403 · 182 ms | Opens. The site answered HTTP 403 in 182 ms. Any answer, 403 included, means Raasta got through. |
    | 5xx (amber) | Site error · 503 | The site answered HTTP 503: it has a problem of its own. Raasta got through, so this counts as open. |
    | `Blocked`: TCP connected, then a curl error | Connection cut | Doesn't open: the connection was cut after it started. Another method may open it. |
    | `DnsSpoofed`: the system resolver's address failed, and a DoH address gets through | DNS block | Doesn't open: your provider gives a false address for this site. No method can fix this. |
    | `Unreachable`: no TCP connection, while other test sites connect (which rules out No internet) | No connection | Doesn't open: no connection at all. The site may be down, or its address is blocked. No method can fix this. |

  - **A 5xx counts as through** for every rule (ranking, health, fallback), because the
    method did its job. Raasta doesn't switch methods over a site's own error.
  - **Down or blocked:** from one PC, Raasta can't tell a site that's down from a blocked
    address, so the hint names both and doesn't call it permanent. A site that's down
    comes back on its own at the next check.
  - **No answer still fails**, like any other site. Raasta decides from its own probes
    (`Outcome`), never from a list.
  - Under 2 of 3 (D-j), the reason shown is the one seen in at least 2 of the 3 probes. A
    mix of reasons shows "Doesn't open".
  - The method line counts every site: "Opens 8 of 11".
  - *Cost:* while a DNS-blocked, unreachable or down site is in the list, every search and
    fallback walk tries all 33 methods and ends in "No method works". The tile says why,
    and removing the site fixes it. *Alternative not taken:* leaving the site out of the
    pass rule automatically (owner: no, the rule may hold elsewhere in the world).
  - *Code:* `Outcome::Through` already carries `code` (probe.rs). The health result passes
    it and the reason through to the tile.
- **Mock cleanup** (owner, 2026-12-14).
  - **Gone:** the "On the screen, to scale" section, the "Full ranking" switcher (the
    reminder setting covers it), the Switched and Trouble-switching-off states, the "Ready"
    setup step, every bubble style and its code, and the old round-4 notes.
  - **Simplified:** the screens are now Normal and Small (compact, with Preferences
    maximized), and the Preferences sizes are Narrow and Wide. The "Windows accent"
    switcher shows only while the setting is on.
  - **Now:** 16 states. The page opens on First start, and the demo catalogue has 33
    methods.
- **One mock** (owner, 2026-12-14). [raasta-ui.html](ui/raasta-ui.html) is the only mock.
  It already carries these changes, and it's the standard for the build and its audit.
  The version before them is in git (`7c953e0`).

### Small calls

- The quick start walks the list even if "Switch automatically" is off: it's the first
  start, and nothing has been chosen yet (the default is on anyway).
- The quick start's check is the connect check (every test site, 3 probes each, 2 of 3 to
  open, D-j). Its
  baseline (no bypass) runs first, and No bypass needed and No internet end the way they
  do today.
- If no method opens every test site, the walk ends in *Trouble, all failing* (A5), where
  Best method always carries its dot (D-f, D-k).
- With no full ranking yet, the method order is catalogue order (PTCL first), and
  Preferences lists the methods unranked. `state.toml` gets `quick_start = true`, so the
  driver notice doesn't come back at the next launch.
- Moving the group in `strategies.toml` is how PTCL comes first. Catalogue order is only
  the last rank tiebreak, and PTCL is the group proven on our line (A12).
- The driver notice stays (a panel since D-f): A2 requires it before the first start, and the
  installer doesn't mention the driver. Only its last sentence changes, because the files
  usually come with the installer now.
- Calls made in the build (2026-12-14):
  - **Find the best method** unpins any pin first, so the search ends on its winner.
  - "Checking the files" stays up while the quick start's baseline runs; Setting up
    follows when the walk starts.
  - Untested rows in **Choose ▾** show no detail, in a third group with no heading.
  - A cancelled search doesn't set `last_rank`, so the reminder stays due.
  - Work that arrives while the engine is busy waits in the queue instead of being
    dropped (the quick start relied on it).
  - `state.toml` keeps `method`, the method the quick start or a walk landed on, so QS5
    holds across launches before any ranking.
- The time estimate goes from "5–8" to "5–10 minutes" everywhere (owner's figure, and
  slow lines take longer).

## The main window

*Superseded by D-f and D-k (2026-12-14): the driver notice, setup and errors are panels, and
nothing has a bubble. UI-SPEC's state table is the current one. Kept for the record:*

| State | Grey line | Bar | Bubble |
|---|---|---|---|
| Driver notice | — | — | info · Raasta needs a network driver · "…Some antivirus apps warn about it. Nothing changes until you continue." · **Continue**, **Not now** |
| Setting up: checking | Checking the files | button arc, indeterminate | — |
| Setting up: downloading (repair only) | Downloading the engine · 3.1 of 9.9 MB | button arc | — |
| Setting up: quick start | Finding a method that works · 3 tried | button arc, out of 33 | — |
| Errors (Couldn't download, Antivirus, Damaged) | as today | — | as today, with Retry |
| Off, Connected | as today | — | as today; under it the three icon buttons (D-k), with the reminder dot when a search is due |

Gone from the first start: the "Only this once, about 5–8 minutes" box, its step list and
the thin bar. *Searching* keeps its bar and its bubble.

## Acceptance lines

- **QS1** First start: after **Continue**, the window shows only "Setting up", one grey line
  ("Checking the files", then "Finding a method that works · 3 tried"), and progress on the
  setup ring (D-f: a panel with an 88 px ring). There's no bubble and no thin bar. Errors
  show their panels, with Retry. (Amended 2026-12-14 by D-f.)
- **QS2** The first method tried is the first PTCL method.
- **QS3** The first method that opens every test site is kept, and the state is
  **Connected**. No ranking runs.
- **QS4** If none does: *Trouble, all failing*.
- **QS5** That method stays in use across launches until a health check fails (A6). Then
  fallback walks the list (A5). There's no ranking without the user.
- **QS6** The main window's **Find the best method** icon button (D-k) carries an accent
  dot **only when a search is due**, in Off and Connected (Some fail included). The rule
  comes from a new setting in Preferences › General: **Remind me to find the best method**
  ("When Raasta hasn't been used for a while"), with Always / After 7 days / **After 15
  days** (default) / After 30 days / Never. It's stored as `remind_days` in `config.toml`
  (0 = always, none = never).
  - **Always:** always shown.
  - **After N days:** shown when no full ranking has finished yet (`last_rank` is empty,
    as after a quick start), or when Raasta hasn't been used for N days or more.
    `state.toml` keeps `last_used`, the date of the last launch or Connect, and the check
    compares it with today at launch.
  - **Never:** hidden, except when every method has failed (state 8), where it's the
    only fix.

  The dot means due; the button itself is always there (D-k). It's disabled with no test
  sites (A7) and in every state where a search can't start. (Owner, 2026-12-14.)
- **QS11** **Some fail** (Connected, some test sites don't open) has no bubble. Under
  "Connected" there's a grey line, "Some test sites don't open ›". Clicking it opens
  Preferences, scrolled to the test-site tiles, where each site shows whether it opens.
  The tray stays amber. Try again goes, because health checks retry on their own (A6).
  (Owner, 2026-12-14.)
- **QS7** It opens the existing **Find the best method?** dialog, reworded:
  - From On: "Raasta tests 33 methods, about 5–10 minutes. Meanwhile blocked sites won't
    open, and other sites may drop for a few seconds now and then. Raasta turns back on
    with the best one when it finishes."
  - From Off: "Raasta tests 33 methods, about 5–10 minutes. Other sites may drop for a few
    seconds now and then. Raasta stays off afterwards."
  - Buttons: **Find the best method** / Cancel. The count comes from the catalogue.
- **QS8** RAM stays within D1 (nothing new runs).
- **QS10** Connected and Off show no line under the state. The main window is 360 wide, its
  height fits the content (at most 520, or 420 compact), and its bottom edge stays put
  when the height changes.
- **QS9** The accent is crimson (`#c8324b` light, `#f27a8c` dark) until **Use the Windows
  accent colour** is turned on. It's stored as `system_accent = false` in `config.toml`,
  applies at once to both windows and the tray badge, and survives a restart.

## Target files

- [data/strategies.toml](../../../data/strategies.toml): the PTCL group moved to the top.
- [crates/raasta-app/src/controller.rs](../../../crates/raasta-app/src/controller.rs):
  `setup` ends in `quick_start()` (refresh_ranking with no results, which gives catalogue
  order, then `connect(None)` with the walk forced on), not `find_best(true)`. The
  `first` arm of `find_best`/`rank_end` goes.
- [crates/raasta-core/src/chain.rs](../../../crates/raasta-core/src/chain.rs): a way to walk
  on failure during the quick start whatever `fallback` says.
- [crates/raasta-core/src/state.rs](../../../crates/raasta-core/src/state.rs): the
  `quick_start` flag. The launch check treats it like `last_rank` for skipping the driver
  notice.
- [crates/raasta-app/src/view.rs](../../../crates/raasta-app/src/view.rs): `front()` gives
  the setup states no message and no thin bar (the arc keeps `progress`). `setup_msg` and
  the step list go. `SetupRank` becomes the QS1 line. `Front` gets `can_find_here: bool`.
  The driver text and the dialog text change.
- [crates/raasta-app/ui/main.slint](../../../crates/raasta-app/ui/main.slint): the three
  icon buttons under the state, with the dot (D-k), and no ≡ in the title bar. The ThinBar
  shows only on Searching. The InfoBar step list goes if nothing else uses it.
- [crates/raasta-core/src/config.rs](../../../crates/raasta-core/src/config.rs):
  `DEFAULT_TEST_SITES` becomes the 8 sites of D-l.
  [domains.rs](../../../crates/raasta-core/src/domains.rs) `short_name` gets their names.
- [crates/raasta-scan/src/probe.rs](../../../crates/raasta-scan/src/probe.rs) and the
  health result: a per-site reason (DNS block, can't be reached, or plain) from the 2-of-3
  outcomes, passed to the tile text (D-m).
- [crates/raasta-app/ui/theme.slint](../../../crates/raasta-app/ui/theme.slint): `accent`
  and `on-accent` pick crimson (by light or dark) unless `system-accent`, else
  `Palette.accent-*` as today. The `prefs.slint` General card gets the switch, and the
  `config` gets `system_accent`.
- Docs: BRAND.md's rule and spec §The screens change for D-c. The spec gets D11, and A2/A7 are amended (with the 2026-12-13 "Re-rank moves off
  Home" call noted as reversed). UI-SPEC's "First start", Off/Connected rows and the
  dialog change. The mock [raasta-ui.html](ui/raasta-ui.html) already has every change
  here.

## Tests

- **keep** chain: a quick-start walk with fallback off still walks to the first passing
  method, and stops there. Guards QS3. Without it, a first start with switching off would
  stop on a broken method.
- **keep** chain: with no ranking, `order()` is catalogue order. Guards QS2 and QS5.
- **keep** state: `quick_start = true` with no `last_rank` skips the driver notice and
  starts no ranking. Guards QS5.
- **keep** rank: a site through in 2 of 3 rounds passes, one through in 1 of 3 fails the
  method, and a site that opened without Raasta but gets through in only 1 of 3 still
  fails it. Guards D-j and A7. Without it, the rule could drift back to 2 of 2 and fail
  working methods.
- **keep** chain: a health check with 2 of 3 through keeps the method, and with 1 of 3 it
  falls back, in a single check. Guards D-j. Without it, a flaky probe could switch away
  from a working method, or a broken one could stay for an extra hour.
- **keep** the reason for a site that doesn't open: 2 of 3 `DnsSpoofed` → DNS block;
  2 of 3 `Unreachable` with another site through → can't be reached; all sites
  `Unreachable` → No internet, not a site reason; mixed → plain. The site still fails
  either way. A 503 counts as through and reads "Site error". Guards D-m. Without it, an
  address block could read as No internet, a fixable site could be called unfixable, or a
  site's own outage could switch methods.
- **keep** view: the setup states give no message and no thin bar, and the Find icon button is
  enabled in Off and Connected only, with its dot only when a search is due. Guards QS1 and QS6, which a later UI change could
  silently undo.

## Execution

Three parallel tasks, then one. `spec-lines` (docs only), `core` (raasta-core, raasta-scan,
data) and `slint` (ui/*.slint except types.slint) have disjoint write sets. `app` (view.rs,
app.rs, controller.rs, tray.rs, main.rs) consumes both contracts below and is built by the
orchestrator, starting alongside wave 1 and compiled once it lands.

### Pinned: core API (`raasta_core`, `raasta_scan`)

- `raasta_core::verdict` (re-exported at the crate root):
  - `enum Verdict { Opens { code: u16, tls_ms: u32 }, Cut, DnsBlock, NoConnection, Fails }`,
    `Clone, Copy, Debug, PartialEq, Eq`, with `fn opens(&self) -> bool`.
  - `fn opens(outcomes: &[Outcome]) -> bool`: true when `through * 3 >= n * 2` and `n > 0`
    (2 of 3; 1 of 1 for a single baseline probe).
  - `fn verdicts(probes: &[(String, Outcome)]) -> Vec<(String, Verdict)>`: per site, in
    first-seen order. `Opens` carries the code of the last probe that got through and the
    median TLS time of those that did. A site that doesn't open gets the reason seen in at
    least 2/3 of its probes: `Blocked` → `Cut`, `DnsSpoofed` → `DnsBlock`, `Unreachable` →
    `NoConnection` only when another site's probe in the same list was not `Unreachable`.
    Anything else is `Fails`. A 5xx is `Opens` (the view shows it as Site error).
- `rank::result`: a site fails when `!opens` over its probes; `pass` = no failed site.
  `runner::ROUNDS = 3`. The ranking baseline stays one round.
- `runner::health(prober, sites)`: 3 rounds, one after another, each parallel across sites;
  `outcomes` holds 3 entries per site. `no_internet` as today.
- `chain`:
  - `pub const NO_METHOD: &str = "none"` (the None pin, D-h) and `Conn::NoMethod`.
  - `Chain.unranked: bool` (pub): no full ranking yet, so every method in `ranked` is a
    candidate for the walk, in order (QS2, QS5). With it false, only passing ones are.
  - `connect(prefer)`: with `pinned == NO_METHOD` it sets `NoMethod`, clears `failing`, and
    returns `None`; nothing runs.
  - `quick_start() -> Option<String>`: the first of `order()`, state `Connecting`; a failed
    check walks whatever `pinned` and `fallback` say; landing ends `Connected` (not
    `Switched`); no method opens → `Trouble { all_failing: true }` (QS3, QS4). The force
    ends at landing, `connect` and `disconnect`.
  - `check(outcomes)`: one check decides (D-j). Per test site in `outcomes`, `opens` over
    its probes; `failing` = the test sites that don't. The `misses` counter goes. Ignored in
    `Off` and `NoMethod`. Everything else (No internet, Unchecked, walks, pins) as today.
- `state::State`: `quick_start: bool`, `last_used: Option<String>` (ISO date), and
  `fn set_up(&self) -> bool` (`last_rank.is_some() || quick_start`).
  Added 2026-12-14 in the build: `method: Option<String>`, the method Raasta last landed
  on; Connect starts it until a full ranking finishes and clears it (QS5 across launches).
  `state::remind_due(remind: Option<u32>, last_rank: Option<&str>, last_used: Option<&str>, today: &str) -> bool`:
  `Some(0)` always; `None` never; `Some(n)`: no `last_rank`, or `last_used` absent or n or
  more days before `today` (ISO dates, no date crate).
- `config::Config`: `DEFAULT_TEST_SITES: [&str; 8]` (D-l order: google, youtube, discord,
  x, wikipedia, archlinux, deviantart, proton); `CHECK_MINUTES = [15, 30, 60, 120, 180]`,
  default 60, any other loaded value becomes 60; `REMIND_DAYS = [Some(0), Some(7), Some(15),
  Some(30), None]`, field `remind_days: Option<u32>` default `Some(15)`, stored as a number
  or `"never"` (2026-12-14: TOML has no null, so "none = never" is the string `"never"`),
  any other loaded value becomes `Some(15)`; `system_accent: bool` default false.
- `domains::short_name`: Google, YouTube, Discord, X, Wikipedia, Arch Linux, DeviantArt,
  Proton.

### Pinned: the windows ([types.slint](../../../crates/raasta-app/ui/types.slint) holds `Front`, `Panel`, `Tile`, `MethodRow`)

- `MainWindow`: `in forced-scheme, compact, scale, system-accent: bool, front: Front,
  prefs-open: bool`; `in-out dialog`; callbacks `button-pressed()`, `action(string)`,
  `dialog-result(string, bool)`, `minimize()`, `close-window()`, `drag()`,
  `fit-changed(length)`. The ≡ button and `open-preferences` go. `action` ids: `continue`,
  `not-now`, `retry`, `set-up`, `stop`, `cancel-search`, `tests`, `add-tests`, `find`,
  `prefs`. The window is 360 wide; its height is its content's preferred height, capped at
  520 (420 compact); `fit-changed(h)` fires when that height changes, and Rust moves the
  window so its bottom edge stays put.
- `Theme.system-accent` (in, set by each window): `accent` = `Palette.accent-background`
  when on, else `#f27a8c` dark / `#c8324b` light; `on-accent` = `Palette.accent-foreground`
  when on, else `#000000` dark / `#ffffff` light. `Tray` gets `in property <bool>
  system-accent` and the same two colours.
- `PrefsData` changes: `check-index` into 15/30/60/120/180 min ("15 minutes", "30
  minutes", "1 hour", "2 hours", "3 hours"); `in remind-index` + `set-remind(int)` (Always,
  After 7 days, After 15 days, After 30 days, Never); `in system-accent` +
  `set-system-accent(bool)` (PrefsWindow also drives `Theme.system-accent` from it); `in
  can-check` + `check-now()`; `in none-pinned`, and `pick-method(-1)` picks None; `in
  search-line: string` ("" = not searching) + `in search-progress: float` +
  `cancel-search()`; `in-out show-tests: bool` (Rust sets it, the UI scrolls the tiles into
  view and resets it).

## Verification

- `cargo fmt --check`, `cargo test --workspace --locked`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo build --release`.
- On a real PC on PTCL, with `state.toml` deleted:
  - time from Continue to Connected (should be under a minute), and the screen shows one
    grey line, no box;
  - relaunch: no driver notice, same method, no ranking;
  - press the Find icon button: the dialog wording, then a full ranking and a switch to the best.
- `scripts/measure-ram.ps1` (QS8).
- A fresh agent runs the UI audit with AUDIT-PROMPT.md.

## Open questions

- None. ("15 days" means since Raasta was last used, confirmed by the owner, 2026-12-14.)
