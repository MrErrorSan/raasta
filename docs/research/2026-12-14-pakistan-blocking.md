# What's blocked in Pakistan, and how (first pass)

2026-12-14. The question: which sites should Raasta's default test sites be, now that it's
for everyone and not only for DeviantArt on PTCL?

**Source:** OONI's public measurements for Pakistan, 2026-09-01 to 2026-12-14
(`web_connectivity`, the API at `api.ooni.io`). The raw numbers are in
[2026-12-14-pakistan-blocking.json](2026-12-14-pakistan-blocking.json).

## Why the kind of block matters

A test site is a gate: a method passes only when every test site opens (A7), and the quick
start stops at the first method that passes. Raasta only gets around DPI, which reads the
site's name in the connection. It can't open a site that's blocked another way:

| Block | What happens | Can Raasta open it? |
| --- | --- | --- |
| DPI on the name (OONI: `http-failure`) | The connection is cut after it starts | **Yes**, that's what it's for |
| Fake DNS answer (OONI: `dns`) | The site's name resolves to the wrong place | **No.** Raasta doesn't change DNS |
| IP block (OONI: `tcp_ip`) | The site's address can't be reached at all | **No** |

So one test site that's blocked by DNS or IP makes **every** method fail. Then the quick
start tries all 33 and ends on "No method works", for everyone on that provider.

## What the data says

| Site | Anomalous | How it's blocked | As a default test site |
| --- | --- | --- | --- |
| www.google.com | 12 of 148 | Open | Good guard: catches a method that breaks normal sites |
| www.youtube.com | 163 of 5,643 | Open | Good guard |
| discord.com | 27 of 2,679 | Open | Good guard |
| x.com | 32 of 2,681 | Open now (it was blocked in 2024) | Good guard |
| www.wikipedia.org | 60 of 1,953 | Open | Good guard |
| archlinux.org | no data | Unknown | Fine as a guard. Check it on a real line |
| www.dawn.com (news) | 3 of 135 | Open | Fine as a guard |
| www.bbc.com (news) | 323 of 7,141 | 170 of the 200 checked were on one network (AS138655) | Not a national block |
| **telegram.org** | **1,950 of 2,006** | Mostly **IP** (PTCL and others), DPI on Cybernet and Nayatel | **Leave out:** no method opens it on PTCL |
| **1337x.to** (torrents) | 97 of 113 | Mostly **DNS** (PTCL, Cybernet, Multinet) | **Leave out** |
| thepiratebay.org | 7 of 104 | Mixed, few results | Not enough data |
| **www.deviantart.com** | **95 of 96** | OONI says mostly DNS, but Raasta opens it on PTCL | Keep: proven blocked and openable |
| **proton.me** | **74 of 219** | **All DPI**, on PTCL, Cybernet, Nayatel, Multinet, Zong, Jazz | Good blocked test site |
| www.tiktok.com | 390 of 2,664 | DNS, mostly Cybernet | Leave out |
| www.torproject.org | 37 of 177 | DNS, mostly PTCL | Leave out |
| reddit, instagram, signal, patreon, imgur, medium, archive.org, soundcloud | Under 2% | Open | Guards if wanted |

Providers by their network number: AS17557 PTCL, AS9541 Cybernet, AS23674 Nayatel,
AS9260 Multinet, AS24499 Telenor, AS45669 Jazz, AS59257 Zong.

## Limits

- OONI's "how it's blocked" label is a hint, not proof. For DeviantArt on PTCL it says
  DNS, yet Raasta opens it there. A real-line probe is the truth: Raasta's own baseline
  check (A4) already tells "Blocked" from "no connection" and spots DNS spoofing.
- The data comes from volunteers, so small providers have few results, and blocks change
  without notice.
- Most of the requested list (Google, YouTube, Discord, X, Wikipedia, news) is **open**
  in Pakistan. As test sites, those guard against a method that breaks normal browsing.
  They don't prove the bypass works. Only blocked-but-openable sites do that.
