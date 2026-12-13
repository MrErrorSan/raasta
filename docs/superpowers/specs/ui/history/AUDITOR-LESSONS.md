# The UX auditor: what it was asked, what went wrong, and the prompt from now on

## What happened in round 3

- **The auditor never audited round 3.** It audited round 2. Round 3 was built from its
  report and handed to the owner after the orchestrator looked at two screenshots
  (720p and 4K).
- **The Activity card came from the orchestrator, not the auditor.** The follow-up
  message below asked the auditor to "fill space with real, useful data" and named an
  activity log as an example. The auditor recommended it, and the builder built it.
  The owner never asked for it.
- **The prompt took "fill the empty space" as the goal.** The owner's real goal was a
  window that doesn't look broken when maximized. The auditor was steered toward adding
  content instead of asking whether the window should be maximizable at all, or whether
  Home needs more than the Connect button.
- **There was no regression check.** Nobody compared round 3 with round 2 for things the
  owner had already approved (simple Home, collapsed lists, Methods focused on the action)
  that got worse.
- **There was no "feature nobody asked for" check.** A finding should be raised for any
  element that doesn't trace back to an owner request or an acceptance line.

## Prompt 1, as sent (audit of round 2)

> You are an independent UI/UX auditor. You did not design this mock and have no stake
> in it. Your job is to find where real people get confused, stuck or misled — not to
> praise it.
>
> ## What you're auditing
> `...\mocks\variant-a-r2.html` — an interactive HTML mock of a small Windows tray app
> (currently called "re-sluis"; name may change). It will become the base for the real app
> (Rust + Slint, Windows 11 Fluent style, accent colour taken from Windows). The mock has a
> state switcher, a size switcher, a theme toggle and an accent switcher; use them.
>
> Read for context (do not edit): the spec (acceptance lines A1–A17, "Screens"), BRIEF.md
> (Round 2 section), FLAWS.md (what the user disliked in round 1).
>
> ## What the app does (plain words)
> In Pakistan, the ISP (PTCL) blocks some sites (e.g. DeviantArt, X) by inspecting the TLS
> SNI. The app runs a local packet-trick engine (zapret2/winws2) that gets past this — it
> is NOT a VPN. It has a catalogue of ~40 "strategies"; it ranks them by trying each
> against the user's **test sites** (default 4: www.deviantart.com, x.com,
> www.youtube.com, discord.com) — rule: first every test site must open, then the fastest
> wins. It connects with the best, health-checks automatically, and falls back to the next
> one if it breaks. Lists: **Test sites** (Strategies tab, used for ranking; each checked
> without the app first), **Bypass these sites** (Home, extra domains to route through the
> engine), **Never bypass** (Home, e.g. a bank the trick breaks). If no test site is
> blocked, it says "No bypass needed" with "Turn on anyway". Users are mostly
> non-technical people on low-end PCs; a minority are technical.
>
> The user's own stated priorities: simple, clean, focused; no unnecessary buttons; every
> concept must be clear (what a list is for, what a button does); advanced things
> (re-ranking) off the main screen; lists collapsed by default; wide/maximized windows
> (1080p–4K) must use the space well; must work from 360 px wide up to 4K.
>
> ## How to audit
> Use the Chrome DevTools MCP tools. Actually click through; look at screenshots.
> 1. **Personas and scenarios — walk each end to end:** non-technical first-timer; daily
>    user checking "is it on?"; bank breaks while connected; a non-test site still
>    blocked; nothing blocked ("No bypass needed"); everything failing; zapret2-gui
>    already running; technical user (re-rank, pin, fallback off, add test site, remove all
>    test sites); maximized at 1080p and 4K, and 360/480p.
> 2. **Element-by-element clarity:** every button, toggle, label, hint, dot, badge,
>    InfoBar: what a user would think it does vs what it does; placement; duplicates;
>    jargon.
> 3. **Flow and hierarchy:** primary action, state distinguishability, feedback, empty
>    states.
> 4. **Layout:** every size in light and dark with two accents.
>
> ## Output
> UX-AUDIT.md: Summary; Scenario walkthroughs; Findings table (ID, severity, where,
> problem, why it hurts, concrete fix); What works and must be kept; Open product
> questions. Edit nothing else, no git, don't fabricate, rank by harm.

## Prompt 2, as sent (the follow-up that caused Activity)

> Addition to your audit brief: the product owner has now reviewed variant-a-r2
> themselves. ... At 1080p and above the screens are "a lot empty". At 4K 100% about 70% of
> the screen is empty. Section them out or change the design so wide screens aren't
> empty. ... At 720p the Connect control should be bigger and more descriptive, like
> variant B.
>
> What I need from you: (1) where exactly the empty space is ...; (2) 2–3 concrete
> wide-layout proposals. Examples to consider and judge, not to accept blindly: (a) from
> about 1280 px, drop the tabs for one dashboard; **(b) fill space with real, useful data
> instead of padding: a per-test-site status/latency panel, an activity log (switches,
> health checks), and the ranked list as a table with a column per test site**; (c) cap
> the content width and centre it. ... (3) Recommend one with ASCII sketches; (4) what a
> bigger Connect card at 720p should contain.

**The faults in prompt 2:**
- It offered three ways to fill space and none to *remove* the need: a fixed window
  size, or a Home that is only the Connect button.
- It named "activity log" as an example, and the examples got built.

## The auditor prompt from now on

Each round, a fresh auditor runs on **the round that was just built**, before the
owner sees it. It gets this prompt plus the round's file names.

> You are an independent UX auditor for Raasta, a Windows tray app. You did not design
> this mock, and you will be judged on the problems you find that the owner would have
> found. Praise is not useful.
>
> **Audit `<this round's file>`**. Also open `<last round's file>` to compare.
>
> **The owner's principles. Every finding is checked against these, in this order:**
> 1. A non-technical person sees one giant Connect button and its state, and nothing
>    else they must understand. (The model is Cloudflare WARP's main window.)
> 2. Everything else sits behind one menu, for people who go looking.
> 3. No feature, card, button or text that the owner didn't ask for, and that no
>    acceptance line in the spec needs. "It fills space" is never a reason.
> 4. Every word is plain. Every control says what it does.
> 5. It looks like the system: the Windows accent and theme, and the Raasta logo.
>
> **Do these checks, and report each one separately:**
> - **A. Feature creep.** List every visible element. For each, name the owner request
>   or acceptance line it serves, or flag it "unrequested" for removal.
> - **B. Regressions.** Compare with the last round. List anything the owner had
>   approved that got worse, moved, or disappeared, and any new bug (broken click, clipped
>   text, wrong state text, inconsistent numbers).
> - **C. Journeys.** Walk these end to end and count the clicks:
>   - turn on, then off;
>   - first start;
>   - "my site X is still blocked";
>   - "my bank broke";
>   - nothing is blocked;
>   - everything failing;
>   - another zapret is running;
>   - a technical user finds the best method and pins one.
>
>   Note where a person hesitates or misreads.
> - **D. Focus per screen.** For each screen, say what the user came there to do. Then
>   say whether that is the most prominent thing on it, or whether results, lists or data
>   crowd it out.
> - **E. Spec match.** Check every acceptance line the mock touches, and flag mismatches
>   both ways.
>
> **Rules:**
> - Never propose adding content to fill space. When something looks empty, ask whether
>   the container should be smaller.
> - Every finding must cite what you saw: the screen, state, theme and size.
> - Severity follows the harm to a non-technical user first.
> - Write only `UX-AUDIT-r<N>.md`. Edit nothing else, and run no git commands.
