# Round 4 direction: WARP front, Clash Verge-style preferences, one site list

Written 2026-12-13 after the owner's review of round 3. Read the round-3 section in
[FLAWS.md](FLAWS.md) for why round 3 missed, and [AUDITOR-LESSONS.md](AUDITOR-LESSONS.md)
for how audits change.

## 1. What the owner asked for

- **The front is one giant Connect button**, like Cloudflare WARP. That's all a
  non-technical user sees.
- **Everything else is behind a menu**, as WARP does it: menu, then Preferences.
- **Remove Activity** and anything else nobody asked for.
- **The ranked list mustn't dominate.** The Methods screen is for the actions a person
  came to do, not for showing results.
- **Two screens, not three.** Settings folds in.
- **Use the chosen logo:** the winding-road tile in crimson.
- **Consider removing maximize.**
- **One site list, not two.** Whitelist or blacklist, not both.
- **Take inspiration from Clash Verge,** but keep Raasta much simpler.

## 2. Clash Verge Rev: what it does and what we take

I read it from its source (`clash-verge-rev/src/components/home/*`,
`src/locales/en/home.json`). The Home page is a grid of cards. Each card can be hidden in
a "Home settings" dialog.

| Clash Verge element | What it does | Take for Raasta? |
|---|---|---|
| **Proxy mode card** | Three segmented buttons (Rule / Global / Direct) with icons. Under them sits **one line describing the selected mode**, e.g. "Forward all network requests through the selected proxy." | **Yes.** This is our whitelist/blacklist answer (§3): a two-way segmented control with a one-line description under it. |
| **Current node card** | The active node's name, a **signal-bars icon** with words ("Good latency", "High latency", "Timeout"), a **delay check** button, and a dropdown to pick another node. Sort by default, latency or name. Auto-check every 5 minutes. Colours: under 200 ms good, over 500 ms bad. | **Yes, as the Methods core.** "Using: PTCL fake (md5)", signal bars with words, **Find the best method**, and a dropdown of the ranked methods to pin one. **The ranked list lives inside that dropdown, not in a full table.** |
| **Website tests card** | Small tiles in a grid (icon and name; after a test, the time), a "test all" button and a "+" button. Defaults: Apple, GitHub, Google, YouTube. | **Yes, for Test sites:** compact tiles, each with a status dot and time, plus "+". It replaces the list rows. |
| System proxy / TUN card | Two toggles with status words. | No. Raasta has one engine mode. |
| Profile card, traffic graph, IP info, system info, Clash info | Subscription and diagnostics. | **No.** That's the "a lot in one page" part. The traffic graph also costs a lot of RAM. |
| Home settings dialog (hide cards) | Lets users customise Home. | No. Raasta's front has nothing to customise. |
| Sidebar with 8 pages (Home, Proxies, Profiles, Connections, Rules, Logs, Unlock, Settings) | For power users. | No. Raasta has two screens. |

**The lesson:** Clash Verge is clear because every card does one job, says its state in
words (not just colours), and puts lists behind a dropdown. It's heavy because it has
13 cards and 8 pages. Raasta takes the card idiom and keeps 3 cards.

## 3. Whitelist or blacklist: the deep dive

**How zapret filters, from the installed zapret2-gui v1.6.0:**

- `--hostlist=<file>`: the trick applies **only** to the domains in the file.
- `--hostlist-exclude=<file>`: never to these. Exclusions always win.
- **The shipped include list is not for Pakistan.** `list-general.txt` has 88 domains,
  mostly DoH servers, YouTube and Discord, built for Russia. DeviantArt isn't on it.
- **26 of the 29 kinlay0 strategies also use `--ipset=ipset-all.txt`:** 33,048 IP ranges,
  plus game ports. They touch traffic well beyond any domain list. So with those
  strategies a "whitelist" isn't one: they bypass a huge IP set whatever the list says.
- The PTCL methods we tested use hostlists only.

**What that means for the UI:** both lists together is confusing, as the owner says. It
also *can't be honest* while ipset strategies are in the catalogue. The clean model is
**one mode and one list**, Clash Verge style:

