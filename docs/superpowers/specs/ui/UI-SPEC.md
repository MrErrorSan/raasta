# Raasta UI spec

This is the build reference for Raasta's screens: the written version of the approved
mock, [raasta-ui.html](raasta-ui.html). Open the mock to see it. Build from this file.
Where the two differ, this file wins; report the difference.

Rewritten 2026-12-14 for the quick start and the lighter main window
([../2026-12-14-quick-start.md](../2026-12-14-quick-start.md)). The version before it is
in git (`7c953e0`).

- **Product rules** (acceptance lines A1–A24, calls D0–D11) are in the spec,
  [../2026-12-13-raasta-tray.md](../2026-12-13-raasta-tray.md).
- **How to check the built UI:** [AUDIT-PROMPT.md](AUDIT-PROMPT.md).
- **Brand:** [../brand/BRAND.md](../brand/BRAND.md).
- **Why it looks this way:** [history/](history/). Don't reopen settled questions
  without the owner.

## Principles (the owner's, binding)

1. A non-technical person sees **one giant Connect button and its state**, and nothing
   else they must understand. The model is Cloudflare WARP's main window.
2. Everything else is one click away, behind the **three icon buttons** under the state:
   Best method, Test sites and Preferences (the gear). For people who go looking. (The ≡
   button is gone, 2026-12-14.)
3. **No feature, card, hint or statistic that isn't listed here.** "It fills space" is
   never a reason.
4. **Plain words.** The UI says "method", never "strategy". There's no jargon (PID,
   checksum, file names) in the main text; technical detail goes in expandable
   details or hover hints only.
5. **Each item is added, checked and removed in the same place.**
6. **Colours** (changed 2026-12-14, D-c):
   - The accent is the brand crimson by default: `#c8324b` with white on it in light
     mode, `#f27a8c` with black on it in dark mode.
   - With **Use the Windows accent colour** on, it's the Windows accent: Slint
     `Palette.accent-background` and `Palette.accent-foreground`, as in
     thinkvision-control. It applies at once to both windows and the tray badge.
   - Windows light and dark, always.
   - The fixed status colours (success, warning, error).
   - Crimson is close to the error red, so no state relies on colour alone: icons and
     words tell them apart.

## Windows and sizes

| Window | Size (logical px, × app scale) | Notes |
|---|---|---|
| Main | **360 wide; the height fits the content, at most 520.** No maximize, no resize | Title bar: logo, "Raasta", minimize, close. When the height changes, the bottom edge stays put above the tray and the window grows upward. |
| Main, compact | **360 wide, at most 420 tall** | Used when the work area is shorter than 520 × scale + 40 (e.g. an 854×480 screen). Same content; the round button is 124 px instead of 168, and the gaps are smaller. |
| Preferences | min **420×400**, max **1000×900**, resizable, no maximize button | Its own window, titled "Raasta Preferences", opened by the gear, the Test sites button or a grey link, and freed on close. Opens filling the work area when that's under 560 px tall. |

- Windows display scaling applies on top: 360×520 at 150% is 540×780 physical px.
- **App scale (A20):** 0.9×, 1× (default), 1.1×, 1.25× or 1.5× multiplies all sizes. A
  choice whose main window (at its 520 or 420 cap) wouldn't fit the work area is
  disabled, showing "(too big for this screen)". Secondary text never goes below 12 px
  at 0.9×: clamp it.

## Main window

The main window has **two layouts and no message bubbles**. It names no sites.

**The round-button layout**, from top to bottom:
1. The title bar.
2. The **giant round button**, 168 px (124 compact), with a power glyph and a small label
   under the glyph.
3. The **state**, 20 px semibold.
4. An optional **grey line**, 14 px secondary. On Searching a small × follows it
   (tooltip "Cancel the search"), which cancels the search.
5. An optional **grey link**, 14 px secondary, with a › chevron after it. It opens
   Preferences scrolled to the test-site tiles (on No test sites, with the add input
   open and focused).
6. The **dock**.

**The panel layout** replaces the button, state, line and link where the round button
can't do anything (driver notice, setting up, Conflict, setup errors, Not set up):
1. The title bar.
2. An 88 px circle: an icon, or during setup a progress ring (it spins when there's no
   progress to show).
   - `info`: the icon in the accent on the card colour.
   - `error`: error red on the error background.
   - `none`: the icon in the secondary text colour.
3. A title, 20 px semibold.
4. One sentence, 14 px secondary, at most 290 px wide.
5. Up to two buttons; the first is the accent button.
6. Conflict only: the link "How to stop it yourself" (see the state table).
7. The dock, except on the driver notice.

