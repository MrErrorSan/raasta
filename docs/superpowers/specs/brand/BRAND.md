# Raasta brand

**Name:** Raasta (Urdu راستہ, "the way through"). It's always written "Raasta"; use
`raasta` in identifiers.

**Logo:** the winding-road tile.
- [raasta-logo.svg](raasta-logo.svg): the full-colour mark, for the title bar, the
  installer, the README and the About section.
- [raasta-logo-mono.svg](raasta-logo-mono.svg): one colour (`currentColor`), for places
  that need a single colour.

| Colour | Hex | Use |
|---|---|---|
| Crimson (main) | `#c8324b` | Logo tile |
| Deep | `#5e1020` | Text on the tint |
| Tint | `#f8dde2` | Light backgrounds behind the logo (installer, README) |

**Rules:**
- **The brand colour is for the logo, the tray icon and the installer only.** The app UI
  takes its accent from the Windows accent colour and follows Windows light and dark. It
  is never hard-coded blue or crimson.
- **Tray icon:** the full-colour mark at 16 px, with a small state badge in the
  bottom-right corner:
  - check on green = Connected;
  - "!" on amber = warning or trouble;
  - "!" on red = error;
  - "–" on the accent = busy or not checked;
  - "×" on grey = Off, No internet or Not set up.

  The exact badge for each state is in [../ui/UI-SPEC.md](../ui/UI-SPEC.md).
- **Small sizes:** the dashed centre line fades out below 20 px. That's expected; the
  road shape carries the mark.

**Why this name:** "Sidestep" was rejected because a Rust Windows SNI-bypass app with that
name already exists (github.com/Cosmic-Infinity/Sidestep).
