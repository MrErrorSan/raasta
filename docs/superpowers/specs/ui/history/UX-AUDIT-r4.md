# UX audit: `raasta-r4.html` (round 4)

Audited 2026-12-13 in Chrome via DevTools: every state pill, every setup step, light and dark, the Windows blue, salmon, green and purple accents, the main window normal (360×520) and compact (360×420), and Preferences at 420×560, 720×600, and maximized at 1920×1080. I clicked every control in both windows and compared the result with `variant-a-r3.html`. The console stayed clean. Measured overflow was zero in every state at both main-window sizes (compact conflict with the steps open ends 10 px above the window's bottom edge).

Severity follows the harm to a non-technical user: **blocker**, **major**, **minor**, **nit**.

## Top findings

| # | Sev | Finding | Fix |
|---|---|---|---|
| 1 | major | **The only Add box a newcomer sees is the exclusion list.** In "All sites except these" (the default), Preferences opens on Sites → "Leave these alone" with "Add a site, like hbl.com". Someone whose site is still blocked will type it there, which makes Raasta *never* touch it. | See C3. Put the test-site "+ Add" first in Method, and change the Sites placeholder to "A site that breaks with Raasta on". |
| 2 | major | **"Connected" with nothing checked** (No test sites): the main window says *Connected* and "Using your last search · not checked", the Method card shows "Good · 182 ms", and the tray says "Connected". This breaks the anti-goal "Never report Connected without checking" and A7 (Home must say "Add a test site so Raasta can check it's working" and offer Restore). | Main: state "On, not checked". Line: "Add a test site so Raasta can check it's working". Message slot: **Restore default sites**. Method signal: "Not checked". Tray tip: "On, not checked". |
| 3 | major | **Conflict: the giant button says "Connect" but opens "Stop zapret2-gui's engine?"**, while the tray greys out Connect "(stop zapret2-gui first)". The label lies, and the window and tray disagree. In round 3 the owner made **Stop it for me** the main action. | Disable the giant button (as the tray does) and keep **Stop it for me** in the message as the only action. |
| 4 | major | **Choose ▾ is useless when it matters.** Every method that doesn't open every test site is disabled. In *Trouble, all failing* all 40 are greyed out under an empty "Open all your test sites (0)" heading. The owner's brief lists "Opens 3 of 4 · X blocked" as an entry that can be picked. | Make every row pickable. Picking a partial method pins it, with the result text visible. Drop the group headings. |
| 5 | major | **Pinning leaves "Switch automatically" on.** A8 says a pin turns off automatic choice. In the mock, after pinning kinlay0 DOUBLE FAKE ALT the switch stays on (`aria-checked=true`), so the user can't tell what happens on failure. | When pinned: the switch shows off and disabled, with the description "Off while a method is pinned". Unpin restores it. |
| 6 | major | **Each mode keeps its own list** (judgement call 5), but the owner asked for "one list", and the spec contradicts itself: `config.toml` has one `sites` key while A14 writes two files. | Keep the separate storage (it's the safe choice), but record it as an owner decision and rename the keys `except_sites` and `only_sites`. See A, call 5. |
| 7 | major | **Preferences can't open on a 480p screen.** The minimum is 420×560, and the work area is 854×432. The mock never draws Preferences on the 480p screen. | Minimum **420×400**. When the work area is under 560 px tall, open Preferences maximized (854×432). Add a "854×480 maximized" Preferences preview. |
| 8 | major | **"Not now" on the driver notice leads to Off, and Connect then connects** with no engine downloaded. Off even shows "Will use: PTCL fake (md5)". | After "Not now", the state is "Not set up". Line: "Raasta needs a network driver to work". The giant button reads **Set up** and returns to the driver notice. |

---

## A. Feature creep

### Main window (360×520, Connected, dark, blue)

| Element | Serves | Verdict |
|---|---|---|
| Road logo and "Raasta", top left | Brief, principle 5 | OK |
| ≡ (opens Preferences) | Brief "Top-right: the ≡ button" | OK. Its pressed background stays on whenever Preferences is open (grey square in every screenshot), which looks like a stuck button. **Nit:** drop the `aria-expanded` pressed style, because it opens a separate window. |
| Minimize, Close | A15 | OK |
| Giant round button | Brief, A1 | OK |
| Word under the glyph | Judgement call 2 | See below |
| State (20 px) | Brief | OK |
| Line naming the sites | Brief | OK |
| Thin progress bar (connecting, setup, search) | Round 3 brief; not in the round 4 brief or the spec's screen list | Keep. It's state, not a feature. Add it to the spec's "Main window" bullet. |
| Message slot | Brief | Content judged in call 4 |
| Setup checklist (3 steps) | Brief "setup steps" | OK |
| × on the Ready message | Unrequested | Goes with the Ready message (call 4) |
| "How to stop it yourself" link | A13 | OK |
| Find and Stop confirmation dialogs | A7, A13 | OK |

### Preferences

| Element | Serves | Verdict |
|---|---|---|
| Title bar, Minimize, Maximize, Close | A15 | OK, but see F3 (maximize is 61% empty) |
| Sites: segmented control and mode line | A14 | OK |
| List header "Leave these alone (3)" / "Your sites (n)" with chevron | A14, A17 | OK below 900 px. **From 900 px it's forced open with no chevron**: a spec mismatch (A17) and space-filling. See E. |
| Sub-labels on list rows ("HBL bank", "NADRA", "DeviantArt images") | **Unrequested, and impossible**: the real app only has the domain the user typed. | **Minor.** Remove them. Show the domain only. |
| Temporary row notes ("Applying…", "Opens with Raasta · 230 ms") | A14 feedback ("changes apply right away") | Keep "Applying…" → "Applied". The "Opens with Raasta · 230 ms" result vanishes after 2.5 s, so a result appears and then disappears. Either keep it on the row permanently (Only mode is probed, A6) or show only "Added". |
| Auto-added test-site rows (Only mode) | Brief | OK. Copy fix under call 6. |
| Method: "Using" and the name, signal bars and words | Brief | OK |
| Pinned badge and Unpin | Brief | OK |
| Find the best method, the rule under it | Brief, A7 | OK |
| Choose ▾ | Brief, A17 | OK. Its contents are judged in call 7. |
| Rank numbers in the dropdown | Unrequested | **Nit.** Harmless. The list order already shows the rank, so they can go. |
| Test-site tiles, × on each, "+ Add" tile | Brief, A4 | OK |
| "Add a test site…" and Restore default sites | A7 | OK in Preferences, but it's also required on the main window (finding 2) |
| Switch automatically | Brief | OK. Copy fix in C. |
| Start with Windows, Check every, Open config folder, About | Brief | OK. "Open config folder" has a › chevron that suggests a page. **Nit:** use an "opens outside" glyph or none. |
| Row icons (globe, clock, grid, folder, arrows) | Fluent idiom | Fine |

### Judgement calls

1. **≡ in the title bar.** Accept. It matches the brief's sketch and keeps the front empty. Only fix the stuck pressed state (above).
2. **Word under the power glyph.** Accept, because principle 4 says a control says what it does. But the word is wrong in 9 of 20 states: a disabled **"Connect"** during all four setup steps, all three setup errors and Searching, and an enabled "Connect" in Conflict that actually stops another app. **Major (with finding 3).** Fix: Setup → **Setting up** (disabled). Setup errors → **Retry** (enabled, the same action as the message, so remove the message's Retry button). Searching → **Cancel** (as round 3 did). Conflict → disabled.
3. **Centred when there's no message.** Reject. Measured: the button's top sits at 142 px in Connected and 69 px in Trouble, No internet, Searching and so on. It jumps 73 px whenever a message appears. WARP's button never moves. **Minor.** Fix: always top-align the group (28 px, compact 10 px). The space below stays empty. Don't fill it.
4. **A message for each state.**
   - **"Ready · Try DeviantArt and X in your browser"**: reject. The state already says *Connected* and the line already says "DeviantArt and X open". The message repeats both and adds a dismiss button. **Minor.** Remove it. First start ends on the plain Connected screen.
   - **No internet**: three lines say the same thing (state "No internet", title "No internet connection", line "Raasta will try again…"). **Minor.** Drop the message box. Line: "Check your Wi-Fi or cable. Raasta keeps trying." (The brief lists no-internet as a message, so if the owner wants a box, at least drop its title.)
   - **No bypass needed**: the giant Connect and the message's **Turn on anyway** do the same thing. Round 3's approved spec was "the button reads Turn on anyway, no extra InfoBar button". **Minor.** Giant-button word: **Turn on anyway**. The message keeps its text, with no button.
   - **Trouble, switching off: "Try the next method"**: not in the spec. A5 says fallback-off "changes nothing" and offers Find the best method. **Minor.** Replace it with **Turn on automatic switching** (one click restores the behaviour the user switched off), keeping Find the best method in Preferences.
   - **Setup errors**: copy fixes in B.
5. **Each mode keeps its own list.** The builder's reason is correct: one shared list would turn a bank exclusion into a site to open when the mode flips, the worst failure this app can have. And the user still *sees* one list at a time, which is what the owner objected to (round 3 showed two at once). So: **accept the behaviour, but don't let it pass silently.**
   - It's a deviation from an explicit owner request and needs his yes.
   - The spec must change: `config.toml` `sites` → `except_sites` and `only_sites`. A14 already writes two files, so the engine side matches.
   - Surprise to watch: a user switches to Only, sees "Your sites (4)" with sites they never added (the two DeviantArt CDN domains in the mock), and thinks their bank list was lost. Fix: on the first switch to a mode, its list starts **empty** (plus the auto-added test sites). In the shipped app it will be. Remove the pre-filled `only` sites from the mock, because they show something that can't happen.
6. **Auto-added test sites have no remove button.** Accept: removing them belongs to the tile (principle 6). But the row doesn't say where to go. **Minor.** Copy: "Test site · always included (remove it under Test sites)" → shorter: **"Test site · remove it under Test sites"**.
7. **Failing methods greyed out, with group headings.** Reject (finding 4). The headings are unrequested, and "Don't open all of them" is awkward. In Trouble they produce an empty "(0)" heading. Remove both headings. The row text ("Opens 3 of 4 · X blocked") already says it.
8. **Signal words Good < 200 ms, Fair < 500, Slow.** Accept (the Clash Verge thresholds, in the direction doc). Two problems: in No test sites the card shows "Good · 182 ms" with nothing checked (finding 2). And the method's single number (182 ms) doesn't match its tiles (DeviantArt 182, X 95), so a careful reader sees two different "speeds". **Nit:** keep the single number on the card, but have the spec define it as the median TLS time across the blocked test sites (A7's rank key), and make the mock's numbers agree (median of 182 and 95 ≈ 139 ms, not 182).
9. **Tile result texts.** Accept "Opens · 182 ms", "Opens without Raasta", "Blocked", "Not checked yet". **Minor:** "Being tested" (searching) and "Checking…" (connecting) are two words for one thing. Use **Checking…** for both. **Minor:** the filled dot ("Opens") and the hollow dot ("Opens without Raasta") are 8 px apart only by a 1.5 px ring. The words carry it, so this is fine as long as the words stay.
10. **No line under Test sites.** Accept. The rule under Find ("opens all your test sites") carries the meaning. Journey C3 still needs fix 1.

---

## B. Regressions and bugs

### Regressions from round 3 (owner-approved items that got worse or disappeared)

| # | Sev | Round 3 | Round 4 | Fix |
|---|---|---|---|---|
| R1 | major | Conflict: the main button is **Stop it for me** (owner decision) | The giant button reads "Connect" and silently opens the Stop dialog | Finding 3 |
| R2 | major | No test sites: Home said "Add a test site so Raasta can check it's working" with **Restore default sites** (owner decision, A7) | The main window shows plain *Connected*, with no message | Finding 2 |
| R3 | minor | No bypass needed: one button, "Turn on anyway" | Two controls do the same thing | Call 4 |
| R4 | minor | Searching: the main button was **Cancel** | Disabled "Connect", with Cancel moved into the message | Call 2 |
| R5 | minor | Trouble, switching off named the first test site dynamically | Hard-coded "DeviantArt is blocked again" (wrong as soon as DeviantArt is removed) | Use the first blocked test site that fails, as round 3 did |

### Bugs (seen in the mock)

| # | Sev | Where (state, window, theme, size) | Seen | Fix |
|---|---|---|---|---|
| B1 | major | No internet, tray, any theme | Tray tooltip **"Raasta · Connecting"** with an accent badge. `live()` includes offline, so the "No internet" branch is never reached. | Tray tip "Raasta · No internet", grey badge |
| B2 | major | Off → Preferences → Find the best method | The dialog says "Raasta **turns back on** with the best one", then Cancel (or the end of the search) leaves it **Connected**. It was off. | If started from Off: "Raasta stays off afterwards." End in Off. |
| B3 | major | First start → Not now → Connect | Connects with no engine (finding 8) | Finding 8 |
| B4 | minor | No bypass needed → Turn on anyway | The main window then says "DeviantArt and X open", but they opened without Raasta before | Line: "Your sites open" (no names to claim credit for) |
| B5 | minor | Connected, Preferences, after adding www.reddit.com | Choose ▾ still says **"Opens all 4"** with 5 test sites. The new site isn't in the ranking and nothing says so. | Row text "Opens all 4 · not tested on reddit.com yet", or show "Find the best method to include reddit.com" under the rule once, after an add |
| B6 | minor | Connected, after adding www.reddit.com | Main line "DeviantArt, X **and www.reddit.com** open", and tiles "www.reddit.com" and "hbl.com" next to "DeviantArt" and "X": names and raw domains mixed | Show a trimmed domain everywhere: "reddit.com", "hbl.com" (drop `www.`) |
| B7 | minor | Except mode, www.hbl.com in "Leave these alone" | Adding **hbl.com** as a test site is accepted, while `www.hbl.com` is correctly refused | Compare domains with `www.` stripped |
| B8 | minor | Trouble, all failing, Choose ▾ | Order breaks the rank key: methods that open 2 of 4 (ranks 1–5) sit above methods that open 3 of 4 (rank 6 and 8–19). The spec's key is "share of probes through" first. | Sort failing methods by how many they open |
| B9 | minor | Trouble (any), green accent, light or dark | The giant button is solid **green** under "Sites don't open". It reads as success. | Keep the accent fill (spec), but put a warning glyph in the state line: "⚠ Sites don't open". Or, when on but failing, draw the button in the "busy" ring style. |
| B10 | minor | Setup, antivirus, main | Title "**WinDivert64.sys** was removed", which is jargon | Title: "Your antivirus removed a Raasta file". Text: "Open your antivirus, restore the file from quarantine and allow Raasta, then press Retry." |
| B11 | minor | Setup, damaged, main | "A file didn't match its **checksum**", which is jargon | "The download didn't match the official files, so Raasta didn't use it. Try again. If it keeps happening, your antivirus may be changing it." |
| B12 | minor | Conflict, main | "winws.exe (**PID 19188**)" in the main text | Main text: "zapret2-gui is running its own engine. Only one can run at a time." Move the process name and PID to the dialog and the how-to (A13 still satisfied). |
| B13 | nit | Connecting, falling back | "The first didn't work · trying method 2 of 5" ("the first" what?) | "Trying another method (2 of 5)" |
| B14 | nit | Setup, light, both sizes | Disabled giant button text measured at rgba(0,0,0,.36) on #fdfdfd, about 2.5:1 | Fixed with call 2's labels. Disabled is allowed, but the biggest word on screen shouldn't be the faintest. |
| B15 | nit | Setup, Preferences | Test tiles say "Not checked yet", though checking *without* Raasta (A4) needs no engine | Check them during download; show "Blocked" / "Opens without Raasta" |
| B16 | nit | Preferences, adding a test site | The whole tile gets a permanent 2 px white or black focus outline (`.tile:focus-within`) as well as the field's accent underline | Remove `:focus-within` from `.tile.adding` |

No clipped text was found anywhere (checked by script across all states, both sizes, and Preferences at 420 px with About open).

---

## C. Journeys

| # | Journey | Clicks | Where people hesitate or misread |
|---|---|---|---|
| C1 | Turn on, then off | 1 + 1 (tray: right-click + 1) | Clean. While connecting, the button reads **Cancel**, good. |
| C2 | First start | Continue (1), wait 5–8 min, done | "Not now" leads to a broken Off (B3). The Ready message repeats the screen (call 4). The state line during the download ("Downloading the engine · 3.1 of 9.9 MB") and the message's step list say the same thing twice. Acceptable. |
| C3 | "My site X is still blocked" (except mode, the default) | ≡, scroll past Sites, Method, + Add, type, Add, Find the best method, confirm, wait 5–8 min ≈ **6 clicks plus typing, and knowledge the UI never gives** | **Major (finding 1).** The main window offers nothing. Preferences opens on "Leave these alone" with an Add field, the opposite of what's needed. Nothing connects "my blocked site" to "test site". In the mock, an added blocked site immediately shows "Opens · 240 ms", so the realistic case (still blocked with this method) and its next step are never shown. Fix: (a) order the Method card so **Test sites comes first** (above Using/Find); (b) Sites placeholder: "A site that breaks with Raasta on"; (c) when a newly added test site is **Blocked** with Raasta on, the tile's result reads "Blocked · Find the best method" with that link on the tile (result and next step in the same place, principle 6). |
| C3b | Same, Only mode | ≡, expand Your sites, type, Add = 3 clicks | Works. But the trap: the site's images and styles load from other domains (the mock's own example: `images-wixmp-….wixmp.com`, `st.deviantart.net`). A non-technical user can't know that, so the page "opens" half-broken. **Minor here, major for the mode itself.** It supports the owner's default (All except). Say so in the spec's trade-offs. |
| C4 | "My bank broke" (except mode) | ≡, expand Leave these alone, type, Add = **3 clicks** | Clear. "Applying…" → "Applied · Raasta will leave it alone". The mode line names this exact use. In Only mode the only Add field is "Your sites", and a worried user may add the bank there, which turns the trick *on* for it. The mode line ("Everything else is untouched") is the only guard. Accept. |
| C5 | Nothing is blocked | 0–1 | Clear ("Not needed"). Two controls do the same thing (call 4). After turning on, the line wrongly credits Raasta (B4). |
| C6 | Everything failing | Find the best method, confirm = **2 clicks**, wait 5–8 min | Works. The biggest thing on screen is a filled **Disconnect** button. It's the wrong action, but the spec wants it on (sites that work stay open). The real action is the accent button in the message, which is fine. A technical user's fallback, Choose ▾, is fully disabled (finding 4). |
| C7 | Another zapret running | Stop it for me, Stop it and connect = **2 clicks** | The giant "Connect" competes with "Stop it for me" and does the same thing under a false label. The tray says Connect is unavailable (finding 3). The dialog is clear. |
| C8 | Technical user: find the best, then pin | ≡, Find, confirm (3); Choose, pick (2); Unpin (1) | Pinning works, and the Pinned badge and Unpin are clear. Then the "Switch automatically" switch stays on (finding 5), and a partial method can't be pinned (finding 4). |
| C9 | Add a test site, read the result, remove it | ≡, scroll, + Add, type, Enter (3 clicks) → tile "Checking…" → result in place → × (1) | Principle 6 holds for tiles. Name format is inconsistent (B6). The ranking isn't told about the new site (B5). Removing the last tile silently turns the main window into an unchecked "Connected" (finding 2). No undo, which is acceptable for a site that's easy to retype. |

---

## D. Focus per screen

| Screen | What the user came to do | Most prominent? | Crowding |
|---|---|---|---|
| Main window | Turn on or off, see whether it works | Yes, the 168 px button | In Trouble, the filled Disconnect outweighs the fix (acceptable per spec). In Conflict and No bypass needed, two controls compete (findings 3, call 4). |
| Sites card | Add or remove a site that breaks (except) or that should open (only) | The segmented control is the loudest element (an accent-filled half). It's a set-once choice, not what people come back for. | **Minor.** Switching modes is a rare decision but gets accent weight. Fix: style the selected segment as a neutral selected pill (card background, accent underline) and keep accent for buttons. The collapsed list header holds the frequent action, behind a click (A17, accepted). |
| Method card | Find the best method, pin one, manage test sites | Find the best method (accent) is prominent. Good. | The tiles take about 60% of the card at 420 px (3 rows of 2 plus the Add tile alone on a row). Acceptable. That's the "add, check, remove in one place" the owner asked for. Order: see C3 fix (a). |
| General card | Set and forget | Neutral rows | Nothing crowds it |

---

## E. Spec match (both directions)

| Line | Mock vs spec | Fix |
|---|---|---|
| A1 / anti-goal "never Connected without checking" | **Mismatch**: No test sites shows Connected | Finding 2 |
| A4 | Tiles with their own result and remove: match. "Each is first checked without any bypass": during setup the tiles say "Not checked yet" (B15). | B15 |
| A5 | Fallback off: the spec says "changes nothing"; the mock adds "Try the next method" | Call 4 |
| A7 | **Mismatch both ways.** The mock drops the Home note (R2). The **spec is stale**: it still says "Re-rank", "the Methods page says 'Add at least one site to rank methods on'", and progress "12 / 40, kinlay0 DOUBLE FAKE ALT: passed". The mock shows "17 of 40 methods tested · about 4 min left", with no method name. | Update A7: "Find the best method"; "the Method card says 'Add a test site so Raasta can check it's working'"; progress "17 of 40 methods tested · about 4 min left" |
| A8 | **Spec stale**: "The Strategies screen shows the ranked list". The pin doesn't turn off automatic choice in the mock (finding 5). | A8: "Choose ▾ in the Method card lists the ranked methods. Picking one pins it and turns off Switch automatically." |
| A13 | Wording matches (the dialog text is word for word). The main button is "Connect", not the Stop action (finding 3). | Finding 3 |
| A14 | Mode, line and Add/Remove match. Both mode-line texts match DIRECTION §3. Test site refused in the except list: the mock says "x.com is one of your test sites. Remove it from Test sites first."; the spec says "This is one of your test sites. Remove it there first." The mock's is clearer. | Update the spec to the mock's wording. Plus call 5 (config keys). |
| A15 | Main window: match (fixed, compact at work area < 560). **Preferences' minimum can't fit 480p** (finding 7). | Finding 7 |
| A16 | Wording: the mock says "Your sites already open…"; the spec says "Your **test** sites already open on this connection". Offers Turn on anyway: match, but duplicated. | Keep the spec's "Your test sites…": in except mode "your sites" could mean the Leave-alone list. |
| A17 | **Mismatch at ≥ 900 px**: the Sites list is forced open with no collapse control (seen at 1920×1080 maximized, dark, green). This is also space-filling (FLAWS round 3 #7). | Keep it collapsed in two columns. The left column will be short. That's correct, don't fill it. |
| A18 | No "strategy" anywhere in the UI text: match | — |
| D5 / About | Credits list zapret2 and WinDivert, but not the MIT strategy data and blobs (zapret2-gui, Flowseal, kinlay0) | **Minor.** Add one row: "Methods from zapret2-gui, Flowseal and kinlay0 · MIT" |
| Spec Intent and Goals | Still say "Re-rank" | Replace with "Find the best method" |
| Spec "Main window" | Doesn't mention the progress bar | Add "a thin progress bar while connecting, setting up or searching" |

---

## F. Sizes

| Window | Size | Themes and accents seen | Result |
|---|---|---|---|
| Main | 360×520 | Dark/blue, light/salmon, dark/green, light/purple | Fits in every state. The button jumps 73 px between states with and without a message (call 3). |
| Main | 360×420 compact | Dark/blue (Conflict with steps open), light/purple (Setup, downloading) | Fits. The tightest case (Conflict + "Hide the steps") ends 10 px from the bottom. No room for any more text in the compact message, so keep messages to title + 2 lines + 1 action. |
| Preferences | 420×560 | Dark/blue, light/salmon, light/purple | Readable, nothing clipped. Choose ▾ opens upward and covers the Sites card, which is fine. |
| Preferences | 720×600 | Light/salmon | One column, 4 tiles per row, the "+ Add" tile alone on the next row. Fine. |
| Preferences | 1920×1080 maximized | Dark/green | Two columns. The content uses about 1200×650 of 1920×1032 logical, so **about 61% of the window is empty**. Left column 288 px tall, right 496 px. **Minor:** the container is the problem, not the content. Recommend to the owner: drop maximize or cap the maximum size at the content size (about 1000×700 logical). Don't add anything. |
| Preferences | 480p | — | **Not offered by the mock and can't fit** (finding 7) |
| Accents | Salmon (light) | — | The accent `#b05a48` sits close to the logo crimson and the error red, so the "on" button reads as an alarm. It's the user's Windows accent, so no change in the app. **Nit:** use the green and salmon accents in the owner's next review so he sees it. |
| Screen previews | 854×480 to 3840×2160 | — | The previews are true to scale and the captions are right (e.g. "Work area 854×432 logical px, so the compact layout is used"). The **Preferences preview is always drawn on the screen chosen in its own row and never on 854×480**, so the owner can't see the 480p problem. |

### Preferences on 480p: recommendation

- Set the minimum to **420×400 logical**. The content already scrolls, and the title bar plus one card fits.
- When the work area is under 560 px tall, open Preferences **maximized** (854×432).
- The main window (360 wide) and Preferences (420 wide) then still fit side by side in 854 px if the user restores it.
- Update A15: "Preferences: minimum 420×400; opens maximized when the work area is under 560 px tall."
