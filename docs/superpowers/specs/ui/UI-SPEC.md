# Raasta UI spec

This is the build reference for Raasta's screens: the written version of the approved
mock, [raasta-ui.html](raasta-ui.html). Open the mock to see it. Build from this file.
Where the two differ, this file wins; report the difference.

- **Product rules** (acceptance lines A1–A20) are in the spec,
  [../2026-12-13-raasta-tray.md](../2026-12-13-raasta-tray.md).
- **How to check the built UI:** [AUDIT-PROMPT.md](AUDIT-PROMPT.md).
- **Brand:** [../brand/BRAND.md](../brand/BRAND.md).
- **Why it looks this way:** [history/](history/). Don't reopen settled questions
  without the owner.

## Principles (the owner's, binding)

1. A non-technical person sees **one giant Connect button and its state**, and nothing
   else they must understand. The model is Cloudflare WARP's main window.
2. Everything else is behind **≡ → Preferences**, for people who go looking.
3. **No feature, card, hint or statistic that isn't listed here.** "It fills space" is
   never a reason.
4. **Plain words.** The UI says "method", never "strategy". There's no jargon (PID,
   checksum, file names) in the main text; technical detail goes in expandable
   details only.
5. **Each item is added, checked and removed in the same place.**
6. **Colours come from the system:**
   - The Windows accent: Slint `Palette.accent-background`, as in thinkvision-control.
   - Windows light and dark.
   - The fixed status colours (success, warning, error).
   - Brand crimson only in the logo.

## Windows and sizes

| Window | Size (logical px, × app scale) | Notes |
|---|---|---|
| Main | **360×520, fixed.** No maximize, no resize | Title bar: logo, "Raasta", ≡, minimize, close. |
| Main, compact | **360×420** | Used when the work area is shorter than 520 × scale + 40 (e.g. an 854×480 screen). Same content; the button is smaller. |
| Preferences | min **420×400**, max **1000×900**, resizable, no maximize button | Its own window, opened by ≡ and freed on close. Opens filling the work area when that's under 560 px tall. |

- Windows display scaling applies on top: 360×520 at 150% is 540×780 physical px.
- **App scale (A20):** 0.9×, 1× (default), 1.1×, 1.25× or 1.5× multiplies all sizes. A
  choice whose main window wouldn't fit the work area is disabled, showing "(too big for
  this screen)". Secondary text never goes below 12 px at 0.9×: clamp it.

## Main window

From top to bottom:
1. The title bar.
2. The **giant round button**, at a fixed position (it never moves when a message
   appears). It has a power glyph and a small label under the glyph.
3. The **state**, 20 px semibold.
4. **One line**, 14 px secondary.
5. An optional thin **progress bar**.
6. One **message slot**, shown only when the state lists one.

Nothing else.

**Button looks:**
- `off`: neutral, label "Connect".
- `on`: accent fill, label "Disconnect".
- `busy`: accent ring with progress, label "Cancel".
- `busydis`: busy look, disabled: the ring keeps its progress, and the glyph and label are
  drawn in the disabled text colour, so it doesn't look clickable. (Decided 2026-12-13
  after the UI audit; the mock's grey button is the older look.)
- `dis`: greyed and disabled, label "Connect".

**Message kinds:**
- `info`: neutral.
- `warning`: amber.
- `error`: red.

Each message has a title, optional text, and up to two buttons (the first is the accent
button).

### States (exact text)

`<sites>` means the blocked test sites' short names joined with "and" (for example
"DeviantArt and X"). If none are blocked, it's "Your sites".

