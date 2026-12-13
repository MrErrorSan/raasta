# UX audit: variant-a-r2.html (round 2)

Independent audit of `mocks/variant-a-r2.html`, checked against the spec
(`../2026-12-13-raasta-tray.md`, A1–A17 and "The screens"), `BRIEF.md` (round 2) and
`FLAWS.md`. Every finding comes from clicking through the mock in Chrome: all 11 states,
the 3 setup steps, all 7 sizes, light and dark, and the blue, salmon, green and purple
accents. Where something is a gap in the mock rather than a design choice, it says so.

## Summary

1. **"Connected · Blocked sites open" claims more than the app checks.** Connected only
   means the 4 test sites open. A non-technical user reads it as "every blocked site
   opens". Home never says *which* sites were checked, so when their own site is still
   blocked they have no idea why, or where to go next.
2. **The three site lists still leak into each other on Home.** "Bypass these sites"
   explains itself with "test sites", a word that only exists on the Strategies tab.
   Bypass sites are never checked, so the app can say Connected (or "No bypass needed")
   while the site the user added is still blocked.
3. **The bank scenario has no way in.** Nothing links "a site broke while Raasta is on"
   to "Never bypass". The line "Sites that always go direct" is jargon, the user has to
   know the exact domain, and adding one gives no feedback.
4. **Recovery paths stop at dead ends.** In Conflict the only advice is "Quit it first",
   but zapret2-gui's engine keeps running after its window closes (the spec's own
   reason for building this app), so "Try again" just loops. "All failing" can't tell
   "your ISP changed" apart from "your internet is down". Error covers only a bad
   checksum.
5. **Wide windows still look empty on Home** (FLAWS 7). From 1200 px, Home is a small
   island centred vertically. At 4K it fills less than 10% of the window. At 720p the
   grid leaves a large hole under the Connect card. On Strategies, the ranked list is
   chopped into newspaper columns, so the order is hard to read.
6. **Strategy jargon is still on Home**, against the brief: "Switched strategy · PTCL
   fake → PTCL hostfakesplit", "Paused · re-ranking 17 / 40", "(pinned)", and the setup
   step "Tries 40 strategies on your test sites".

---

## Scenario walkthroughs

### S1. Non-technical first-timer: installs, wants DeviantArt to open

| Step | What they see (State 1 First start, Default 380×560) | What they think / do | Verdict |
|---|---|---|---|
| 1 | Header "Setting up · downloading the engine". Card "Setting up Raasta · About 3 minutes, only this once." Three steps with a progress bar | "OK, it's installing." Clear | Works |
| 2 | Bottom note in small text: "The engine uses WinDivert, a Windows kernel driver…" | Most won't read it. The download has **already started**, so they were never asked. If antivirus then flags WinDivert (common with zapret tools), nothing in the app prepared them for that | **Major** (F10) |
| 3 | Step 3 "Find the best way through for your sites · Tries 40 strategies on your test sites" | "Which *my* sites? I never gave it any. What's a strategy?" The 4 default test sites are never shown or named on Home | **Major** (F1, F8) |
| 4 | "Blocked sites may not open until it finishes" | Fine | Works |
| 5 | Below the setup card: "Bypass these sites 0" and "Never bypass 0", collapsed | Noise during setup: "Do I need to fill these in?" | Nit (F22) |
| 6 | Setup finishes. The mock has no "done" moment: the next state is just Connected | No "DeviantArt opens now, try it" confirmation. The payoff is never stated | **Major** (F1) |
| 7 | Connected: "Blocked sites open · checked 2 min ago" | Reads it as "everything blocked now works". Doesn't know only DeviantArt, X, YouTube and Discord were checked | **Major** (F1) |

The time estimate is also a problem: the UI says "About 3 minutes" for setup and for
re-ranking, but the spec's own estimate is 5–8 minutes (Q4). A first-timer who waits 3
minutes and sees it still running will think it's stuck. Minor (F15).

### S2. Non-technical daily user: "is it on?", off/on, reads a "switched" message

- **Is it on?** Yes, at a glance: green shield, "Connected", the switch on, and a green
  dot on the tray icon. This works well. But the state is said three times in a 380 px
  window (status line "Connected", card title "Connected", label "On"), and in Off it's
  "Off / Off / Off". Minor (F9).
- **Off / on:** the switch works, and Connecting shows a progress edge and "Starting and
  checking your sites". Good. The switch has the same size and style as "Start with
  Windows" in Settings, and the word "Connect" never appears in the window (only in the
  tray menu). Minor (F9).
- **After turning on**, the mock says "checked 2 min ago" straight away. It should say
  "checked just now". Mock glitch (F14).
