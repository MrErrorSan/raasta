# UI design history

This folder records how the UI was decided. **Don't build from it:** build from
[../UI-SPEC.md](../UI-SPEC.md). Read it when you need to know *why* something is the
way it is, before proposing a change the owner has already rejected.

| Round | What was tried | Owner's verdict |
|---|---|---|
| 1 | Three variants: A (thinkvision-control tabs), B (one calm page), C (tray flyout) | A chosen |
| 2 | A with three site lists and a wide grid | Concepts unclear, wide screens empty |
| 3 | A with a big Connect card, Your sites, Activity, a ranked table and a 2560 px dashboard | Junk added to fill space, the table dominated, add, check and remove split across places |
| 4 | **WARP-style fixed main window plus a Preferences window** (Clash Verge-style cards, one list per mode) | **Approved**, with tweaks: connecting text, the some-sites-fail warning, speed colours and app scale |

Files:
- [ROUND-4-DIRECTION.md](ROUND-4-DIRECTION.md): the final structure, Clash Verge Rev
  research, and the whitelist/blacklist deep dive (zapret filtering, ipset in the
  kinlay0 strategies).
- [FLAWS.md](FLAWS.md): why each round missed, newest first.
- [BRIEF.md](BRIEF.md): what each round's builder was told, newest first.
- [UX-AUDIT-r2.md](UX-AUDIT-r2.md) and [UX-AUDIT-r4.md](UX-AUDIT-r4.md): the
  independent audits.
- [AUDITOR-LESSONS.md](AUDITOR-LESSONS.md): what went wrong with the auditing in round
  3, and the prompts as sent.

The variant HTML files for rounds 1–3 were deleted on 2026-12-13 when the repo was
cleaned up. Links to them in these files are dead on purpose.
