# Brief: Raasta UI mocks

## Round 4 (supersedes rounds 1–3 where they differ): a new structure

Read first:
1. [ROUND-4-DIRECTION.md](ROUND-4-DIRECTION.md): the structure, Clash Verge inspiration
   and the one-list model.
2. [FLAWS.md](FLAWS.md): the round 3 section.

Build **`raasta-r4.html` from scratch**. Don't start from the variant-A files: the
structure is new.

**Reuse from `variant-a-r3.html`:**
- the Fluent tokens and the theme and accent switchers (with per-accent contrast shades);
- the tray drawing and menu;
- the state wording that the owner didn't object to;
- the working Add and Remove logic and domain clean-up.

**Logo:** use the winding-road tile from [../brand/logos.html](../../brand/BRAND.md)
(the `road` mark) in truck-art crimson. Main `#c8324b`, deep `#5e1020`, tint `#f8dde2`.
Use it in the title bar and as the tray icon (with a small state badge). The brand
colour is for the logo only. The UI accent follows Windows.

**Owner decisions (2026-12-13):**
- **Fixed-size window, no maximize.** The main window is 360×520 logical px.
  - When the screen's work area is under 560 logical px tall (480p), switch to a
    **compact** 360×420 layout: a smaller button, the same content.
  - Draw the title bar with minimize and close only.
