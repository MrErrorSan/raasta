# Raasta: notes for coding agents

Raasta is a Rust + Slint Windows tray app that runs zapret2 (`winws2`) to get around
SNI-based DPI, made for people who aren't technical. RAM is the top constraint: within
D1 in the spec, measured against thinkvision-control's roughly 30 MB.

## Read first, in this order

1. [Spec](docs/superpowers/specs/2026-12-13-raasta-tray.md): the calls (D0–D10) and
   the acceptance lines (A1–A24).
2. [UI-SPEC](docs/superpowers/specs/ui/UI-SPEC.md): every window, state and string,
   word for word. The approved mock is
   [raasta-ui.html](docs/superpowers/specs/ui/raasta-ui.html); open it in a browser.
3. [Plan](docs/superpowers/plans/2026-12-13-raasta-tray.md): tasks, waves, pinned
   contracts, tests and verification. Keep each todo's `status` current.
4. [Auto-update](docs/superpowers/specs/2026-12-30-auto-update.md) (U1–U12), and
   [crates/updater/README.md](crates/updater/README.md) for its technical contract.
5. Brand: [BRAND.md](docs/superpowers/specs/brand/BRAND.md). For how the UI was
   decided, see [ui/history/](docs/superpowers/specs/ui/history/); it's background, not
   instructions.

## Rules

- **Branches:**
  - Work on `dev`.
  - `main` is releases only. It changes by PR from `dev`, and the tags go on `main`.
- **Commits:** no Claude or Anthropic co-author trailer, and no "Generated with" footer.
- **Versions:**
  - One version, `[workspace.package] version` in `Cargo.toml`. A tag `vX.Y.Z` must
    match it.
  - Each release gets `docs/releases/<version>.md` and a `CHANGELOG.md` line.
  - A release is tried, signed and published with `scripts/release.ps1`, by the owner. Never
    put a key or password in the repo or a workflow.
- **Release order (D10):**
  - Build the app first.
  - 0.0.1 is the test release.
  - winget work (A24) belongs to 0.0.2. Don't let it block development before that.
- **UI:**
  - Strings come from UI-SPEC exactly.
  - The UI says "method"; code and files say `strategy`.
  - Don't add features, text or panels that UI-SPEC doesn't have.
- **When the build has to differ from the spec:** edit the spec line first (with the
  date and the reason), then the code.
- **Documents and reports:** Markdown under `docs/`.

## Design work

- Before any website, mock, app-window mock or logo work, read [web-design.md](.claude/rules/web-design.md) or
  [logo.md](.claude/rules/logo.md) in full, before the first draft. When you hand the work to a subagent, tell it to read them too.
- New looks are shown as mocks in `docs/mocks/` first. Nothing is built or published until the owner says the look is final.

## Verify

- `cargo fmt --check`
- `cargo test --workspace --locked`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo build --release`
- Then the plan's Verification list on a real PC. The UI is audited with
  [AUDIT-PROMPT.md](docs/superpowers/specs/ui/AUDIT-PROMPT.md) by a fresh agent, not
  the one that built it.
