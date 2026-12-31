# Raasta website: mock brief, round 1

30 Dec 2026, after 2 rounds. Three landing-page mocks to choose from. Nothing here is final or published.

## Round 2 (31 Dec 2026): what changed

The owner chose B and asked for refinement: [b2.html](b2.html). Why: [FLAWS.md](../FLAWS.md).

- **The story has one core and three steps:** your provider reads the name and cuts the road; press Connect; the same address gets
  through, on the same road. Nothing else goes in the story. Everything else stands below it, or is dropped.
- **Named sites:** only YouTube and search engines such as Google. YouTube is the example in the story, and the page says once that it
  stands in for any site a provider blocks by name. Never say that it is blocked on a real line. No provider is named.
- Where the text below still describes DeviantArt or Wikipedia, it is the record of round 1's A, B and C.

## The one idea

**Your own road, past the block.** A site is up, and your connection to it is fine, but your internet
provider reads the site's name at the start of the connection and cuts it. A VPN sends you around by another company's
road. Raasta keeps you on your own: it changes how the start of the connection looks, so the filter misses the name.

Raasta (راستہ) is Urdu for "the way through". The logo is a road.

## Who it is for

Someone who isn't technical, whose provider cuts off one site they use. They know this moment: the browser says
"This site can't be reached. The connection was reset." They fear drivers, administrator prompts and terminals, and they
have seen a hundred VPN adverts.

They should know, after one fast scroll: what the block is, that Raasta gets the site open with one button, that it isn't a
VPN, that it needs administrator rights and a network driver, that antivirus may complain, and how to get it.

## Facts (from the README, spec and UI spec; use no others)

| Fact | Source |
|---|---|
| One Connect button. Raasta picks a method that opens your test sites by itself | README, UI-SPEC |
| There are 33 methods. The first start tries them in turn and keeps the first that opens every test site | spec A3, D11 |
| It checks the test sites by itself, every hour by default, and switches to another method if this one stops working | spec A5, A6 |
| It lives in the Windows tray. It aims for about 30 MB of memory there | README |
| Quit it, or it crashes: the bypass stops and your traffic goes direct, as before | README |
| It sends no data about you anywhere. It opens your test sites, and asks GitHub once a week for updates, which can be turned off (from 0.0.2) | README |
| It isn't a VPN or proxy. Your IP address stays the same. Your provider can still see which sites you visit | README, spec |
| Sites blocked by address, or by a false DNS answer, stay blocked. In the app: "Connection cut" (another method may open it), "DNS block" and "No connection" (no method can fix this) | UI-SPEC |
| Tested from install to Connect on one real PC, on one line in Pakistan that blocks a site by name | release notes 0.0.1, spec |
| Always runs as administrator; Windows asks when you open it | README |
| Uses WinDivert, a free network driver. Some antivirus apps warn about it. Raasta tells you before its first start, and nothing changes until you press Continue. If antivirus removes a file, Raasta says which one to restore | README, UI-SPEC |
| The setup isn't code-signed yet, so SmartScreen warns | release notes 0.0.2 |
| 64-bit Windows 10 (version 1809 or later) or Windows 11. Free, GPL-3.0 | README |
| The engine is zapret2, by bol-van | README |

**What is public today:** only `v0.0.1`, marked as a pre-release: `Raasta-Setup-0.0.1.exe`, 7.5 MB. `releases/latest` does
not work for a pre-release, so the button links to the file itself:
`https://github.com/MrErrorSan/raasta/releases/download/v0.0.1/Raasta-Setup-0.0.1.exe`.
0.0.2 is in the working tree and not released. The pictures show 0.0.2; in 0.0.1 the window looks older, the first setup
takes 5 to 8 minutes, and it can't update itself.

## Copy

Every page carries these. The story's headings may be adapted to the variant's picture; facts and warnings stay.

- **Title:** Open sites your ISP blocks by name, without a VPN | Raasta
- **Description:** A site won't open on your internet? Raasta gets past blocks on a site's name with one button, on your
  own connection, without a VPN. Free, for Windows 10 and 11.
- **Header:** logo and "Raasta"; links "Will it work?", "Source"; button "Download for Windows" (goes to Install on the page, not
  straight to the file, so that the warnings are seen first).
- **Hero button:** "Download for Windows" (goes to Install). Beside or under it: "You get version 0.0.1, a test release."
- **Story,** problem first:
  1. You open a site (YouTube in the pictures).
  2. Your internet provider reads the site's name and cuts the connection.
  3. Press Connect.
  4. Raasta changes how the connection starts. The filter misses the name.
  5. The site opens, on your own connection.
  6. If the filter changes, Raasta switches to another method by itself.
- **Will it work?** with the picture for each:
  - Works: the provider blocks the site **by its name**. In the browser it often says "The connection was reset".
  - Doesn't: the provider blocks the site's **address**, or sends your PC a **false address**. Raasta shows "No connection"
    or "DNS block", and no method can fix those.
  - "Not sure? Try it. Raasta shows which one it is." Tested on one line in Pakistan; other providers may differ.
- **It isn't a VPN:** "Your IP address stays the same, and your provider can still see which sites you visit."
- **Before you download** (its own clear part, above or beside the button, never folded away):
  1. **Windows warns about the setup.** It isn't code-signed yet. Click More info, then Run anyway. (Drawn SmartScreen
     dialogs, with the words to click circled.)
  2. **Windows asks for administrator rights.** Raasta always runs as administrator. Without that it can't change how your
     connection starts. (Drawn prompt: "Do you want to allow this app from an unknown publisher to make changes to your
     device?" Raasta-Setup-0.0.1.exe. Publisher: Unknown. Yes / No.)
  3. **Raasta asks before it loads its driver.** It's called WinDivert, and some antivirus apps warn about it. (Real
     window: `assets/app/main-driver-*.webp`.)