- **"Switched" message** (State 5): InfoBar "Switched strategy: PTCL fake stopped working,
  switched to PTCL hostfakesplit. Blocked sites open again." The user only needs the last
  sentence. "Strategy", "PTCL fake" and "hostfakesplit" are jargon, and the brief says no
  jargon on Home. The status line also wraps to 2 lines ("…hostfakesplit (md5) ·
  switched just now"). The InfoBar calls it "PTCL fake" while the status and list say
  "PTCL fake (md5)": two names for one thing. **Major** (F8).
- The state switcher calls this state "Trouble, switched", but the UI correctly shows
  green Connected. That's good: nothing alarming is shown.

### S3. Their bank breaks while connected

1. The bank site fails in the browser. The user opens Raasta: everything is green
   ("Connected · Blocked sites open"). Nothing hints that Raasta can *cause* a site to
   break.
2. Their most likely move is to **turn Raasta off**. That works, but they lose
   DeviantArt, and they'll do it every time they bank.
3. If they explore: "Never bypass 3 · Sites that always go direct, like your bank." Only
   the word "bank" connects. "Go direct" means nothing to a non-technical user.
4. They expand it and see `www.hbl.com · Bank` and a field "Add a site that should go
   direct". They need to know the **exact domain** their bank uses. Bank logins often
   run on a different host from the homepage (for example a separate internet-banking
   domain), so typing the name they know may not fix it.
5. After "Add", the spec says the engine restarts and the sites are re-checked (A14). The
   mock shows no feedback for this: no toast, no "Applied", no restart indicator.
6. It's not shown whether pasting a full URL (`https://www.hbl.com/login`) is accepted.

**Verdict: Major.** The list exists, but the path to it doesn't (F3).

### S4. A site they care about (not a test site) is still blocked

1. Home says "Connected · Blocked sites open". Their site doesn't open. There's a
   contradiction and no explanation (F1).
2. They might find "Bypass these sites · Extra sites to open through Raasta. Blocked
   test sites are always included." The first sentence is right. The second refers to
   "test sites", which a Home-only user has never seen (F2).
3. They add their site. It's never health-checked or used in ranking, so if the current
   strategy doesn't work for that site, Home stays green anyway. The user can't tell
   whether adding it helped.
4. The difference from Test sites (a site that *also* steers which strategy is picked)
   is only explained on the Strategies tab, inside the expanded Test sites card. A user
   who wants "make sure *my* site works" should probably add it to Test sites, but Home
   points them to Bypass.
5. The example bypass entries (`images-wixmp-ed30a86b8c4ca887773594c2.wixmp.com · DeviantArt
   images`, `st.deviantart.net · DeviantArt page styles`) suggest that a user has to know
   a site's CDN hosts to make it work fully. A non-technical user can't find these.

**Verdict: Major** (F1, F2). This is the scenario most likely to generate "it doesn't
work" complaints.

### S5. Nothing is blocked: "No bypass needed" (State 10)

- InfoBar: "No bypass needed · Your test sites already open on this connection. Turning
  Raasta on won't change anything for them." with **Turn on anyway** and **Edit test
  sites**. The card says "Not needed now: your sites open without it." The status line
  says "Off · not needed on this connection". This is understandable, and the honest
  tone is good.
- **"Turn on anyway" duplicates the switch** directly below it, which is enabled and does
  the same thing (in the mock both go Connecting → Connected). The user priority is "no
  unnecessary buttons". Minor (F9).
- The InfoBar doesn't say *why* someone would turn it on anyway. The useful case ("a site
  you use is still blocked") isn't mentioned.
- "Your test sites" is again a Strategies concept on Home (F2).
- **Logic gap:** the verdict ignores Bypass these sites. In this state the Bypass list
  still has 2 entries, which may well be blocked, yet Home says nothing is needed.
  Major (F2).
- On Strategies the matching InfoBar is good: "Ranking still works, but every strategy
  will look the same. Add a site your connection blocks to rank on it."

### S6. Everything failing / connection trouble (State 6)

- Home: status "Trouble · blocked sites don't open", InfoBar "Blocked sites don't open ·
  Nothing that worked before works now. Your provider may have changed how it blocks.
  Searching again takes about 3 minutes…" with an accent **Search again** button, and
  the card "Trouble · Blocked sites don't open right now". The next step is obvious.
  Good.
- "Blocked sites don't open" appears 3 times on one screen (status, InfoBar title, card).
  Minor (F9).
- **The same action has two names:** "Search again" on Home and "Re-rank" on Strategies.
  The Strategies InfoBar says "Re-rank to test all 40 again." Minor (F16).
- **Missing case:** if the user's internet is simply down (or PTCL has an outage), the
  health check fails the same way, and the app tells them their provider changed how it
  blocks and to spend 3+ minutes re-ranking 40 strategies. That's a misdiagnosis and
  wasted time. No "No internet" state exists. **Major** (F5).
- The switch stays "On" in Trouble. The user can't tell whether leaving it on is harmful
  (does it break the sites that opened before?). One line would settle it.
- Spec states with no mock coverage: *Trouble with fallback off* (A5: amber, changes
  nothing), *Connecting while falling back through strategies* (could take a while, and
  shows only "Connecting…"), *re-rank found nothing* ("Trouble, plus Re-rank?"). (F5)

### S7. zapret2-gui already running (State 8 Conflict)

- InfoBar (error, red): "Another bypass is running · zapret2-gui is running (winws.exe, PID
  19188). Quit it first. Two bypass engines can't share one connection." with **Try
  again**. Card: "Off · Quit zapret2-gui, then turn this on." The tray's Connect is greyed
  out.
- It's clear *what* is wrong, but **"Quit it first" fails for the exact case the spec
  describes**: closing zapret2-gui leaves `winws` running, and Task Manager shows a
  process name the user doesn't recognise. "Try again" then repeats the same error
  forever. Raasta is elevated (D3) and could offer to stop that process. **Major**
  (F4).
- "Another bypass" uses *bypass* as a noun, which is jargon. "PID 19188" is fine as a
  detail for technical users.
- In the mock, "Try again" goes to Off with no "checking…" feedback.

### S8. Technical user