| State | State text | Line | Button | Message (kind · title · text · buttons) | Tray badge · tooltip |
|---|---|---|---|---|---|
| Off | Off | Turn on to open `<sites>` | off | — | × grey · Raasta · Off |
| Connecting | Connecting… | *(empty)* | busy | — | – accent · Connecting |
| Connecting, falling back | Connecting… | Trying another method | busy | — | – accent · Connecting |
| Connected | Connected | `<sites>` open | on | — | ✓ green · Connected |
| Connected, some sites fail | Connected | `<sites that open>` open | on | warning · Not all your test sites open · "`<names>` doesn't/don't open with this method" · **Try again** (becomes "Checking…", then the text starts "Checked again: …"), **Find the best method** | ! amber · Connected, some sites don't open |
| Switched | Connected | `<sites>` open again · method switched | on | — (the tray notification names the new method) | ✓ green · Connected |
| Trouble, all failing | Sites don't open | `<sites>` is/are blocked again | on | warning · Your provider may have changed how it blocks · None of the methods that worked open your sites now. · **Find the best method** | ! amber · Sites don't open |
| Trouble, switching off | Sites don't open | DeviantArt is blocked again | on | warning · Automatic switching is off · Raasta is waiting for you before it changes the method. · **Try the next method** | ! amber · Sites don't open |
| No internet | No internet | Raasta will try again when you're back online | on | info · No internet connection · Check your Wi-Fi or cable. Raasta last worked at 18:44. | × grey · No internet |
| Searching | Searching… | 17 of 40 methods tested · about 4 min left (+ bar) | busydis | info · Protection is off while it searches · From On: "Raasta turns back on with the best method." From Off: "Raasta stays off afterwards." · **Cancel** | – accent · Searching |
| Conflict | Can't connect | Another bypass app is running | dis | error · zapret2-gui is running · Raasta can't start while it does. · **Stop it for me** + link "How to stop it yourself", which expands to "In Task Manager, open Details, select **winws.exe** and press End task." | ! red · Can't connect |
| Couldn't download | Not installed | Couldn't download the engine | dis | error · Check your internet · Raasta couldn't reach GitHub to download the engine. Nothing was changed. · **Retry** | ! red · Not installed |
| Antivirus | Not installed | Your antivirus removed a file Raasta needs | dis | error · Allow Raasta in your antivirus · Restore the file from quarantine, then press Retry. · **Retry**, with details "The file is WinDivert64.sys, the network driver Raasta uses." | ! red · Not installed |
| Damaged | Not installed | The download was damaged | dis | error · Nothing was changed · Press Retry to download it again. · **Retry** | ! red · Not installed |
| No bypass needed | Not needed | `<all test sites>` already open without Raasta | off, label **Turn on anyway** | info · Your sites already open on this connection · Turning Raasta on won't change anything for them. (no button) | × grey · Not needed |
| No test sites | On | Not checked: no test sites | on | warning · Add a test site so Raasta can check it's working · **Add test sites** (opens Preferences with the add-tile input focused) | – accent · On (not checked) |
| Not set up | Not set up | Raasta needs the driver to work | dis | **Set up now** only (returns to the driver notice) | × grey · Not set up |

**First start:**
1. **Driver notice.** State "Setting up", button dis. info · Raasta needs a network
   driver · "Raasta uses WinDivert, a free Windows driver, to change how your web
   traffic leaves this PC. Some antivirus apps warn about it. Nothing is downloaded until
   you continue." · **Continue**, **Not now** (Not now goes to *Not set up*).
2. **Downloading the engine · 3.1 of 9.9 MB** (bar). Skipped when the engine files the
   installer put in place all check out (D9, 2026-12-14); the strings don't change.
3. **Checking the files** (indeterminate bar).
4. **Finding the best method · 12 of 40 tested** (bar).

Steps 2–4 share one message: info · Only this once, about 5–8 minutes · "Blocked sites
won't open until it finishes. You can close this window.", with the step list. When it
finishes, the window goes straight to **Connected**, with no "Ready" message.

### Dialogs

- **Find the best method?**
  - From On: "Blocked sites won't open for about 5–8 minutes while Raasta tests 40
    methods. Raasta turns back on with the best one when it finishes."
  - From Off: "Raasta tests 40 methods, about 5–8 minutes. Protection is off while it
    searches. Raasta stays off afterwards."
  - Buttons: **Find the best method** / Cancel.
- **Stop zapret2-gui?** "This ends zapret2-gui's engine. zapret2-gui itself stays
  installed. Then Raasta connects." Buttons: **Stop it and connect** / Cancel.

### Tray