| Mode (segmented) | Description line under it | What the list means | Engine arguments |
|---|---|---|---|
| **Only these sites** | "Raasta opens only the sites in your list. Everything else is untouched." | The sites to open. The blocked test sites are added automatically. | `--hostlist=<user list>`. The catalogue import **removes `--ipset` and the shipped hostlist** from every strategy, so the mode tells the truth. |
| **All sites except these** | "Raasta works on every site. Add a site here if it breaks with Raasta on." | The sites to leave alone. | No `--hostlist` (catch-all on ports 80/443); `--hostlist-exclude=<user list>`. |

**The trade-offs (the owner's call, §5 Q1):**

- **Only these sites:** the safest choice. Nothing else is touched, so banks and games
  can't break. The cost: a non-technical user must add every new blocked site. WARP
  doesn't make you do that.
- **All sites except these:** this is the WARP feel (everything just works), and it
  matches how the kinlay0 strategies were meant to run. The cost: the trick runs on every
  HTTPS connection. Some sites may break, and the user has to know to add them. The CPU
  cost is small, because only the first packets of each connection are touched.

**What this changes in the spec:**
- A4b and A14 merge into one list with a mode, and `config.toml` gets `mode` and `sites`.
- The plan's "both user lists in every strategy" rule becomes: "the import strips ipset
  and the shipped hostlists, and the app adds the mode's one argument."
- The test sites stay separate: they decide ranking, not routing. In "Only these sites"
  mode, the blocked test sites are always included.

## 4. Proposed round 4 structure

**Main window**: fixed, about 360 × 520. No maximize. It isn't resizable, like WARP.

```
+--------------------------------------+
| [road-tile] Raasta             [≡]   |   ≡ opens Preferences
|                                      |
|                                      |
|            .------------.            |
|           /              \           |
|          |     ( ⏻ )      |          |   giant round button
|           \              /           |   accent when On
|            '------------'            |
|                                      |
|              Connected               |   20 px
|        DeviantArt and X open         |   one line naming sites
|                                      |
|  [ one message slot, only when     ] |   e.g. conflict: Stop it for me
|  [ there's something to act on     ] |
+--------------------------------------+
```

**Preferences**: one window, fixed width about 480, scrolls, with three cards in
Clash Verge style:

```
+------------------------------------------------+
| ← Preferences                                  |
|                                                |
| Sites                                          |
|  [ Only these sites | All sites except these ] |
|  Raasta opens only the sites in your list.     |
|  ▸ Your list (3)            collapsed          |
|                                                |
| Method                                         |
|  Using: PTCL fake (md5)   ▂▄▆ Good · 182 ms    |
|  [ Find the best method ]   [ Choose ▾ ]       |
|  Finds the method that opens all your test     |
|  sites, then picks the fastest.                |
|  Test sites  [DeviantArt ●][X ●][YouTube ○]    |
|              [Discord ○][ + ]                  |
|  Switch automatically if it stops working [on] |
|                                                |
| General                                        |
|  Start with Windows [off] · Check every 5 min  |
|  Open config folder · About Raasta             |
+------------------------------------------------+
```

- **Choose ▾** opens the ranked methods (Clash Verge's node dropdown): name, signal bars
  and words, and "Opens all 4" / "Opens 3 of 4". Picking one pins it.
- There's no table and no Activity anywhere.
- **The cost of a fixed window:** spec A15 (any window size, 480p to 4K) and all the
  wide-layout work go away. That's simpler to build and test, and RAM stays lower (a
  smaller software-rendered framebuffer). It reverses the owner's earlier "must work
  maximized" request, so the owner confirms it (§5 Q2).

## 5. Owner's answers (2026-12-13)

- **Q1 Default mode:** **All sites except these**.
- **Q2 Window:** fixed size with no maximize, provided it stays readable on a 480p screen
  and on a scaled 4K screen.
  - Windows display scaling multiplies logical px: 360×520 becomes 540×780 at 150%.
  - At 4K 100% it's as small as every other Windows app.
  - On 480p the work area is about 432 px tall, so a compact 360×420 layout is used.
  - The mock draws the window to scale on each screen so the owner can check this.
- **Q3 Preferences:** first answered "slides over the main window". Then the owner
  chose a **fixed main window and a resizable Preferences**, so Preferences becomes
  **its own resizable window**. A panel inside a fixed window can't be resized on its
  own.
  - Minimum 420×560.
  - One column below 900 px; two columns from 900 px (Sites | Method + General).
  - Content capped at 1200 px and centred.
  - The window is freed on close, so tray RAM is unchanged.
- **Also from the owner:** each test site is added, checked and removed in the same
  place, never across two cards.
