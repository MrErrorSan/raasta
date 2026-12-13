# Round 3: why it missed (owner review, 2026-12-13)

Round 4 is a new structure. See [ROUND-4-DIRECTION.md](ROUND-4-DIRECTION.md).

1. **Junk added to fill space.** The Activity card was never asked for. It came from the
   orchestrator's own suggestion to the auditor (see [AUDITOR-LESSONS.md](AUDITOR-LESSONS.md)).
2. **The Methods page was all results.** The ranked table took most of the screen. A
   person comes to Methods to *do* things (find the best method, edit test sites, pin
   one), not to read a 40-row table.
3. **Add, check and remove happened in three places.** A test site was added in the Test
   sites card, its result read in the table, and removing it meant going back to the
   card to find it again.
4. **Three tabs was too many.** The front should be one giant Connect button, like WARP.
   Everything else goes behind a menu.
5. **The chosen logo wasn't used.**
6. **Two site lists (bypass and never bypass) make no sense together.** It's one list
   and a mode.
7. **The wide-window problem was solved by adding content.** It should have been solved
   by questioning the window: it's now fixed size, with no maximize.
8. **Round 3 wasn't audited before the owner saw it.** Every change brought new
   problems.

# Round 2: why it missed (owner review + UX audit, 2026-12-13)

Sources: the owner's own review and [UX-AUDIT-r2.md](UX-AUDIT-r2.md). Round 3 changes only what
is listed here. Everything else in round 2 stays.

1. **Wide windows look empty.** The owner said 1080p and above are "a lot empty" and 4K
   about 70% empty. Measured: Home is 79% empty at 1920x1080 and 95% at 4K, and
   Strategies is 70% and 91%. Three cards spread across 1–9 columns and centred
   vertically can't fill a screen.
2. **Connect is too small at 720p.** The owner wants it bigger and more descriptive, like
   variant B.
3. **"Connected · blocked sites open" claims more than was checked.** Home never says
   *which* sites open. A user whose own site is still blocked gets no explanation and no
   next step (audit F1, F2).
4. **Home explains Bypass with "test sites"**, a word that only exists on Strategies. The
   three lists still blur together.
5. **Never bypass is hard to find** when a site breaks, and "go direct" is jargon (F3).
6. **Recovery dead ends:**
   - Conflict: "Quit it first" loops, because zapret2-gui's engine keeps running after
     its window closes.
   - There's no "No internet" state.
   - Setup errors cover only a bad checksum.
   - The driver notice comes after the download has started.
7. **Jargon and duplicates on Home:** strategy names in messages, "(pinned)", "Search
   again" vs "Re-rank", and "Turn on anyway" next to the switch. Several states stack up
   to three messages.
8. **The ranked list is split into newspaper columns**, so the rank order is hard to
   follow.

# Round 1: why it missed (user review, 2026-12-13)

Chosen direction: **variant A** (tabs, thinkvision-control). Round 2 changes only what's
below. Everything else in A stays.

1. **Unclear concepts.** The user couldn't tell what the site lists are for: are they
   controls, the sites ranking runs on, or the sites the bypass applies to? Only C said
   "no sites to rank on". Round 1 mixed three ideas (test sites, controls, bypass list)
   in one list on Home.
2. **The ranking rule was never shown.** Nobody could see what Re-rank optimises. The
   rule is: **first, every test site must open; then the fastest.** It must be stated in
   plain words where Re-rank is.
3. **Re-rank on Home is wrong.** Ranking is for somewhat advanced users. Home is for a
   non-technical user: Connect and the state, nothing about ranking (except first-start
   setup, which happens once).
4. **Lists took the front of the screen.** "Bypass these sites" and "Never bypass" must
   be collapsed by default. **Every list is collapsed by default** to save space.
5. **No "you don't need this" answer.** If the test sites open without any bypass, the
   app must say so plainly ("These sites already open on your connection. Turning
   Raasta on won't change anything."), and still let the user apply a strategy anyway.
6. **Extra buttons with unclear meaning.** "Check now" next to the bypass list read as
   "re-rank?". Remove buttons that aren't needed: health checks are automatic.
7. **Wide screens are mostly empty.** At 1080p and above, A used a capped column and
   left most of the screen blank. Wide layouts must use the width: content flows into
   several columns of cards, not one centred strip.
8. **Audit one variant fully.** From now on, one variant (A) gets a full audit at every
   size and state, not three shallow ones.