**Button widths:** every button on the main window is 136 px wide, centred, with its label
centred. Two sit side by side with an 8 px gap.

**The dock:** three icon buttons in a row, centred, 16 px apart, 24 px below what's above
them (14 compact). Each is a 20 px icon with a 12 px caption under it.

| Icon | Caption | Tooltip and accessible name | Does | Enabled |
|---|---|---|---|---|
| podium | Best method | Find the best method | Opens the **Find the best method?** dialog | In Off, Connected, Some fail and No method works, with at least one test site. Disabled everywhere else, including On with None pinned |
| globe | Test sites | Test sites | Opens Preferences scrolled to the test-site tiles | Always |
| gear | Preferences | Preferences | Opens Preferences. It looks pressed while Preferences is open | Always |

**The reminder dot:** an 8 px accent dot at the top right of the Best method icon, ringed
in the window colour. It shows only while Best method is enabled and a search is due, and
the accessible name then ends in ", recommended". "Due" follows Preferences › General ›
**Remind me to find the best method**:
- Always: always.
- After 7, 15 (the default) or 30 days: when no full ranking has finished yet (as after a
  quick start), or when Raasta hasn't been used (launched or connected) for that many days
  or more.
- Never: hidden.
- In **No method works** it always shows, whatever the setting says: it's the only fix left.

**Button looks:**
- `off`: neutral, label "Connect" (or "Turn on anyway" on Not needed).
- `on`: accent fill, label "Disconnect".
- `busy`: the accent border breathes (1.6 s, still under reduced motion), label
  "Cancel". Connecting.
- `busydis`: Searching. A neutral ring with the search progress drawn on it in the accent,
  no label, disabled: the glyph is drawn in the disabled text colour, so it doesn't look
  clickable. (Decided 2026-12-13 after the UI audit.)
- The old `dis` look isn't used: states where the button can't act use the panel.

### States (exact text)

The tray tooltip is "Raasta · `<tooltip>`". The tray menu's first item is **Disconnect**
in the states marked "on" below, else **Connect**; it's greyed with a reason in brackets
where the last column gives one.

| State | Layout | State text, or panel icon · title · sentence | Line or link | Button, or panel buttons | Tray badge · tooltip | Menu reason |
|---|---|---|---|---|---|---|
| Driver notice (first start) | panel, no dock | shield (`info`) · Raasta needs a network driver · Raasta uses WinDivert, a free Windows driver, to change how your web traffic leaves this PC. Some antivirus apps warn about it. Nothing changes until you continue. | — | **Continue**, **Not now** (goes to Not set up) | – accent · Setting up | setup not finished |
| Setting up | panel | the ring · Setting up · the setup line (see First start) | — | — | – accent · Setting up | setup not finished |
| Off | button | Off | — | off · Connect | × grey · Off | — |
| Connecting | button | Connecting… | — | busy · Cancel | – accent · Connecting | on |
| Connecting, trying another method | button | Connecting… | line: Trying another method | busy · Cancel | – accent · Connecting | on |
| Connected | button | Connected | — | on · Disconnect | ✓ green · Connected | on |
| Some fail (Connected, some test sites don't open) | button | Connected | link: Some test sites don't open › | on · Disconnect | ! amber · Connected, some sites don't open | on |
| No method works (every method that worked fails, switching on or off) | button | Connected | link: Some test sites don't open ›; the reminder dot always shows | on · Disconnect | ! amber · Connected, some sites don't open | on |
| On, no method (None pinned) | button | On | link: No method chosen › | on · Disconnect | – accent · On (no method) | on |
| No internet | button | No internet | line: Raasta will try again when you're back online | on · Disconnect | × grey · No internet | on |
| Searching | button | Searching… | line: 17 of 33 methods tested · about 4 min left, then the × | busydis, no label, progress on the ring | – accent · Searching | searching… |
| Conflict | panel | warning (`error`) · Another bypass app is running · zapret2-gui is running. Raasta can't start while it does. | — | **Stop it for me**; then the link "How to stop it yourself" ("Hide the steps" when open), which expands to "In Task Manager, open Details, select **winws.exe** and press End task." | ! red · Can't connect | stop zapret2-gui first |
| Couldn't download | panel | error (`error`) · Couldn't download the engine · Check your internet, then try again. Nothing was changed. | — | **Retry** | ! red · Not installed | setup not finished |
| Antivirus | panel | error (`error`) · Your antivirus removed a file · Restore WinDivert64.sys from quarantine, then press Retry. | — | **Retry** | ! red · Not installed | setup not finished |
| Damaged | panel | error (`error`) · The engine files are damaged · Nothing was changed. Retry downloads them again. | — | **Retry** | ! red · Not installed | setup not finished |
| Not needed (No bypass needed) | button | Not needed | link: Your test sites already open › | off · Turn on anyway | × grey · Not needed | — |
| No test sites | button | On | link: Not checked: add test sites › (opens the add input) | on · Disconnect | – accent · On (not checked) | on |
| Not set up | panel | shield (`none`) · Not set up · Raasta needs the driver to work. | — | **Set up now** (returns to the driver notice) | × grey · Not set up | setup not finished |

- A method switch by fallback looks like Connected; the tray notification names the new
  method: its title is the method's name and its text "Method switched" (D-d, 2026-12-14:
  the line it used to carry is gone).