- **Menu:** Connect or Disconnect (greyed with a reason when unavailable, e.g. "stop
  zapret2-gui first"), **Open Raasta**, **Quit**.
- **Icon:** the logo plus a state badge (table above). Tooltip "Raasta · `<tooltip>`".

## Preferences

The cards are in this order: **Method, Sites, General**.
- **Below 900 px wide:** one column.
- **From 900 px:** two columns, Method on the left; Sites and General on the right.
- The site list stays collapsed in both layouts (A17).

### Method

1. **Using:** "Using" (or "Will use" when Off), then the method name, then signal bars
   with a word and time.
   - Speed (A19): 3 bars green "Fast" under 200 ms; 2 bars yellow "A little slow" for
     200–499 ms; 1 bar red "Slow" from 500 ms.
   - When the method misses a test site: grey bars and "Opens 3 of 4".
   - No test sites: "Not checked". Off: "Off".
2. **Test sites:** tiles in a 2-column grid. Each tile has the short name, a status mark,
   a result, and a **× on the tile** that removes it. The last tile is **+ Add**; it
   turns into an input ("A site, like www.reddit.com") with Add and cancel.
   - **Opens with Raasta:** a filled dot in the speed colour, "Opens · 182 ms" in that
     colour.
   - **Opens without Raasta:** a hollow neutral dot, "Opens without Raasta · 340 ms"
     (the time in the speed colour).
   - **Blocked:** a red **✕** icon (never a dot), "Blocked · **Find the best
     method**". The second part is a link that opens the Find dialog. It reads plain
     "Blocked" when a search can't start.
   - **Other:** "Checking…" (right after Add, or during Try again), "Being tested"
     (during a search), "Not checked yet" (before setup).
   - **No test sites:** "Add a test site so Raasta can check it's working.", with
     **Restore default sites**.
   - The defaults are `www.deviantart.com`, `x.com`, `www.youtube.com` and `discord.com`,
     shown as DeviantArt, X, YouTube and Discord. Other sites show their domain.
3. **Find the best method** (accent) and **Choose ▾**. Under them: "Finds the method that
   opens all your test sites, then picks the fastest."
   - **Choose ▾** is a dropdown of every method in rank order, in two groups: "Open all
     your test sites (n)" and "Don't open all of them (n)". A group's heading is hidden
     when the group is empty.
   - Each row shows the name, signal bars and the time in the speed colour, or "Opens 3
     of 4 · X blocked".
   - **Every row can be picked.** Picking pins the method, and the card shows "Pinned ·
     **Unpin**".
   - Picking a failing method shows the inline note "This method doesn't open X." with
     **Keep** / **Undo**.
   - The dropdown opens upward when there's more room above.
4. **Switch automatically if it stops working:** a switch, on by default.
   - While a method is pinned, it's off and disabled, with "Off while a method is
     pinned".
   - Unpinning restores the previous value.

### Sites (A14)

- **Mode:** a segmented control, **[All sites except these | Only these sites]**. The
  default is All sites except these.
- **The line under the mode:**
  - except: "Raasta works on every site. Add a site here if it breaks with Raasta on."
  - only: "Raasta opens only the sites in your list. Everything else is untouched."
  - Then a second line: "Each mode keeps its own list."
- **The list:** collapsed, with a globe icon. Its header is "Leave these alone (n)" or
  "Your sites (n)". Rows show **only the domain**, each with a remove ×. Below the rows:
  an input and **Add**. The placeholder is "A site that breaks with Raasta on" (except)
  or "Add a site, like www.example.com" (only).
- **When empty:**
  - except: "Nothing here. Raasta works on every site."
  - only: "No sites yet. Add one that's blocked for you."
- **In "Only these sites":** the blocked test sites appear in the list as "added
  automatically (test site)", with no ×. Their tiles in Test sites stay as they are, × and
  all; removing one there removes it from the list too. (Clarified 2026-12-13.)
- **Add rules:**
  - A pasted URL is cut down to its domain.
  - A duplicate shows a note in the row: "Already in your list." Input that isn't a site
    shows "That doesn't look like a site." The same two notes apply to the add-tile input
    in Test sites. (Wording added 2026-12-13: UI-SPEC asked for a note but gave no text.)
  - A test site can't be added to "Leave these alone": "This is one of your test sites.
    Remove it there first."
  - Each add or remove shows "Applying…", then "Applied".

### General

- **Start with Windows:** a switch, off.
- **Check every:** 1 minute, 5 minutes (default), 15 minutes or 30 minutes.
- **Size of Raasta:** "Makes the text and windows bigger or smaller."
  - The choices are the scales above.
  - Picking a new value shows **Apply** and "Raasta's windows will reopen at the new size.
    The connection stays on."
  - Picking the original value again hides Apply.
  - Apply reopens Raasta's windows at the new scale; the engine keeps running. Plan Q5
    decides whether it can be instant.
- **Open config folder** (chevron).
- **About Raasta:** "Version <the Cargo version> · GPL-3.0" (for example "Version 0.0.1 ·
  GPL-3.0"). It expands to the credits (zapret2,
  WinDivert, zapret2-gui data, kinlay0, Sluis, thinkvision-control).

## Not in the app (decided; don't add)

- Activity log, traffic graph or statistics.
- Ranked tables or a Methods page.
- Tabs, a navigation pane or a dashboard.
- Wide layouts for the main window.
- A "Check now" button.
- Two simultaneous site lists.
- Hide-able cards.
- Shadows or pulsing animations (Slint software renderer).

## Where the mock differs (UI-SPEC wins; don't re-flag)

- The mock has a consent line under the driver notice; UI-SPEC has none.
- The mock shows an indeterminate bar under Connecting; UI-SPEC has none.
- In some-fail, the mock gives the accent to Find the best method. UI-SPEC gives it to the
  first button, Try again.
- The mock draws `busydis` as a grey button (see Button looks).

## Mock-only data (not product facts)

Invented for the mock:
- the timings (182, 620, 340 and 71 ms);
- "17 of 40", "3.1 of 9.9 MB" and "18:44";
- methods 8–40, named "catalogue method N";
- the example list entries (hbl.com, nadra.gov.pk, meezanbank.com, the wixmp host).

The real values come from the engine and the catalogue.
