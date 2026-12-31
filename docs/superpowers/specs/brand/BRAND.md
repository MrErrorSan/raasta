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
| Crimson (main) | `#c8324b` | Logo tile; the app's accent in light mode, with white on it (5.2:1) |
| Crimson, dark mode | `#f27a8c` | The app's accent in dark mode, with black on it (7.9:1) |
| Deep | `#5e1020` | Text on the tint |
| Tint | `#f8dde2` | Light backgrounds behind the logo (installer, README) |

**Rules:**
- **The app's accent is the brand crimson by default:** `#c8324b` in light mode and
  `#f27a8c` in dark mode (`#c8324b` on the dark window is only 3.1:1, so dark mode takes
  the lighter shade, the way Windows lightens its own accent). Preferences › General ›
  **Use the Windows accent colour** (off by default) switches the app to the Windows
  accent instead. Light and dark always follow Windows. The app is never hard-coded blue.
  (Changed 2026-12-14, owner: before, the brand colour was for the logo, the tray icon and
  the installer only, and the app always took the Windows accent. See D-c in
  [../2026-12-14-quick-start.md](../2026-12-14-quick-start.md).)
- **Crimson is close to the error red** (`#c42b1c`): the accent buttons, the Connected
  button and the busy "–" badge share a colour with error states. Icons and words must
  always tell them apart; never rely on colour alone.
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