- Retry on a setup error starts setup again.

**First start:**
1. **Driver notice** (the first row above). Not now goes to *Not set up*.
2. **Setting up.** The panel's ring and one grey line, with no box, no step list and no
   thin bar:
   - "Checking the files": the ring spins.
   - "Downloading the engine · 3.1 of 9.9 MB": the ring shows the download. Repair only:
     skipped when the engine files the installer put in place all check out (D9).
   - "Finding a method that works · 3 tried": the quick start (D11). The ring shows the
     methods tried out of the catalogue's count.
3. It ends in **Connected**, with the first method that opens every test site, and no
   "Ready" message. If none does, *No method works*. No bypass needed and No internet end
   it as they do on Connect.

### Dialogs

A dialog opens over the window it was asked from (the main window or Preferences). Its
buttons share the footer's width.

- **Find the best method?**
  - From On (any state whose menu item is Disconnect): "Raasta tests 33 methods, about
    5–10 minutes. Meanwhile blocked sites won't open, and other sites may drop for a few
    seconds now and then. Raasta turns back on with the best one when it finishes."
  - From Off: "Raasta tests 33 methods, about 5–10 minutes. Other sites may drop for a
    few seconds now and then. Raasta stays off afterwards."
  - The count comes from the catalogue.
  - Buttons: **Find the best method** / Cancel.
- **Stop zapret2-gui?** "This ends zapret2-gui's engine. zapret2-gui itself stays
  installed. Then Raasta connects." Buttons: **Stop it and connect** / Cancel.

### Tray

- **Menu:** while an update is ready, first **Restart to update to 0.0.3** (added
  2026-12-30; it does what Restart now does); then Connect or Disconnect (greyed with a reason in brackets when unavailable, as
  in the state table), **Open Raasta**, **Quit**.
- **Icon:** the logo plus a state badge (state table). The "–" badge uses the app's
  accent, so it's crimson unless Use the Windows accent colour is on.

## Preferences

The cards are in this order: **Method, Sites, General**.
- **Below 900 px wide:** one column.
- **From 900 px:** two columns, Method on the left; Sites and General on the right.
- The site list stays collapsed in both layouts (A17).

### Method

