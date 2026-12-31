# Website rules for Raasta

For `site/` and `docs/mocks/site/`. The repo's own `.claude/rules/web-design.md` came later and wins where the two differ.
 Avoiding a list of clichés isn't enough. Decide from the product first, then use the
table as a check on the screenshots.

## Decide from the product

- Every section starts from something true about Raasta: the page that won't open, the name that is read, the Connect button,
  the road, a Windows prompt you will really see.
- **The swap test.** Put a VPN's name on the page. If it still works, rewrite it. Raasta's difference: your own connection, one
  kind of block, no server in between.
- **Colours have jobs.** Crimson `#c8324b` (white on it 5.2:1) is the logo, the road and the main action. Deep `#5e1020` is text
  on the tint. Tint `#f8dde2` is a light ground. In the app's dark mode the accent is `#f27a8c`. Crimson looks like an error
  colour, so "blocked" is never shown by red alone: a barrier, a cut line, a word.
- One memorable thing per page. The rest stays quiet. Fewer sections beat filler.
- Corners follow the thing: Windows windows 8 px, their controls 4 px, the Connect button round.

## The look of VPNs and unblockers, to stay away from

Navy, indigo or black with a neon accent; world maps and globes; shields, padlocks, keys, masks, hoods; tunnels and light
trails; a mascot animal; a speed dial; "You are not protected" bars; countdowns, plans and "30-day money back"; server
counts; "Access the internet freely"; fists, flags, broken chains and barbed wire. A lone highway to the horizon at sunset
is the cliché of the road, so that is out too.

## Don't, and what to do instead

| Don't | Do |
|---|---|
| Gradients, glows, blobs, glass, grid or star backdrops | Flat colour, or a lit picture of a real thing |
| Pale page with white cards; cream or beige; near-black with one bright accent | One strong ground with a reason |
| Hero, logos, features, stats, reviews, pricing, FAQ | What is it, will it work for me, what will it ask of me, how do I get it |
| Three equal cards; bento grid; icon beside each line | The thing itself, large; lines of text; a worked example |
| Small capitals above headings, 01/02/03, pills, badges, status dots | Just the heading |
| One coloured or italic word in a headline; giant numbers | Size and weight |
| Stock-style vector people, cars or clouds; placeholder bars posing as an interface | The real window; a drawn window with real words; a proper render |
| Everything fading in; bouncing; hover lifts; parallax for its own sake | Only motion that is the story |
| Inter, Roboto, Poppins, Geist, Space Grotesk and the rest | Overpass |
| A blurred sticky header | A solid one |

**Type:** Overpass, because it descends from Highway Gothic, the lettering of US road signs: this page is about a road and
what is written along it. Headings 700–900 at the font's own spacing, body 400–500. راستہ is set in Noto Nastaliq Urdu,
`lang="ur" dir="rtl"`, with a tall line height so nothing is clipped, and stands once on the page, near what the name means.

## Words

- Plain, as in the README. "Internet provider" first, "ISP" afterwards. SNI, DPI and zapret2 only in "How does it work?" and
  the footer.
- Not: freedom, unlock, bypass censorship, unrestricted, protect, secure, private, anonymous, seamless, powerful, "Not just X,
  it's Y", rows of three short fragments. No em dashes. Numbers as digits.
- Don't say Raasta hides the name or the traffic. It changes how the connection starts, and the filter misses the name.
- Name no site except search engines such as Google, and YouTube. YouTube is the example in the story: say once that it stands in for any
  site blocked by name, and never that a real provider blocks it. Name no provider.
- The story has one core and about three steps. A side fact goes below it or is left out.
- Factual about the block: "your internet provider cuts the connection", no villains, no politics. No promise that it is
  legal, and none that it will work on every line.
- Buttons say what happens.

## True things only

- No invented users, numbers, ratings or speeds. The timings in the UI mock are invented: never show them.
- Every download button says "Download for Windows". While only 0.0.1 is public, a plain line near it says that you get 0.0.1, a test
  release, and the page says how it differs from the pictures.
- Administrator rights, the driver, the antivirus warning and SmartScreen are visible before the download button is reached
  or right beside it, not folded away.

## Always

- Where a variant tells a story by scrolling: pinned picture, one change per step, cause before effect. The page never moves by itself.
  Each step rests for the last quarter of its share. Moves that have begun finish. A fast flick never lands in an empty
  stretch. Links, Tab, End and "Skip the story" go past it. Scrolling back up never shows a broken half state.
- Without JavaScript or with reduced motion: every step is a still picture with its heading, in order, and the page reads
  completely.
- Works at 390, 700, 1280, 1536×730 and 1920 wide; the phone has its own composition. No sideways scroll.
- Keyboard: skip link, visible focus. Text at least 4.5:1, measured. Tap targets at least 24 px.
- No request to any other host. Pictures WebP with width and height.