| Task | What happens | Verdict |
|---|---|---|
| Re-rank | Strategies → "Ranking" section → row "Re-rank" with a "Re-rank" button and the rule under it. One click goes straight to Re-ranking: the header becomes "Paused · re-ranking 17 / 40" and Home shows "Searching for a way through" with Cancel | Works. The rule sentence is clear. Re-rank turns protection off for minutes with **no confirmation** (a misclick costs 3–8 min of blocked sites) (F23). The label "Ranking" / "Re-rank" / "Re-rank" is said 3 times in one card (F17) |
| Read progress | "Re-ranking 17 / 40 · Testing kinlay0 EXP2 · the bypass is off", then "Results so far · 16 of 40 tested" | Counts disagree: 17 / 40 vs 16 of 40 (F14). "The bypass is off" is unclear: say "blocked sites won't open until it finishes" |
| Read the ranked list | "1 PTCL · fake (md5) · Opens all 4 · 182 ms". Failures in red: "Opens 3 of 4 · www.deviantart.com blocked" | Mostly clear. "182 ms" has no label (speed of what?). "Opens all 4" counts 2 sites that open anyway. Nothing separates the 5 passing strategies from the 35 failing ones (F18). In State 5 the broken strategy stays at **#1**, marked "Stopped working at 19:02" (the tray clock says 18:47), above the in-use #2: "best first" no longer holds (F14) |
| Pin | A small pin glyph on each row, tooltip "Pin: always use this one". After pinning: a filled accent pin on the row, the "Pinned" InfoBar, "(pinned)" in the status line, and Fallback greyed out "Off while a strategy is pinned" | Works. The InfoBar says "Unpin it to go back" but has **no Unpin button**. The pinned row has no "Pinned" text label. Pin glyphs are disabled on failed rows with no reason given (F12) |
| Turn off fallback | The "Fallback to the next strategy" switch **does nothing when clicked** in the mock (no handler) | Can't evaluate. The consequence of turning it off (amber Trouble, no auto-recovery) isn't stated next to the switch (F13) |
| Add own test site | Expand Test sites → "Add a test site" + Add | The field is there. "Add" does nothing in the mock, so there's no validation, no "checking without Raasta…" state, and no duplicate or conflicting-list message (A14 "Remove it there first" isn't shown) (F13) |
| Remove all test sites (State 11) | Home: warning InfoBar "No sites to test" + **Add test sites**. Connect is disabled ("Add a test site first"). Strategies: "No test sites · Add at least one site to rank strategies on." + **Add www.deviantart.com**. In the empty card: chips for deviantart, x and youtube | Understandable. There are three different "add" actions for one fix, and no "Restore the default 4". Disabling **Connect** (not just ranking) goes beyond the spec, which only says ranking can't run. The status line calls an empty list a warning ("Off · no test sites", amber tray dot) (F19) |

### S9. Maximized and small windows

- **360 × 560:** everything fits. The status line wraps to 2 lines in the Switched state.
  The "In use" badge wraps under the strategy name. "Fallback to the next strategy" wraps
  to 2 lines. The connect card and state are visible in every state. Good.
- **854 × 480:** the nav pane (232 px) plus one 520 px column. I measured the bottom of the
  Connect card in every state: at most 381 of 448 px (first start), so A15 passes. The
  status in the pane wraps ("Connected · PTCL fake / (md5)").
- **1280 × 720:** two columns. On Home, Connect (short) sits next to the expanded Bypass
  list (tall), leaving a ~230 px hole under Connect. Never bypass drops to row 2, and its
  Add field is cut off at the bottom edge (F6).
- **1536 × 864 and 1920 × 1080:** on Home, the content is **vertically centred** (CSS
  `.m-wide.is-home .pagew{margin:auto 0}`), so the page title "Home" floats mid-window with
  an empty band above it, far from the status in the pane's top-left corner. On
  Strategies, the top-5 list is split 2 + 2 + 1 across three cards, and "Show all 40"
  becomes 3 newspaper columns whose rows don't line up (one-line and two-line reasons
  mix) (F6, F7).
- **3840 × 2160:** Home is a ~1600 × 200 px island in a 3840 × 2160 window. Strategies
  with "Show all" spreads 40 rows over 8 columns of 5, and the bottom ~70% of the window
  is empty (F6, F7).

---

## Findings

Ranked by harm to real users.