1. **Using:** a small label, the method name (its group, then its name, e.g. "PTCL fake
   (md5)"), then signal bars with words.

   | When | Label | Name | Bars and words |
   |---|---|---|---|
   | Connected, all test sites open | Using | the method | Speed (A19): 3 bars green "Fast · 182 ms" under 200 ms; 2 bars yellow "A little slow · N ms" for 200–499 ms; 1 bar red "Slow · N ms" from 500 ms |
   | Some fail | Using | the method | grey bars, "Opens 6 of 8" (it counts every test site) |
   | No method works | Using | the method | in red: "Doesn't open your sites" |
   | Connecting | Using | the method being tried | grey, "Checking…" |
   | No internet | Using | the method | grey, "No internet" |
   | No test sites | Using | the method | grey, "Not checked" |
   | Off, Not needed, Conflict | Will use | the method | grey, "Off" |
   | Searching | Using | None while searching | grey, "Searching" |
   | First start, setup errors, Not set up | Using | No method yet | grey, "Available after setup" |
   | None pinned | Using | None | grey, "No bypass" |

   - While a method (or None) is pinned: "**Pinned** · Unpin" under the name.
   - Picking a method that doesn't open every test site shows the note "This method
     doesn't open X." with **Keep** / **Undo**. None shows no note.
2. **Test sites:** the label "Test sites", with **Check now** to its right: a small
   refresh icon button (tooltip "Check now", accessible name "Check the test sites now").
   - Check now probes every test site once (3 probes each, 2 of 3 to open). The tiles show
     "Checking…", then their result. During setup, and when Off, it checks without a
     bypass. It's disabled while connecting, while searching and with no test sites.
   - Tiles sit in a grid (two columns in the narrow window). Each tile has a mark, the
     short name (the domain is its tooltip), one result line and a **× on the tile**
     (tooltip "Remove `<domain>`") that removes it. The last tile is **+ Add**; it turns
     into an input ("A site, like www.reddit.com") with Add and a cancel ×.
   - **The result line** says only whether the site opens right now, and why not (D-g,
     D-m). It never wraps; it's cut with "…" if it has to be. The hover hint is a small
     popup on the line and its accessible description.

     | What came back | Mark | Line | Hover hint |
     |---|---|---|---|
     | 1xx–4xx | a dot in the speed colour | Opens · 403 · 182 ms (in the speed colour) | Opens. The site answered HTTP 403 in 182 ms. Any answer, 403 included, means Raasta got through. |
     | 5xx | an amber dot | Site error · 503 (amber) | The site answered HTTP 503: it has a problem of its own. Raasta got through, so this counts as open. |
     | TCP connected, then cut | a red **✕** (never a dot) | Connection cut (red) | Doesn't open: the connection was cut after it started. Another method may open it. |
     | A false DNS answer | a red ✕ | DNS block (red) | Doesn't open: your provider gives a false address for this site. No method can fix this. |
     | No connection, while other test sites connect | a red ✕ | No connection (red) | Doesn't open: no connection at all. The site may be down, or its address is blocked. No method can fix this. |
     | A mix of reasons | a red ✕ | Doesn't open (red) | none |

     Under 2 of 3, the reason shown is the one seen in at least 2 of the 3 probes.
   - **Other lines,** with an accent ring as the mark: "Checking…" (right after Add,
     during Check now, while connecting) and "Being tested" (a site blocked without
     Raasta, during a search). With an empty ring: "Not checked yet" (before setup) and
     "No internet" (in No internet).
   - With None pinned, the tiles show what opens without a bypass.
   - **No test sites:** "Add a test site so Raasta can check it's working.", with
     **Restore default sites**.
   - The defaults, for a new config: `www.google.com`, `www.youtube.com`, `discord.com`,
     `x.com`, `www.wikipedia.org`, `archlinux.org`, `www.deviantart.com` and `proton.me`,
     shown as Google, YouTube, Discord, X, Wikipedia, Arch Linux, DeviantArt and Proton.
     Other sites show their domain.
3. **Find the best method** (accent) and **Choose ▾**. Under them: "Finds the method that
   opens all your test sites, then picks the fastest."
   - Find the best method opens the dialog. It's disabled during setup (first start, setup
     errors, Not set up), in Conflict and with no test sites.
   - **While searching,** the two buttons give way to **Cancel** (a plain button) and, under
     it, "17 of 33 methods tested · about 4 min left" over a thin progress bar.
   - **Choose ▾** is disabled during setup and while searching. It's a dropdown of every
     method, each row numbered in rank order, in two groups: "Open all your test sites
     (n)" and "Don't open all of them (n)". A group's heading is hidden when the group is
     empty.
   - Each row shows the name, a second line and signal bars: "Opens all 8 · 182 ms" (the
     time in the speed colour), or "Opens 6 of 8 · DeviantArt and Proton don't open" with
     grey bars ("doesn't open" for one site).
   - **Before the first full ranking** (after a quick start), the rows are in catalogue
     order, PTCL first. A method that hasn't been tested has no second line and grey
     bars.
   - Last comes the heading "No method" and the row **None** · "Raasta stays on but
     changes nothing", with no number and no bars.
   - **Every row can be picked.** Picking pins it: a tick on the row, and the card shows
     "Pinned · **Unpin**". The row in use has an accent bar at its left.
   - **None** runs no engine: traffic passes untouched. The main window shows "On" with
     "No method chosen ›". Health checks and fallback pause. It survives restarts, and
     Find the best method unpins it, as with any pin.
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
- **Use the Windows accent colour:** a switch, off. On, the accent is the Windows accent
  instead of crimson, at once, in both windows and the tray badge.
- **Check every:** 15 minutes, 30 minutes, 1 hour (the default), 2 hours or 3 hours.
- **Remind me to find the best method:** "When Raasta hasn't been used for a while".
  Always, After 7 days, After 15 days (the default), After 30 days or Never.
- **Size of Raasta:** "Makes the text and windows bigger or smaller."
  - The choices are the scales above; 1× reads "1× (default)".
  - Picking a new value shows **Apply** and "Raasta's windows will reopen at the new size.
    The connection stays on."
  - Picking the original value again hides Apply.
  - Apply reopens Raasta's windows at the new scale; the engine keeps running. Plan Q5
    decides whether it can be instant.
