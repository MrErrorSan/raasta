# Auto-update for Raasta

**Status:** design approved by the owner on 2026-12-30. Checked against the code the same day, and corrected. Built in 0.0.2; the
lines that need administrator rights are still to be tried.
**Mode:** normal change. Raasta keeps its windows, tray and setup, and gains the updater. The technical contract is in
`crates/updater/README.md`.

## In short

Once a week Raasta checks GitHub, downloads an update in the background and verifies it. A small button beside the updater's
**Check now** says it is ready. **The next time Raasta starts, it is updated.** **Restart now** is there for people who don't want
to wait. If the new version won't start, the old one comes back.

## Decisions

| # | Decision | Why |
|---|---|---|
| **U-D1** | Download quietly, install at the next start | It never interrupts a connection |
| **U-D2** | A check once a week, on by default. A switch turns it off for good | |
| **U-D3** | Releases are signed on the owner's PC. Raasta trusts two keys: a daily one and a backup kept offline | Someone in the GitHub account still can't push an update |
| **U-D4** | GitHub builds the setup. The owner tests that file and signs it | |
| **U-D5** | Raasta stays installed for the whole PC | It runs as administrator. In a user folder, any program could replace it and get those rights |
| **U-D6** | Raasta installs the update itself, with no extra prompt | It already has administrator rights |

## What the user sees

A small button in Preferences › General beside the updater's **Check now**, only while there is news. A click opens a panel.

| When | Button | Panel | Tray menu |
|---|---|---|---|
| An update is downloaded | Download arrow | "Raasta 0.0.2 is ready. It will be installed the next time Raasta starts." **Restart now**, **What's new** | "Restart to update to 0.0.2" |
| After an update | Check mark | "Raasta was updated to 0.0.2" **What's new** | |
| It didn't work | Exclamation mark | "Raasta 0.0.2 didn't install. You still have Raasta 0.0.1." **Try again**, **Download** | |

The first click never restarts Raasta. The cross hides the button for that version. No Windows notification or question.

Two rows are added to Preferences › General: **Update automatically** (On / Off), and **Raasta 0.0.1** with the result of the last
check and **Check now**. Off means Raasta never checks for updates by itself, and forgets one that was waiting. A failed
automatic check says nothing.

- The version row replaces the version in About, so it isn't there twice. The test sites also have a "Check now", so this button's
  name for screen readers is "Check for updates now".
- **After Restart now, Preferences opens too, at General,** where the result is. The main window shows no update messages.
- Every string is in [UI-SPEC](ui/UI-SPEC.md).

## Rules

- The download and `updates.json` are in `%ProgramData%\Raasta`, which Raasta closes to everyone but administrators at start. If
  it wasn't closed before, `update\` and `updates.json` in it are deleted unread. If closing it fails, or it is a link to another
  folder, nothing is installed.
- **Before files are replaced, also when going back,** Raasta's engine is ended and its WinDivert driver unloaded.
- **Restart now while connected connects again,** also after going back. After an update at start, Raasta connects or not exactly
  as after a normal start.
- The engine files in `%ProgramData%\Raasta\engine` match the version that ends up running. The setup keeps the old engine,
  `config.toml` and `state.toml`, and puts them back with the old program, both when the setup fails partway and when the new
  version doesn't run. `updates.json` is never put back. The program and the engine go back together or not at all. If
  they can't, the new version stays, with its record, and the old files are kept.
- A version that failed isn't tried again by itself. Try again, or a newer version, is.
- Each version can read the settings of every earlier version that had the updater.
- The setup installs `raasta.exe` last. If the new version doesn't report within 30 seconds that it runs, the setup goes back.
- Links open in the browser as the signed-in user, not as administrator.
- Pre-releases are never offered, so the release workflow makes a normal draft.
- A copy the setup didn't install doesn't update itself. Neither does one built without keys in `update-keys.txt`.

## Releasing an update

1. Push the tag. GitHub builds the setup and makes a draft.
2. `scripts/release.ps1 try <version>` installs that setup the way the updater does. Test Raasta.
3. `scripts/release.ps1 publish <version>` signs that exact file, uploads `update.json` and publishes.

No key or password goes to GitHub or to an AI agent. A bad release is marked as a pre-release and replaced by a higher version.

## Done when

- **U1** With a newer release, Raasta downloads it in the background and shows the button and tray line.
- **U2** The next start installs it with no extra prompt. Started with Windows, it stays in the tray.
- **U3** Restart now does it at once, and the windows come back, with "Raasta was updated" in Preferences.
- **U4** Settings and ranking results are kept. After an update, a failed one and going back, no `winws2` runs without Raasta, and
  a site that isn't blocked opens.
- **U5** A changed `update.json`, a wrong key, another app's file, the same or an older version, or a changed setup is never
  installed. Neither is anything from a folder that other programs can write to.
- **U6** A lost connection, a damaged file or a setup that fails leaves the old version working, and it never says "updated".
- **U7** If the new version crashes or hangs at start, the old one, its settings and its engine files are back within a minute, and
  the panel says so.
- **U8** With the switch off, Raasta makes no update check except for Check now.
- **U9** With no internet, Raasta starts and works as before and shows no update error.
- **U10** Opening Raasta while its setup runs doesn't break the update.
- **U11** An update that skips versions works.
- **U12** `release.ps1` refuses a file that changed after testing, and a test build.