- **Install:** "Install Raasta". Button: "Download for Windows". Under it: "You get version 0.0.1, a test release (7.5 MB). For 64-bit Windows 10
  (version 1809 or later) and Windows 11." Then: "The pictures on this page show 0.0.2, which isn't out
  yet. In 0.0.1 the window looks older and the first setup takes 5 to 8 minutes."
- **Questions,** in native `<details>`:
  - **How does it work?** Your browser says the site's name out loud when it starts a secure connection (this is called
    SNI). Some providers run a filter (DPI) that reads it and cuts the connection. Raasta runs zapret2, a free engine that
    changes how those first packets look. After that, your traffic goes as usual.
  - **What does it send about me?** Nothing. It opens your test sites to check them, and from 0.0.2 it asks GitHub once a
    week whether there is an update. You can turn that off.
  - **What if I quit it?** The bypass stops with it and your connection goes direct, as before. The same if it crashes.
  - **My antivirus removed a file.** Raasta shows which one. Restore it from quarantine, then press Retry.
  - **How do I remove it?** Settings, Apps, Raasta, Uninstall. It removes the engine files and asks whether to delete your
    settings.
  - **Am I allowed to use it?** That depends on the rules where you live and your provider's terms. Raasta can't tell you.
- **Footer:** Free software under the GPL (link to LICENSE). Built on zapret2 (link) and WinDivert (link). Not affiliated
  with Google, YouTube or Microsoft; names belong to their owners. Picture credits when there are any.

## Shared parts, the same in every variant

- `assets/fonts/overpass.woff2` (weights 100–900), `assets/fonts/nastaliq-raasta.woff2` (only the letters of راستہ).
- `assets/raasta-logo.svg`: the approved logo. Never redraw, recolour or crop it. A page may use its geometry (a white road
  7 units wide on crimson, 1.4-unit dashes of 2.4 on, 2.2 off, in a 32-unit tile) as a picture of its own.
- `assets/app/main-<state>-<light|dark>.webp`: the current window at 2x, 360 CSS px wide with rounded corners. States: off,
  connecting, switching, connected, driver, finding, some-fail, not-needed. They were captured from the approved UI mock,
  because the repo's screenshots show the older window. Heights differ: 384 for off, connecting and connected.

## The variants

### A. "The page that won't open" (the safe choice)

**Tests:** does the visitor's own error page, with a Connect button that works, explain everything without a story or a metaphor?
It is the one variant without a pinned scroll story.

The first screen is the visitor's own PC: a browser at `www.deviantart.com` with the page everyone with this problem knows, "This
site can't be reached. The connection was reset.", and the real Raasta window over it, above the taskbar, where it really opens.
The visitor presses Connect and the page opens. Below, in the normal flow, one large picture shows why: the same line twice, once
cut at the name, once let through. The page must never look broken itself, so the headline stands outside the browser.

**Reference:** iA Writer's page (ia.net/writer). Taken: the app's window, at real size, is the picture; one flat colour block for
the download. Not taken: the centred layout, pill buttons, sky blue.

**Ground:** from the brand's crimsons. **Pictures in the opened page:** CC0 paintings, credited. DeviantArt's logo and real page
are not imitated.

### B. "The road is the page"

**Tests:** can one road, drawn from the logo, carry the whole page?

A single continuous white road on crimson, in the logo's proportions but huge, winds from the header down to the Download
button. Everything on the page stands beside it, where it happens. What travels along it is the thing you typed: a browser
address field reading `www.deviantart.com`. It meets a barrier across the road where the provider reads the name, and is
stopped. The real Raasta window stands at the roadside before the barrier; Connect is pressed; the field goes again,
its name pulled apart, and passes; after the barrier it's whole again. The road ends at Install.

**Reference:** John Ogilby's strip road maps (Britannia, 1675), and the route strips that followed: one road drawn as a
continuous ribbon, with each thing noted beside the road where you meet it, and nothing else on the map. Taken: the ribbon,
notes at the place, no scenery. Not taken: parchment, engraving, scrolls, compass roses.

**Ground:** brand crimson `#c8324b`, white road, deep `#5e1020`. Changed in round 2: flat shapes read as a vector scene, so the road,
barrier and booth become a lit model seen from straight above.

### C. "The name on the truck"

**Tests:** does a picture nobody else could use, and that people here know, beat a literal one?

The brand's crimson comes from Pakistani truck art, and every such truck carries a painted name board above its cab. So the
connection is a truck, and the site's name is on its board: `wikipedia.org`, `deviantart.com`. At the provider's barrier the
names are read. Wikipedia's truck goes through; DeviantArt's is stopped. Press Connect: the letters on the board split apart,
the barrier doesn't recognise it, the truck goes through, and on the far side the board reads `deviantart.com` again. The
same truck on the same road.

It is a rendered model, like the tin and wood truck-art toys sold in Pakistan, on a real lit set. Not a flat cartoon.

**Reference:** Playdate (play.date): one real, well-made object, large, on one flat strong ground, with short bold type. Taken:
the object is the page, and the confidence to leave the rest empty. Not taken: grey and yellow, stickers, price shouting.
**Object reference:** Pakistani truck art: the crown board (taj) over the cab, reflective tape patterns (chamak patti), painted
panels of flowers and birds, chains of small pendants along the bumper.

**Ground:** marigold, from the truck's own paint, chosen by test renders: turquoise swallowed the truck's panels, and crimson hid its
body. The brand's crimson is the truck, the road's dashes and the main action.