| ID | Sev | Where | Problem | Why it hurts | Fix |
|---|---|---|---|---|---|
| F1 | **Major** | Home, Connected / Switched, all sizes; first start | "Blocked sites open" claims every blocked site works, but only the 4 test sites are checked. Home never names them, and setup never says which sites it ranks on | The user's own blocked site stays blocked under a green "Connected". They conclude the app is broken, with nowhere to go next | Name what was checked: card line "**DeviantArt and X open** · checked 2 min ago" (the blocked test sites, short names). Under the card: "Another site still blocked? **Add it**", which opens the add field. End of setup: InfoBar (success) "Ready. DeviantArt and X now open. Try them in your browser." Setup step 3 copy: "Find what works on your connection · tries 40 methods on DeviantArt, X, YouTube and Discord" |
| F2 | **Major** | Home: Bypass these sites, No bypass needed | Bypass's line relies on "test sites" (a Strategies word). Bypass sites are never checked, so neither "Connected" nor "No bypass needed" covers them. "No bypass needed" shows while the Bypass list holds 2 entries | The non-technical user can't tell which list to use for "make my site work". The app can declare success, or "not needed", for a site that doesn't open | Line: "**Sites you want Raasta to open.** DeviantArt and X are always included." Offer a "Check it" option on add (probe without and with Raasta and show "Blocked by your connection · opens with Raasta"), like test sites. Base "No bypass needed" on test sites **and** bypass sites, or reword it: "Your **test** sites already open…" plus "Turn on anyway if another site is blocked." (Owner question Q1) |
| F3 | **Major** | Home: Never bypass, Connected | Nothing links "a site broke" to this list. "Go direct" is jargon. It needs an exact domain. No feedback after Add (engine restart, re-check) | The likeliest outcome is that the user turns Raasta off whenever they bank, or uninstalls | Title stays. Line: "**Sites Raasta leaves alone.** If a site stops working while Raasta is on (often banks), add it here." Placeholder: "Paste the site's address, like hbl.com". Accept full URLs and strip them to the host. After Add, show in-row "Applying…" then "Applied · Raasta restarted", or an InfoBar (success). Consider a Connected-card link: "A site stopped working?" that opens this list |
| F4 | **Major** | Home, Conflict | "Quit it first" + "Try again" loops when zapret2-gui's `winws` survives its window closing (the spec's own bug report) | The user is stuck with no way forward and doesn't recognise `winws.exe` in Task Manager | Primary button "**Stop it for me**" (Raasta is elevated; ends PID 19188 after a confirm: "This stops zapret2-gui's engine. Its window may still be open."). Secondary: "Try again". Body: "zapret2-gui's engine (winws.exe) is still running, even if its window is closed. Two of these can't run at once." |
| F5 | **Major** | Home, Trouble all failing; missing states | No "No internet / provider outage" state. The failing copy blames the ISP's blocking and pushes a multi-minute re-rank. Missing: Trouble with fallback off (A5), the Connecting → falling back progress, re-rank found nothing | Misdiagnosis: users re-rank (and lose bypass) when their line is just down. Long silent "Connecting…" during fallback looks like a hang | Before declaring Trouble, probe a never-blocked control (any site that opens without Raasta). If it also fails: "**No internet connection** · Raasta will try again when you're back online." (neutral, no action). Add states: "Connecting · trying the next method (2 of 5)…"; "Trouble · fallback is off" with button "Try the next one"; "None of the 40 work on your connection right now", with a "Try again later" hint. Add one line in Trouble: "Your other sites aren't affected." (if true; Q4) |
| F6 | **Major** | Home at 720p, 1080p@125%, 1080p, 2K, 4K | Home is vertically centred (≥1200 px) and uses at most 3 columns, so a small island floats in an empty window (under 10% used at 4K). At 720p, the 2-column grid leaves a ~230 px hole under Connect and cuts off Never bypass's Add field | Directly repeats FLAWS 7, which the owner already rejected. The page title is far from the status in the pane | Top-align Home (drop `margin:auto`). Give the wide Home a real status area: a larger Connected panel spanning the first column, with a per-site status grid ("DeviantArt ✓ opens · X ✓ opens · YouTube · opens without Raasta"), last check time and the switch. Put Bypass and Never bypass in the next columns, top-aligned and stacked in one column at 2 columns (no row-height holes). Or decide on purpose to cap Home's height and say so (Q6) |
| F7 | **Major** (tech) | Strategies at ≥720p, especially Show all at 1080p / 4K | The ranked list is split column-first across 2–8 cards (1-2 / 3-4 / 5; 40 rows in 8 columns of 5). Rows across columns don't line up, and the top 5 look the same as the failing rows | Rank order, the only point of the list, is hard to follow. The bottom 60–70% of a 1080p / 4K window stays empty | Keep the ranked list **one column**, and use the width for more data per row as a table: rank · name · result ("Opens all 4") · speed · failed sites · last tested · pin. Add a divider after the last passing one: "These don't open all your test sites". Use the extra columns for Test sites and Fallback side by side |
| F8 | **Major** | Home: Switched InfoBar, Re-ranking status, pinned status, setup step 3, Error | Strategy names, "re-ranking 17 / 40", "(pinned)", "engine", "checksum" and "strategies" on the non-technical screen. The brief says no jargon on Home | Users read alarm and complexity into routine events | Switched: title "**Still working**", body "The method Raasta used stopped working, so it switched to another one by itself. Blocked sites open again." (keep the names in the status line only, or move them to a tooltip). Re-rank status: "Paused · searching for a way through (17 of 40)". Pinned: drop "(pinned)" from Home's status. Error body: "The download was damaged, so Raasta didn't install it. Nothing on this PC changed." |
| F9 | Minor | Home: Connect card, all states; No bypass needed | The state is said 3× (status, card title, On/Off label). "Turn on anyway" duplicates the enabled switch. The primary switch looks the same as Settings switches, and the word "Connect" isn't in the window | Noise, and the "no unnecessary buttons" priority is broken. The primary action doesn't stand out | Drop the "On/Off" text label next to the switch (the title already says it), or drop the card title and keep a bigger switch with "On/Off". Remove "Turn on anyway" (or keep it and disable the switch, but not both). Make the Connect card visually primary (larger control, accent tint when on) |
| F10 | Major | First start, step 1 | The kernel driver notice comes after the download has started, in 12 px text at the bottom. No warning that antivirus may flag WinDivert | Trust: a kernel driver arrives without the user agreeing. When Defender quarantines it, setup fails with a confusing checksum error | Before downloading: one screen "Raasta needs a free network driver (WinDivert) to work. Some antivirus apps warn about it. [Continue] [Cancel]". Move the note to the top of the setup card |
| F11 | Major | Error state | Only one cause is shown (checksum mismatch). Missing: GitHub unreachable or slow, antivirus removed or blocked a file, the driver failed to load. Retry is the only action | Retrying a quarantined file fails forever, and the user has no next step | Separate copy per cause, for example "Your antivirus removed a Raasta file (WinDivert64.sys). Allow it in your antivirus, then Retry." / "Couldn't reach GitHub. Check your internet, then Retry." After 2 failures, add a link "Get help". (Q5) |
| F12 | Minor | Strategies, pinned | The Pinned InfoBar has no Unpin button. The pinned row has only a filled glyph. Pin is disabled on failed rows without a reason. Pinning silently disables Fallback | Technical users have to hunt for the tiny glyph to undo | Add an **Unpin** button to the InfoBar. Add a row badge "Pinned" next to "In use". Tooltip on disabled pins: "Only strategies that open all your test sites can be pinned" |
| F13 | Minor (mock gap) | Strategies: Fallback switch, every Add / Remove | The Fallback switch has no handler. Add and remove do nothing. No validation, duplicate or "already in Never bypass" states (A14) | These flows can't be checked before build. The A14 cross-list rule is invisible | Wire them in the mock. Show: "Checking www.example.com without Raasta…", "Already in Never bypass. Move it here?", "This is one of your test sites. Remove it there first." Next to the Fallback switch, when it's off: "If the method in use stops working, Raasta will show Trouble and wait for you." |
| F14 | Minor | Re-ranking; Switched; Connecting → Connected | 17 / 40 (header and row) vs "16 of 40 tested". "Stopped working at 19:02" while the clock says 18:47. "checked 2 min ago" right after connecting. The broken strategy stays ranked #1 above the in-use #2 | Inconsistent numbers erode trust. "Best first" is visibly wrong | Use one count everywhere. Use real timestamps. "Checked just now" after connecting. After a failure, move the broken one down (or mark it "Not working since 18:44" and dim it) (Q3) |
| F15 | Minor | Setup, Re-rank, Search again | "About 3 minutes" everywhere. The spec estimates 5–8 minutes for 40 strategies (Q4) | Users think it has hung when it runs past 3 minutes | Show remaining time from real progress ("about 4 min left"), or say "5 to 8 minutes" |
| F16 | Minor | Home Trouble vs Strategies | "Search again" and "Re-rank" are the same action | Users think they are two different things | Pick one wording per audience but say they're the same, for example Home "Search again", and Strategies button "Re-rank (search again)", or use "Search again" in both |
| F17 | Minor | Strategies: Ranking card | Section "Ranking", row title "Re-rank", button "Re-rank". The section line "Raasta uses the best strategy from this ranking" refers to a list two sections further down | Redundant labels | Section "**Find the best strategy**". Row: "Last searched today at 18:42" + button "Re-rank". Keep the rule note (it's good) |
| F18 | Minor | Ranked list rows | "182 ms" has no label. "Opens all 4" includes sites that open anyway. Pass and fail are separated only by colour | Technical users guess. Colour-only separation fails for colour-blind users | "Opens all 4 · **speed 182 ms**" (or a column header in the wide table). Add the pass/fail divider (F7) |
| F19 | Minor | No test sites (State 11) | Three different add actions (Add test sites / Add www.deviantart.com / chips). Connect is disabled entirely. No "Restore defaults". Amber warning tone | Confusing. The user loses bypass with an existing working ranking | One action: "**Restore the default sites**" (the 4), plus the field. Owner decides whether Connect should still work with the last ranking (Q2) |
| F20 | Minor | Accents: light + salmon, dark + green, dark + purple | Switch "on" fill vs card: 2.0:1 (salmon light), 2.6:1 (green dark), 3.0:1 (purple dark), all below the 3:1 non-text minimum. Blue has a dark-mode variant (#4cc2ff), the others don't | On some users' accents, the main On/Off control is hard to read | Use the Windows accent shades per theme (AccentLight2 in dark, AccentDark1 in light), as Slint's Fluent palette does. Check the switch on all 4 |
| F21 | Minor | Test sites rows, Connected | Red dot + amber "Blocked by your connection" stays even when Raasta is opening the site fine | Reads as an error on a working setup | When connected: neutral dot, text "Blocked by your connection · **opens with Raasta** (182 ms)" in the success tone for the second half. Keep amber only when it fails now |
| F22 | Nit | Home, First start | Collapsed Bypass (0) and Never bypass (0) shown under the setup card | Distraction during the one-time setup | Hide the lists until setup is done |
| F23 | Minor | Strategies: Re-rank button | Starts immediately and turns protection off for minutes, with no confirm | A misclick costs minutes of blocked sites | Confirm: "Blocked sites won't open for about 5–8 minutes while Raasta tests 40 methods. [Re-rank] [Cancel]" |
| F24 | Nit | Tray | State is a ~5 px colour dot only. Connect is greyed out in Conflict / No test sites / Re-rank with no reason | Colour-blind users can't tell Connected from Trouble | Different glyph shapes (check / ! / slash) on the tray icon. Tooltip text "Raasta · Connected". Greyed item text "Connect (quit zapret2-gui first)" |
| F25 | Nit | Never bypass rows | "Bank" / "Government" labels: no UI for setting them | Unclear whether users type a label | Drop the labels, or show the host's site name automatically |
| F26 | Nit | 360 px | "In use" badge wraps under the name. Fallback title wraps to 2 lines. Status line wraps in Switched | Slightly ragged | Shorten: "Switch automatically". Put the badge in the description line |
| F27 | Nit | Mock markup | List headers are `div role="button"` without `tabindex`, so they can't be reached by keyboard | The Slint build may copy it | In Slint, make the headers focusable and toggle them with Space / Enter |

---

## Owner review: wide screens and Connect

The owner's verdict on variant-a-r2:

- Three tabs work on small screens.
- From 1080p up the screens are "a lot empty". At 4K @100% about 70% is empty.
- 480p looks fine.
- At 720p the Connect control should be bigger and more descriptive, like variant B's.

This section says where the empty space is, weighs three ways to fix it, recommends one,
and specifies the bigger Connect card. It agrees with F6 and F7 above and replaces their
fixes where they differ.

### 1. Where the space is empty (measured)

I measured each maximized size in the mock (state Connected, "Show all" closed). For each
tab: the share of the content area (right of the nav pane) not covered by a card, InfoBar,
section heading or page title, and where the empty bands are. Gutters count as empty, so
these numbers run a little higher than an eyeball estimate like "70%".

| Size | Home | Strategies | Settings |
|---|---|---|---|
| **1536 × 864** (1080p @125%) | **74% empty.** Content is centred vertically in a band from y 236 to 577 of 832: empty bands of **28% above and 31% below**. Under the Connect card there's a hole as tall as the expanded lists | **55% empty.** Column 1 (Re-rank, Test sites, Fallback) fills the height. The ranked top 5 is split over columns 2–3 and ends after about 3 rows, so **the right two-thirds is empty below y ≈ 230** | **76% empty.** Four short cards in one row, all above y 438 |
| **1920 × 1080** | **79% empty.** Band from y 344 to 685 of 1048: **33% above and 35% below**. Three cards, nothing else | **70% empty.** Column 1 ends at y 880. The top 5 is spread across columns 2–4 (2 + 2 + 1 rows), so **columns 2–4 are empty below y ≈ 200**, about 60% of the window | **85% empty.** Everything is above y 294; the rest of the window is blank |
| **2560 × 1440** | **89% empty.** Band from y 524 to 865 of 1408: **37% above and 39% below**. The right 15% is unused too (content stops at x 1944 of 2280) | **82% empty.** Column 1 ends at y 819. Columns 2–5 hold the 5 rows in one strip at the top | **90% empty.** Top 294 px only |
| **3840 × 2160** (4K @100%) | **95% empty.** One strip from y 884 to 1225 of 2128: **42% above and 42% below**, and the right **27%** unused (content stops at x 2584 of 3560) | **91% empty.** Column 1 ends at y 880, so **the bottom 59% is blank across the full width**. Columns 2–9 hold 5 rows. With "Show all", 40 rows run as 8 columns of 5 and the bottom ~70% is still empty | **96% empty.** Top 294 px only |

**Why it happens.** The pages have too little content for the width, and the layout adds
columns instead of content: 3 cards on Home, 5 rows on Strategies, 4 cards on Settings.
More columns only spread the same few items further apart. Vertical centring on Home
turns that into empty bands on both sides. No column rule fixes this. The page needs
**content that grows with the window**: things that get longer (rows of a table, a log,
a per-site list) rather than wider.

### 2. Three wide-layout proposals

#### (a) One dashboard from about 1280 px: no tabs

A big status and Connect panel on the left, a "Sites" column with the three lists, and a
"Strategies" column with Re-rank and the ranked list. Settings moves to a gear button.

- **Gains.** Fills 1280–1920 well. One screen, nothing to switch between. Technical users
  see everything at once.
- **Cost for non-technical users: high.** It undoes the owner's own rule from FLAWS 3:
  ranking and strategies go back onto the main screen, with pins, "Re-rank" and 40
  strategy names in plain view. The screen also changes completely when someone
  maximizes the window, so they learn two layouts. At 4K it still runs out of content
  (three columns of short lists leave the bottom half empty), so it doesn't solve 4K.
- **Cost for low-RAM Slint: medium.** All three views exist at once, instead of one page.
  That's a few hundred more elements, which is still small. More of the window repaints
  on each state change.
- **Verdict:** not recommended as the main answer. It fits only 1280–1920, and only by
  breaking the simple/advanced split.

#### (b) Fill the space with real data, keep the pages

Keep Home, Strategies and Settings (tabs below 640, nav pane above). Give each page
content that grows with the window:

- **Home**
  - **"Your sites" panel.** One row per test site and bypass site: name, "Blocked by
    your connection" / "Opens without Raasta", "Opens now · 182 ms" or "Doesn't open",
    and the last check time. This is the panel that fixes F1 and F2: the user sees
    *which* sites work.
  - **Activity.** Plain sentences, newest first: "18:44 Checked your sites: all open",
    "19:02 Switched to another method: DeviantArt stopped opening", "18:42 Search
    finished: 5 of 40 work". It shows more rows as the window grows.
  - Bypass and Never bypass, expanded.
- **Strategies**
  - **The ranked list as a table** with one column per test site (✓ / ✗ and the time),
    then result, speed, last tested and pin.
  - All 40 rows once the window is tall enough, with a divider after the passing ones.
    The table fills the height, not the width.
- **Gains.** Every pixel is something the user can use. The panel answers "is it working
  *for my site*?", which the narrow window can't show. Nothing advanced moves to Home.
- **Cost for non-technical users: low**, with one condition: the log must use plain
  sentences, never engine output. The per-site table columns are technical, but they
  stay on Strategies.
- **Cost for low-RAM Slint: low to medium.**
  - Plain text, dots and dividers: no charts, sparklines, shadows, blur or animated
    rings (variant B's pulsing ring is out).
  - Use a `ListView` for the table and the log.
  - Keep the log in memory with a hard cap (for example the last 100 events, a few KB)
    and drop it when the window closes, as A10 requires.
  - The per-site panel needs a result for every bypass site, so bypass sites must be
    probed too. That's a small amount of extra traffic during health checks (owner
    question Q1).
- **Verdict: recommended**, with a width cap from (c).

#### (c) Cap the content width and centre it

For example a 1200 px sheet in the middle of any window.

- **Gains.** The cheapest option, with no new content. Lines stay readable.
- **Cost for non-technical users: none.**
- **Cost for Slint: none.**
- **Problem.** It doesn't do what the owner asked: at 1080p the sides are still empty,
  and at 4K about 70% is still empty, just symmetrical. FLAWS 7 already rejected "one
  centred strip".
- **Verdict:** use it only as a ceiling on (b). Content stops growing at about **2560 px
  wide**, so at 4K the sheet is centred with modest margins, and the height is filled by
  the table and the log.

**A fact the owner should know: framebuffer cost.** With Slint's software renderer the
window's pixel buffer costs width × height × 4 bytes, whatever the layout:

| Window size | Buffer |
|---|---|
| 380 × 560 | 0.85 MB |
| 1920 × 1080 | 8.3 MB |
| 3840 × 2160 | 33 MB |

So a maximized 4K window alone is more than D1's whole 35 MB tray budget, before any
layout. Two consequences:

- D1 "window open" should be measured at the default size, and reported separately for
  maximized windows.
- Closing the window must free the buffer (A10).

Layout choice changes this very little. Avoid animations over large areas; small
progress bars are fine, because only their dirty region repaints.

### 3. Recommendation: (b) inside a 2560 px cap, top-aligned, pages kept

Rules:

- Below 640: tabs, as now.
- From 640: the nav pane, with content **top-aligned**. Remove the vertical centring.
- Home columns:

  | Content width | Columns |
  |---|---|
  | 640–1099 | 1 |
  | 1100–1699 | 2: Connect + Your sites, then the lists |
  | 1700 and up | 3: Connect + Your sites, then the lists, then Activity |

- Strategies: column 1 holds Re-rank, Test sites and Fallback. **One** table fills the
  rest, and its height decides how many rows show (top 5 + "Show all" only when they
  don't fit).
- Settings stays short: two columns, top-aligned. Settings is allowed to be short.
- Content stops growing at 2560 px and is centred beyond that.

**720p (1280 × 720), Home**

```
+----------+----------------------------------------------------------------+
| (shield) | Home                                                           |
| Raasta   | +-----------------------------+ +----------------------------+ |
| * Conn.  | |  (shield)  Connected        | | Bypass these sites      2  | |
|          | |  DeviantArt and X open      | | Sites you want Raasta to   | |
| > Home   | |  checked 2 min ago          | | open. Blocked test sites   | |
|   Strat. | |                             | | are always included.       | |
|   Sett.  | |     [   Disconnect   ]      | |  st.deviantart.net      x  | |
|          | |  Using PTCL fake (md5)      | |  [add a site.....] [Add]   | |
|          | +-----------------------------+ +----------------------------+ |
|          | | Your sites                  | +----------------------------+ |
|          | |  * DeviantArt  opens 182 ms | | Never bypass            3  | |
|          | |  * X           opens  95 ms | | Sites Raasta leaves alone. | |
|          | |  o YouTube  opens w/o Raasta| | If a site stops working    | |
|          | |  o Discord  opens w/o Raasta| | while Raasta is on, add it.| |
|          | +-----------------------------+ |  www.hbl.com            x  | |
+----------+---------------------------------+----------------------------+-+
```

**1080p (1920 × 1080), Home**

```
+---------+------------------------------------------------------------------------------+
| Raasta  | Home                                                                         |
| * Conn. | +------------------------+ +------------------------+ +--------------------+ |
|         | | Connected   (big)      | | Bypass these sites   2 | | Activity           | |
| > Home  | | DeviantArt and X open  | |  ...rows...            | | 18:44 Checked your | |
|  Strat. | | [   Disconnect   ]     | |  [add.......] [Add]    | |  sites: all open   | |
|  Sett.  | +------------------------+ +------------------------+ | 18:42 Search done: | |
|         | | Your sites             | | Never bypass         3 | |  5 of 40 work      | |
|         | |  * DeviantArt  182 ms  | |  ...rows...            | | 17:10 Turned on    | |
|         | |  * X            95 ms  | |  [add.......] [Add]    | | 17:09 Raasta       | |
|         | |  o YouTube   no need   | +------------------------+ |  started           | |
|         | |  o Discord   no need   |                            | ... (grows to the  | |
|         | |  + bypass sites, each  |                            |  bottom, scrolls)  | |
|         | |    with its own result |                            |                    | |
|         | +------------------------+                            +--------------------+ |
+---------+------------------------------------------------------------------------------+
```

**1080p, Strategies** (same frame)

```
| Re-rank card + rule   | Ranked strategies   5 of 40 open all your sites · 18:42             |
| Test sites (expanded) | #  Strategy               DeviantArt  X      YouTube Discord Speed Pin|
| Fallback switch       | 1  PTCL fake (md5)  In use  ok 182    ok 95  ok      ok      182   o  |
|                       | 2  PTCL hostfakesplit       ok 195    ok 101 ok      ok      195   o  |
|                       | ... passing rows ...                                                 |
|                       | ---- These don't open all your test sites ----                       |
|                       | 6  kinlay0 SIMPLE FAKE ALT3  x        ok     ok      ok       -    -  |
|                       | ... rows continue to the bottom of the window (about 18 at 1080p) ...|
```

**4K (3840 × 2160), Home: 2560 px sheet, centred**

```
|<-- 360 margin -->|<------------------------ 2560 content ------------------------>|<- margin ->|
|                  | Home                                                           |
|                  | [Connected panel ] [Bypass these sites ] [Activity                ] |
|                  | [Your sites:     ] [  all rows        ] [ 18:44 Checked ...       ] |
|                  | [ every test and ] [Never bypass      ] [ ...                     ] |
|                  | [ bypass site,   ] [  all rows        ] [ ... about 45 rows,      ] |
|                  | [ result + time  ] [                  ] [  fills the height       ] |
```

At 4K, Strategies shows all 40 rows of the table without "Show all" (40 rows × about
44 px ≈ 1760 px). That fills the height with real data.

**Honest expectation.** (b) brings 1080p Home from 79% empty to roughly 35–45%, and
Strategies to under 30% (estimates; I haven't built it). At 4K, Home will still have
margins and some empty space in the shorter columns, because a user has maybe 6 sites and
a short log. More filling than that would be padding. If the owner wants 4K Home
completely full, the only honest extra content is the Strategies table. That's option (a)
at ≥2560 only, and the owner has to decide (new question Q10 below).

### 4. A bigger, more descriptive Connect card (from 720p)

**What variant B gets right** (checked at 720p in `variant-b-one-page.html`):

- A 120 px round button with a power glyph and a **verb** ("Disconnect").
- A 20 px semibold state ("Connected").
- One line that **counts sites**: "All 3 sites get through · checked 2 min ago".
- It's the clear centre of attention, in its own area.

**What not to copy:**

- The pulsing ring animation (a cost for the software renderer, and noise).
- The button saying "Disconnect" in big letters while the state says "Connected". At a
  glance some users read the button's word as the state. Keep the verb small and clearly
  on a button.

**Spec for variant A's card, from 640 px wide and 600 px tall:**

- **Size:** the full column width (360–520 px), about 200–230 px tall. Content centred.
- **Top: state icon + state.** A 48 px shield (success, warning or neutral colour) and the
  state in 20 px semibold ("Connected").
- **Line 1: what works.** 14 px, the main text colour, naming the sites (F1).
- **Line 2: freshness and detail.** 12 px, secondary colour: "Checked 2 min ago · using
  PTCL fake (md5)". The strategy name is allowed here because the brief allows it in the
  state line, and nowhere else on Home.
- **Button:** one pill-shaped button, 200 × 40 px, 14 px semibold.
  - Accent fill for **Connect** (the action that helps).
  - Standard style for **Disconnect** (so a filled accent button never means "you're
    connected").
  - It replaces the switch, so "On/Off" disappears and the state is said once (F9).
  - The words match the tray menu: Connect / Disconnect.
- **No progress ring.** Use a thin 2 px progress bar under line 2, only while connecting
  or searching.
- **Below 640 wide, or under 600 tall (480p):** keep today's compact row (icon, state,
  line, control), with the improved line 1. This keeps the 480p rule, which the owner
  says works now.

**State text:**

| State | Big state | Line 1 | Line 2 | Button |
|---|---|---|---|---|
| Off | Off | Blocked sites won't open | Turn on to open DeviantArt and X | **Connect** (accent) |
| Connecting | Connecting… | Starting and checking your sites | Trying the best method first · bar | Cancel |
| Connecting, falling back | Connecting… | The first method didn't work, trying the next | 2 of 5 · bar | Cancel |
| Connected | Connected | DeviantArt and X open | Checked 2 min ago · using PTCL fake (md5) | Disconnect |
| Switched | Connected | DeviantArt and X open again | Switched to another method by itself at 19:02 | Disconnect |
| Trouble (all failing) | Sites don't open | DeviantArt and X are blocked again | Your provider may have changed how it blocks | **Search again** (accent) + Disconnect |
| Trouble, fallback off | Sites don't open | DeviantArt is blocked with PTCL fake (md5) | Automatic switching is off | **Try the next one** (accent) |
| No internet | No internet | Raasta will try again when you're back online | Last worked at 18:44 | Disconnect |
| Searching (re-rank) | Searching… | Testing 17 of 40 methods | Blocked sites won't open until it finishes · bar | Cancel |
| No bypass needed | Not needed | DeviantArt and X already open without Raasta | Still blocked somewhere? Add the site below | Connect (standard, not accent) |
| Conflict | Can't connect | zapret2-gui's engine is running | winws.exe, PID 19188 | **Stop it for me** (accent) |
| Setup error | Not installed | The download was damaged, nothing was changed | Check your antivirus if this repeats | **Retry** (accent) |
| No test sites | Can't check | Add a site to test, like DeviantArt | Raasta needs one to know it's working | **Restore default sites** (accent) |

With this card, the separate InfoBar is only needed for messages that don't fit two lines
(the setup error details, the Pinned note). Most states then show **one** message
instead of three (F9).

---

## What works and must be kept

- **Home's structure:** status, one switch, one InfoBar slot, two collapsed lists. It's
  calm at 380×560 and the state is readable in under a second.
- **Ranking is off Home.** Strategies holds Re-rank, the rule, Test sites, Fallback and
  the list.
- **The rule sentence**, "Finds the strategy that opens all your test sites, then picks
  the fastest", and the Test sites note "must not break one that already opens".
- **Test site labels** "Blocked by your connection" / "Opens without Raasta" (with
  "opens with Raasta, 182 ms" when connected) explain the controls idea without the
  word "control".
- **The honest "No bypass needed" message**, and the Strategies InfoBar explaining why
  ranking is pointless there.
- **Failing state:** one clear accent action, and it says what happens meanwhile ("blocked
  sites won't open meanwhile").
- **Conflict names the process and PID.** The Error copy says "Nothing on this PC was
  changed."
- **Setup** as a 3-step checklist with real numbers ("3.1 of 9.9 MB") and "You can close
  this window; setup carries on in the tray."
- **Re-rank progress** with partial results ("Results so far") and Cancel.
- **480p rule holds:** Connect and the state are visible without scrolling in every state.
- **Middle ellipsis** for long domains. One-line purpose text under every section.

---

## Open product questions (owner only)

- **Q1.** What does Raasta bypass by default? The spec mentions shipped lists and
  IP-range rules (A14). If the shipped list already covers many blocked sites, "Bypass
  these sites" is for extras only, and Home can honestly say "Blocked sites open". If
  only the test sites and the user's list are bypassed, Home must say exactly which sites
  (F1, F2). Should sites in Bypass also be health-checked?
- **Q2.** With zero test sites, should **Connect** still work using the last ranking, or
  is it right to block it (the mock blocks it; the spec only blocks ranking)?
- **Q3.** After a health-check failure, does the failed strategy drop in the ranking, or
  stay #1 until the next re-rank? Can it come back later (PTCL may block intermittently)?
- **Q4.** In Trouble with the switch On, does the running engine harm anything (for
  example break the sites that opened before)? Should the app turn itself off?
- **Q5.** Which setup failures need their own message: GitHub unreachable, antivirus
  quarantine, driver blocked by Windows security settings? Is there a fallback download
  source?
- **Q6.** For Home at ≥1080p, is the goal to fill the space (a status panel with per-site
  status), or to accept a compact Home and only fill Strategies? FLAWS 7 says fill, but
  Home has 3 cards of content.
- **Q7.** May Raasta end another program's `winws` process ("Stop it for me") after
  confirmation, or must it only ask the user to do it?
- **Q8.** Should re-ranking keep the current strategy running between probes, or must
  protection stay fully off for the whole run (A7 says bypass off)? This decides how
  scary the Re-rank confirmation needs to be.
- **Q9.** Is "strategy" the word for technical users, or would "method" read better to
  both audiences (it already reads more naturally in "Find the best way through")?
- **Q10.** At 2560 px and wider, may the Strategies table appear next to Home (a
  dashboard only on very wide screens), or must strategies stay on their own page at
  every size? This decides whether 4K Home can be fully filled.