- **The front is one giant round Connect button** (WARP style). It uses the accent when
  On. The state sits under it in 20 px, with one line naming the sites ("DeviantArt
  and X open"). Below that is one message slot, only when there's something to act on
  (conflict: Stop it for me; no bypass needed: Turn on anyway; trouble: Find the best
  method; setup steps and errors; no internet).
  - Top-left: logo and "Raasta".
  - Top-right: the ≡ button.
  - **Nothing else.**
- **≡ opens Preferences in its own resizable window** (owner change, 2026-12-13).
  - Minimum 420×560, with maximize.
  - One column below 900 px; from 900 px, two columns (Sites | Method + General).
  - Content capped at 1200 px and centred.
  - Three cards:
  1. **Sites.**
     - A segmented control: **[All sites except these | Only these sites]**. The
       default is **All sites except these**.
     - One line under it describes the selected mode (wording in DIRECTION §3).
     - Then **one list**, collapsed. Its title follows the mode: "Leave these alone (n)"
       or "Your sites (n)". It has Add and a remove button on each row.
     - In "Only these sites", the blocked test sites appear in the list, marked
       "added automatically (test site)".
  2. **Method.**
     - "Using: <method>", with signal bars and words ("Good · 182 ms").
     - **Find the best method**, with the rule under it: "Finds the method that opens all
       your test sites, then picks the fastest."
     - **Choose ▾**, a dropdown of the ranked methods (name, signal bars, "Opens all 4"
       or "Opens 3 of 4 · X blocked"). Picking one pins it, and "Pinned · Unpin" shows
       on the card.
     - **Test sites** as compact tiles (Clash Verge's website-tests idiom). Each tile
       shows the site name, a status dot and its result ("Opens · 182 ms", "Opens
       without Raasta", "Blocked"), and has a **remove ×** on the tile itself, plus a
       "+" tile that turns into an input.
     - **One rule: each site is added, checked and removed in the same place.**
     - "Switch automatically if it stops working", a switch.
  3. **General.** Start with Windows; check every N min; Open config folder; About
     Raasta (version, GPL-3.0, credits).
- **No** Activity, tables, tabs, nav pane, wide layouts or dashboard.
- **"Method"** in the UI, never "strategy".

**States (state switcher):**
- First start: driver notice, downloading, verifying, finding the best method, ready.
- Off, Connecting, Connecting while falling back, Connected, Switched, Trouble (all
  failing), Trouble with switching off, No internet, Searching (protection off, about
  5–8 minutes, Cancel), Conflict (Stop it for me, with a confirmation).
- Setup errors: couldn't download, antivirus, damaged.
- No bypass needed, No test sites (Connect still works; the Method card says "Add a test
  site so Raasta can check it's working" and offers Restore default sites).

**The screen preview (answers the owner's question about how it looks):**
- A "Screen" switcher draws the window **to scale on a screen outline**, so the owner
  sees its real share of the screen.
- Screens: 854×480 at 100% (compact layout, the work area minus a 48 px taskbar),
  1366×768 at 100%, 1920×1080 at 100% and 125%, 2560×1440 at 125%, 3840×2160 at 150% and
  100%.
- The caption gives the window's physical pixel size, e.g. "360×520 logical = 540×780 px
  at 150%".
- Also show the window at 1:1 next to the preview, so the text can be read.

**Self-check before reporting:**
- Every state, light and dark, at least two accents, both window sizes, Preferences
  open and closed.
- Add, Remove, the mode switch, Choose ▾ (pin and unpin), the test-site tiles (add,
  remove, result in place).
- No clipped text, no console errors, and no element that isn't in this brief.

---

## Round 3 (supersedes rounds 1–2 where they differ): variant A only

Read [FLAWS.md](FLAWS.md) (round 2 section) and [UX-AUDIT-r2.md](UX-AUDIT-r2.md) first,
especially "Owner review: wide screens and Connect" §3–4 and the Findings table. Build
`variant-a-r3.html` from `variant-a-r2.html`. Keep its look, tokens, accent and theme
switchers, the tray drawing, the size and state switchers, and everything the audit lists
under "What works and must be kept".

**Owner decisions (2026-12-13):**

- **"Method", not "strategy",** in all UI text: the "Methods" tab, "Find the best
  method", "Using method: PTCL fake (md5)", "Ranked methods".
- **Wide layout = audit proposal (b), plus a dashboard at 2560 px and wider:**
  - Below 640 px: tabs, as now.
  - 640–2559 px: nav pane plus pages, content **top-aligned** (no vertical centring).
  - Home columns by content width: 1 column up to 1099; 2 columns from 1100 (Connect +
    Your sites | the two lists); 3 columns from 1700 (adds Activity).
  - Methods page: column 1 holds Find the best method (with the rule), Test sites and
    Automatic switching. **One** ranked table fills the rest, with a column per test
    site, a speed column and a pin. Rows fill the available height; "Show all" appears
    only when they don't fit.
  - Settings: two columns, top-aligned (it may be short).
  - **From 2560 px wide:** one dashboard. Home's columns sit on the left and the full
    ranked-methods table on the right, filling the screen. The nav keeps Home and
    Settings, and Methods scrolls to the table. Below 2560 nothing technical is on Home.
- **Conflict:** the main button is **"Stop it for me"**. It asks first ("This ends
  zapret2-gui's engine (winws.exe). zapret2-gui itself stays installed."), then
  connects. A secondary link explains how to do it by hand.
- **No test sites:** Connect **still works** with the last ranking. Health checks pause,
  with the note "Add a test site so Raasta can check it's working" and the action
  "Restore default sites". Only Find the best method is disabled.

**My calls (logged in the spec):**

- **Bypassed by default:** the shipped zapret list, the blocked test sites and the user's
  Bypass list. Home names the test sites that open; it never says "blocked sites open"
  without naming them. Health checks also probe the Bypass sites. A failing Bypass site
  shows its own result but doesn't trigger switching.
- **A method that fails a health check** moves down until the next search. Fallback may
  try it again later.
- **Trouble with the button still on:** the last method keeps running, so sites that
  opened stay open.
- **Searching for the best method** turns protection off while it runs (one engine at a
  time). The confirmation says "Blocked sites won't open for about 5–8 minutes".
- **Setup errors:** "Couldn't download" (offline or GitHub unreachable, with Retry),
  "Your antivirus removed a file" (how to allow it, then Retry), and "The download was
  damaged". The driver notice comes **before** the download starts.
- **New state "No internet"**, with the audit's wording.
- **One action, one name:** "Find the best method" everywhere (the search button,
  Trouble's action, the setup step).

**Connect card:** build exactly the audit's §4 spec and state-text table:
- From 640 px wide and 600 px tall: a 48 px shield, a 20 px state, line 1 naming the sites,
  line 2 with the freshness and the method, and a 200×40 Connect/Disconnect button (accent
  only for Connect) that replaces the switch.
- A thin progress bar, no pulsing ring.
- The compact row at 480p.
- **No bypass needed:** the button reads "Turn on anyway" in the standard (not accent)
  style, and there's no extra InfoBar button.
- The card carries the state message, so the separate InfoBar is only for messages too
  long for two lines.

**New Home cards:**
- **Your sites:** each test site and Bypass site with its latest result, in plain words:
  "Opens · 182 ms", "Opens without Raasta", "Blocked".
- **Activity:** plain sentences with times, newest first, scrolling: "18:44 Checked your
  sites: all open", "18:42 Found the best method: 5 of 40 work", "17:10 Turned on".

**Copy fixes from the audit Findings table:**
- Bypass is explained without the words "test sites": "Sites you want Raasta to open.
  Blocked sites from your test list are included."
- Never bypass: "Sites Raasta leaves alone. If a site stops working while Raasta is on,
  add it here." Give feedback when a domain is added.
- Make the mock's numbers consistent: one count (17 of 40), timestamps no later than the
  tray clock, and "about 5–8 minutes".
- Fix the switch's on-colour contrast for the salmon, green and purple accents.
- Wire Add, Remove and Automatic switching so they work in the mock.

**States to support:** every round-2 state, plus No internet, Connecting with fallback,
Trouble with fallback off, and the three setup errors.

**Sizes:** 380 default, 360, 854×480, 1280×720, 1536×864, 1920×1080, 2560×1440 and
3840×2160, in light and dark. Self-check every size in Chrome. Target: 1080p Home no more
than about 45% empty, and Methods under 30%. Measure it and put the numbers in each
frame's caption.

---

## Round 2 (supersedes round 1 where they differ): variant A only

Read [FLAWS.md](FLAWS.md) first. Build `variant-a-r2.html` from `variant-a-tabs.html`,
keeping its look, tokens, accent and theme switchers, and tray drawing.

**The site model (new, three separate things, each explained in one plain line in the
UI):**

| List | Where | What it does | Default |
|---|---|---|---|
| **Test sites** | Strategies tab | The sites ranking and health checks open. There's no separate "control" list: the app checks each site first **without** any bypass and labels it "Blocked by your connection" or "Opens without Raasta". A strategy must open every test site and must not break one that already opened | `www.deviantart.com`, `x.com`, `www.youtube.com`, `discord.com` |
| **Bypass these sites** | Home, collapsed | Extra sites the bypass applies to. Blocked test sites are always bypassed too (say this in its one line) | empty |
| **Never bypass** | Home, collapsed | Sites that always go direct (banks, government) | `www.hbl.com`, `www.nadra.gov.pk`, `www.meezanbank.com` in the populated example |

**Home (non-technical user):** the header and state, the Connect card, and one InfoBar
slot. Then two **collapsed** cards: "Bypass these sites · 2" and "Never bypass · 3". No
ranking, no progress, no "Check now", no strategy list. The state line can name the
strategy in use.

**Strategies tab (advanced user):**
- The **Re-rank** card, with the rule in plain words under the button: "Finds the
  strategy that opens all your test sites, then picks the fastest."
- **Test sites**, collapsed: a count in the header, and when expanded, each site with
  its label (Blocked by your connection / Opens without Raasta), add and remove.
- The **Fallback** switch, the ranked list (pin per row), and the last-ranked time.

**New states (add to the state switcher):**
- **"No bypass needed":** every test site opens without Raasta. Home InfoBar (info):
  "Your test sites already open on this connection. Turning Raasta on won't change
  anything for them." with "Turn on anyway" (connects with the top strategy) and "Edit
  test sites" (opens Strategies with Test sites expanded).
- **"No test sites":** the test list is empty, so ranking can't run. Strategies InfoBar:
  "Add at least one site to rank strategies on."

**Removed:** "Check now" everywhere (window and tray menu; checks are automatic), and
the controls list. The tray menu is Connect/Disconnect, Open Raasta, Quit.

**Every list is collapsed by default:** Test sites, Bypass these sites, Never bypass,
and the ranked list beyond the top 5 ("Show all 40").

**Wide layouts must use the width** (FLAWS 7). Below 640: tabs, as now. From 640: the
left navigation pane. Then cards flow into as many columns as fit, each 360–520 px wide,
filling the width with even gutters (CSS grid `auto-fill`, `minmax(360px, 1fr)`, capped
at 520 per column). Home on wide screens shows the Connect card, Bypass these sites and
Never bypass side by side, **expanded** (there's room). Strategies on wide screens shows
Re-rank and Test sites in one column and the ranked list across the rest. At 4K @100%
there must be no big empty bands: more columns, not wider ones. Keep the 480p rule (the
state and Connect visible without scrolling).

**Copy:** one plain line under each section title says what it's for. No jargon on Home
("strategy" appears only as the name in the state line).

---

# Round 1 brief (still applies unless round 2 changes it)

Spec: [../2026-12-13-raasta-tray.md](../2026-12-13-raasta-tray.md) (read "Acceptance
lines" and "The screens").

## What the app is

A small Windows tray app for **non-technical people in Pakistan** who want to open
blocked sites (DeviantArt, for example) on their ISP (PTCL). One click, like Cloudflare
WARP: press Connect and blocked sites open. Underneath, it runs a zapret2 "strategy"
that it ranked as best on the user's own sites, and it switches to the next one by
itself when one stops working. It must look calm and simple. Power features (ranking,
pinning, excluding sites) are there but stay out of the way.

**The primary action:** Connect / Disconnect.

## Design system (fixed: every variant uses it)

The look of **thinkvision-control**, a sibling app made with Slint (Fluent, Windows 11,
neutral, no Mica):

- **Window:** about 380 × 560 px, resizable down to 360 px wide. A normal Windows title
  bar (draw a simple one: app icon, "Raasta", minimize, maximize and close glyphs).
- **Header** under the title bar: a 32 px app glyph (a shield or gate outline, as inline
  SVG), the title in 20 px semibold, and a 12 px status line under it with a small
  coloured status glyph ("✓ Connected · PTCL fake (md5)").
- **Top tabs** like thinkvision-control: text tabs with a 3 px accent underline on the
  selected one (only where a variant uses tabs).
- **Section titles:** 14 px semibold, 20 px above, 8 px below.
- **Cards:** grouped rows in a card; a 1 px divider between rows in one card; 6 px radius.
  Row: icon on the left, title (14 px) and an optional description (12 px, secondary),
  and the control on the right.
- **Tokens:** use these exact values as CSS variables, light and dark following
  `prefers-color-scheme`, plus a toggle.

| Token | Light | Dark |
|---|---|---|
| window-bg | #f3f3f3 | #202020 |
| layer-bg | #f9f9f9 | #282828 |
| card-bg | #fdfdfd | #2d2d2d |
| card-bg-secondary | #f6f6f6 | #282828 |
| card-stroke | #e5e5e5 | #1c1c1c |
| divider | #00000012 | #ffffff15 |
| control-stroke | #0000001f | #ffffff1f |
| text | #1b1b1b | #ffffff |
| text-secondary | #616161 | #c5c5c5 |
| text-disabled | #0000005c | #ffffff5d |
| accent | **the Windows accent colour** (see below) | same |
| on-accent | follows the accent | same |

- **Accent: never hard-coded.** Like thinkvision-control, the real app takes the accent
  from Windows (Slint's `Palette.accent-background` re-hues to the OS accent), so it
  matches whatever accent the user's system has. In the mock, define `--accent` and
  `--on-accent` once and add a small **accent switcher** next to the state switcher:
  Windows default blue (`#0067c0` light / `#4cc2ff` dark), salmon (`#e8a598` with dark
  text, as on the developer's PC), green (`#107c10`) and purple (`#8764b8`). Every
  accent use reads the variable. Status colours (success, warning, error) stay fixed.
| success-fg / -bg | #0f7b0f / #dff6dd | #6ccb5f / #393d1b |
| warning-fg / -bg | #9d5d00 / #fff4ce | #fce100 / #433519 |
| error-fg / -bg | #c42b1c / #fde7e9 | #ff99a4 / #442726 |

- **Type:** "Segoe UI Variable", "Segoe UI", system-ui, sans-serif. 12 / 14 / 16 / 20 /
  28 px. Tabular figures for numbers.
- **Controls:** Fluent toggle switches (40 × 20, a pill with a knob, accent when on),
  standard buttons (32 px high, 4 px radius, stroke), an accent button for the main
  action, InfoBars (a coloured background with an icon, a title and a message) for
  warnings and errors, and a thin progress bar (3 px) for progress.
- **Icons:** simple 16–20 px outline SVGs drawn inline (Fluent-like). No emoji.
- **The renderer:** this will be built in **Slint with the software renderer**, so keep
  it buildable: flat fills, 1 px strokes, rounded rectangles. No blur, glass, gradients,
  big shadows or complex animation (at most a fade or a progress bar).

## Real content (use this, not lorem ipsum)

- **Bypass these sites** (also the test sites):
  - `www.deviantart.com`: gets through, 182 ms
  - `images-wixmp-ed30a86b8c4ca887773594c2.wixmp.com` (DeviantArt images, the longest
    value: it must truncate or wrap gracefully): gets through, 210 ms
  - `x.com`: gets through, 95 ms
  - one blocked example for the Trouble state: `www.deviantart.com`, blocked
- **Never bypass:** `www.hbl.com` (bank), `www.nadra.gov.pk`, `www.meezanbank.com`
- **Controls** (shown only in Strategies or details, if at all): www.google.com,
  www.youtube.com
- **Strategies (ranked; 40 in total).** Top rows:
  1. PTCL · fake (md5): passed, 4/4 · 182 ms
  2. PTCL · hostfakesplit (md5): passed, 4/4 · 195 ms
  3. kinlay0 · DOUBLE FAKE ALT: passed, 4/4 · 240 ms
  4. PTCL · fakedsplit (md5): passed, 4/4 · 251 ms
  5. kinlay0 · EXP2: passed, 4/4 · 300 ms
  6. kinlay0 · SIMPLE FAKE ALT3: failed, 2/4 · www.deviantart.com blocked
  7. zapret2 · multisplit: failed, 0/4

  The last full ranking was today at 18:42. One row is **pinned** in the pinned example.
- **Settings:** Start with Windows (off), Check every (5 minutes), Fallback to the next
  strategy (on), Open config folder, About and licences (Raasta 0.1.0, GPL-3.0; zapret2
  v1.0.8 by bol-van, MIT; WinDivert 2.2.2, LGPL).

## States every variant must show (a small state switcher at the top of the page, outside the window frame)

1. **First start:** downloading the engine (3.1 of 9.9 MB), then verifying, then
   "Finding the best strategy for your sites" with ranking progress ("12 / 40 ·
   kinlay0 DOUBLE FAKE ALT"). Say plainly that blocked sites may not open during this.
2. **Off:** not connected.
3. **Connecting:** checking sites.
4. **Connected:** all sites get through.
5. **Trouble, switched:** "PTCL fake stopped working, switched to PTCL hostfakesplit"
   (an info or warning InfoBar).
6. **Trouble, all failing:** nothing works, so offer "Re-rank".
7. **Re-ranking:** progress plus Cancel, with partial results filling the list.
8. **Conflict:** "zapret2-gui is running (winws.exe, PID 19188). Quit it first."
9. **Error:** "The engine download didn't match its checksum, so it wasn't installed."
   with Retry.
10. **Empty:** no sites in "Bypass these sites" (explain what to add and why).

Also show the window at **360 px wide** (its narrowest): what wraps or stacks.

## Maximized and full screen (added in round 1: required)

The window opens at about 380 × 560, but the user can maximize it, and that's usually
16:9. Every variant needs a **screen-size switcher** that renders the window maximized at
these **logical** sizes (what the layout sees after Windows display scaling), scaled down
with a CSS transform to fit the page, and labelled with the size, the scale shown and an
example screen:

| Option | Logical size | Typical screen |
|---|---|---|
| Default | 380 × 560 | the normal window |
| 480p | 854 × 480 | old or small screens |
| 720p | 1280 × 720 | 720p, or 1080p at 150% |
| 1080p @125% | 1536 × 864 | the most common laptop setup |
| 1080p | 1920 × 1080 | desktop monitor at 100% |
| 2K | 2560 × 1440 | 1440p at 100%, or 4K at 150% |
| 4K @100% | 3840 × 2160 | 4K with no scaling (worst case for stretching) |

Rules for the wide layout (decide per variant, and make the decision visible):

- **Never stretch text rows across the screen.** Cap readable content (for example at
  640–720 px for lists), or use the extra width for a second pane. Don't leave a lone
  380 px column in the top-left corner.
- Say how the layout responds at each **breakpoint** (for example below 600 px: one
  column; 600–1100: centred column; above 1100: two panes) in a small note under the
  switcher.
- At 480p (only 480 px high), the main action and the state must still be visible
  without scrolling.
- At 4K @100%, text stays at its normal size. Nothing scales up, and the layout stays
  composed with no huge empty bands.
- The state switcher and the accent switcher still work at every size.

## What stays the same in every variant

The tokens, the type, the content above, Connect as the primary action, every state,
light and dark, and the tray menu (draw it once, beside the window: Connect /
Disconnect, Open Raasta, Check now, Quit).

## The one idea each variant tests

- **A: "thinkvision-control tabs" (the safe choice).** The same structure as
  thinkvision-control: header, then top tabs **Home · Strategies · Settings**. Home has a
  Connect card (a large toggle row), then "Bypass these sites", then a collapsed "Never
  bypass" card. Strategies has Re-rank, the Fallback switch and the ranked list with pin
  toggles.
- **B: "One calm page".** No tabs. One big round Connect button with the state under it
  (WARP-like, in Fluent style), then "Bypass these sites". Everything else is
  **chevron rows** at the bottom ("Strategies · 5 passing", "Never bypass · 3",
  "Settings") that open a sub-page with a back arrow. This tests whether a non-technical
  user needs to see anything but the button.
- **C: "Tray flyout first".** The everyday surface is a **compact flyout** above the tray
  (about 360 × 300, like Windows Quick Settings): the state, a Connect switch, and the
  sites with dots. A link opens the **full window** for Strategies, Never bypass and
  Settings (show both surfaces). This tests whether most use is a quick glance from the
  tray.

## Rules for the variant author

- Load the frontend design skill if you have one (`frontend-design:frontend-design`), for
  craft only. This brief wins on the design system, the content and the one idea.
- One self-contained HTML file, with inline CSS, JS and SVG and no network. It must open
  from disk.
- Write only your own file. Don't run git.
- Make the state switcher work (JS swaps the visible state). Make tabs and sub-pages
  clickable.
- No lorem ipsum, no emoji, no gradients or glass.
