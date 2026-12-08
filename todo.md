# Critters — remaining work

This document tracks ONLY work that remains. As items complete, delete
them in the same commit that finishes the work.

- Compare the feel of tall towers (stability cheat, freezing) against the
  original side by side and tune the Box2D translation in `physics.rs` if
  towers topple earlier or later than in Matter.js.
- Mobile: verify touch drag-to-drop and the on-screen tray on a phone via
  the Pages deploy. Aiming changed with agg-gui 0.7.6's touch emulation (see
  the CHANGELOG): check that a nudge under 10 CSS px being ignored, and a
  tap dropping the piece where the finger landed, feel right.
- `render/canvas.rs` still tracks global alpha and line dash across
  `Cx::save/restore` itself, from when `WgpuGfxCtx::save/restore` stacked
  only the transform and clip. agg-gui-wgpu (0.10.0 here) now saves the whole
  paint state, with GPU readback tests of its own. Remove the tracking and
  check the dimmed held piece, the faded cloud and the dashed line on
  native and web.
- `critters-core/src/game.rs` is at 792 of 800 lines: split it (the tests
  or the simulation step into a module of their own) before it grows again.