- **Open config folder** (chevron).
- **Update automatically:** a switch, on (added 2026-12-30, auto-update). Off, Raasta never
  checks for updates by itself, and forgets one that was waiting.
- **Raasta `<the Cargo version>`** (for example "Raasta 0.0.2"), with the result of the last
  check under it and **Check now** (accessible name "Check for updates now") on the right.
  While there is news, the update button sits just before Check now. See Updates below.
- **About Raasta:** "GPL-3.0". It expands to the credits (zapret2,
  WinDivert, zapret2-gui data, kinlay0, Sluis, thinkvision-control). (Changed 2026-12-30:
  the version moved to its own row.)

### Updates

Added 2026-12-30 ([auto-update](../2026-12-30-auto-update.md)). Updates show only here and in
the tray menu: never on the main window, and never as a Windows notification.

**The update button** is a 32 px icon button with a thin border. Its accessible name is the
panel's title. A click opens the panel, a small popup like the pickers' lists: 340 px wide,
no shadow, opening upward when there's more room above. A click outside or Esc closes it. The
× (accessible name "Dismiss") also hides the button for that version. Nothing here restarts
Raasta but **Restart now** and the tray line.

| News | Icon | Title | Text | Buttons |
|---|---|---|---|---|
| Downloaded | download arrow, accent | Raasta 0.0.3 is ready | It will be installed the next time Raasta starts. | **Restart now** (accent), **What's new** |
| Updated | check mark, success | Raasta was updated to 0.0.3 | none | **What's new** |
| Didn't work | exclamation mark, error | Raasta 0.0.3 didn't install | You still have Raasta 0.0.2. | **Try again** (accent; "Checking…" and disabled while it checks), **Download** |
| Didn't work, and Try again got no answer | the same | the same | Couldn't check for updates on GitHub. | the same |

What's new and Download open that version's release page in the browser.

**The line under the version:**

| When | Line |
|---|---|
| Nothing to say, or just updated | none |
| Checking | Checking for updates… |
| Checked, nothing newer | You have the latest version. |
| Check now got no answer | Couldn't check for updates on GitHub. |
| Downloaded | 0.0.3 is ready to install. |
| Didn't work | The update to 0.0.3 didn't install. |
| A copy the setup didn't install, or one that can't update safely | This copy doesn't update itself. (Update automatically, Check now and the update button are hidden.) |

After Restart now, Preferences opens scrolled to this row.

## Not in the app (decided; don't add)

- Activity log, traffic graph or statistics.
- Ranked tables or a Methods page.
- Tabs, a navigation pane or a dashboard.
- Wide layouts for the main window.
- Message bubbles on the main window, a ≡ menu, or a step list during setup
  (2026-12-14).
- A ranking that starts on its own, on first start or in the background (D11).
- Two simultaneous site lists.
- Hide-able cards.
- Shadows, or pulsing animations other than the Connecting border (Slint software
  renderer; the breathing border was decided 2026-12-14).

Back in the app since 2026-12-14: **Check now** (in Preferences, next to "Test sites") and
Find the best method on the main window (the Best method icon button).

## Where the mock differs (UI-SPEC wins; don't re-flag)

- The mock draws the Searching button's glyph in the accent; UI-SPEC draws it in the
  disabled text colour (see Button looks).
- The mock's Sites card and add-tile notes use older wording ("That doesn't look like a
  site address. Try something like hbl.com.", "… is already in this list.", "Added.
  Raasta will leave it alone." and others). UI-SPEC's notes win.
- The mock's About lists only zapret2 and WinDivert; UI-SPEC's full credits win.
- The mock always shows Choose ▾ ranked; the unranked order before the first full ranking
  is UI-SPEC's.
- The mock never shows the "Doesn't open" line for a mix of reasons.
- The mock has no updates: its About row still shows the version, and it has no Update
  automatically row, version row, update panel or tray line (2026-12-30).

## Mock-only data (not product facts)

Invented for the mock:
- the timings (64, 340, 71, 120, 150, 290, 182 and 260 ms on the tiles; 182, 195, 240,
  251, 540 and 210 ms for methods);
- "17 of 33", "3 tried", "3.1 of 9.9 MB" and the progress drawn on the rings;
- methods 8–33, named "catalogue method N", and which sites each fails;
- the demo sites: an added site containing telegram shows No connection; 1337x,
  piratebay or torrent shows DNS block; "down" answers 503;
- the example list entries (hbl.com, nadra.gov.pk, meezanbank.com, the wixmp host,
  st.deviantart.net);
- "Version 0.1.0" in About, and the tray clock.

The real values come from the engine, the catalogue and Raasta's own probes.
