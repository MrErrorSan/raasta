# Backlog

Known issues and work set aside on purpose, with what is already known, so they can be picked up without starting
over.

## Window drawing glitches after a change of screen scaling

**Status:** deferred by the owner on 2026-12-14. Not a release blocker: it clears itself (a later redraw or another drag
fixes it).

**What the owner saw (0.0.1 test):**

- The first time a window that opened on one scaling is dragged to a screen with another (Lenovo 125% ↔ DELL 100%),
  part of it is drawn wrong. On the Connect screen the line under the button showed twice, a clipped copy in the
  middle. Dragging across once more fixed it, and it didn't come back.
- Parts of the window went see-through (the desktop showed through a strip at the bottom right), twice, once while
  ranking methods on the same screen.

**What is known:**

- Slint 1.18.1 redraws only the parts of the window that changed (partial rendering) and presents only those
  rectangles (`i-slint-backend-winit-1.18.1/renderer/sw.rs:111-160`, `present_with_damage`). A frame drawn while
  Slint's idea of the window size or scale is out of step with the real window stays on screen until that area is
  redrawn.
- When the scale changes, Slint's winit backend applies the new scale but leaves the window size to winit, and marks
  the rest unfinished (`winitwindowadapter.rs:1543-1554`, "TODO: otherwise send a resize event or try to keep the
  logical size the same"). It skips this path entirely when `SLINT_SCALE_FACTOR` is set, which Raasta does for every
  "Size of Raasta" choice except 100% (the default), see `apply_scale_factor` in `crates/raasta-app/src/app.rs`.
- Changing the DELL's own scaling with Raasta open on it (no drag) redraws correctly. Only the drag between screens
  was seen to break it, and the drag couldn't be reproduced here without using the Lenovo.

**Tried, not shipped (2026-12-14):**

1. Set `SLINT_SCALE_FACTOR` at 100% too. The window is then always fully drawn, but Windows still resizes it to the
   new scaling around unchanged content (a stretched layout).
2. Also refuse the resize in a `ScaleFactorChanged` handler (`on_winit_window_event`, writing the current size
   through a clone of `inner_size_writer`). Going to 125% kept the size; going back to 100% was still resized
   (288×416), because a `Resized` to the suggested size arrives after the handler. Needs another look.

**Ideas for when it's picked up:** recreate the window at its current position when its scale changes (the "Size of
Raasta" Apply path already recreates windows), or force one full redraw after any scale change or resize. Test by
dragging between two screens with different scaling, not only by changing one screen's scaling.

**Test helpers kept outside the repo:** a script that sets the DELL's scaling only (`DisplayConfigSetDeviceInfo`,
relative DPI) and one that opens the debug build on the DELL and screenshots it before and after.
