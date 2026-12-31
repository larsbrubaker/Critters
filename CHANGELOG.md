# Changelog

## Unreleased

- Initial port of Critter Stack: three-crate workspace (core / native /
  wasm), agg-gui rendering of the stage and the former DOM chrome (HUD,
  hint, toast, overlay card, tray, mute button), box2d-rust physics with the
  Matter.js tuning translated (`physics.rs`), synthesized sound effects,
  persisted best score and mute state, CI (fmt, clippy, tests, wasm check)
  and the GitHub Pages deploy pipeline.
- A page that hosts the web build can keep score boards: when a run ends the
  game dispatches one DOM event on `window`,
  `new CustomEvent('gfg:score', { detail: { board: 'score', score } })`, with
  the score shown on the game-over card (0 included). Nothing listens on
  GitHub Pages and the native build does nothing, so both play as before; the
  report is only that event: no request is made and the game knows no
  site. Runs under `?autoplay` or
  `?stress=N` are not announced. In the core this is the new
  `RunListener` trait (`run_report.rs`), which a shell passes to
  `build_app_reporting_runs`.
- Builds on agg-gui 0.11.2, agg-gui-shell 0.13.0 and agg-gui-web-shell 0.12.0
  (agg-gui-wgpu 0.13.0); agg-rust 2.0.0 and box2d-rust 1.4.0 are unchanged.
  The desktop builds no longer need the old `rsa`, `crypto-bigint`,
  `curve25519-dalek`, `rustls-webpki`, `zbus` and `zvariant`, which have
  known holes.
  With agg-gui 0.7's input profiles a touchscreen Windows, Linux or ChromeOS
  desktop is a desktop, so the full-screen button now shows only where
  agg-gui picks a mobile profile (phones and tablets).
- Touch aiming changes with agg-gui 0.7.6's touch emulation: a finger's
  moves within 10 CSS px of where it landed no longer send a move, and a
  tap's press and release are both sent at the landing point. On a phone a
  nudge under 10 px is ignored and a tapped piece drops where the finger
  landed, not where it lifted. Still to be checked on a phone (`todo.md`,
  "Mobile: verify touch drag-to-drop").
- The web build's debug switches (`?autoplay`, `?gallery`, `?stress=N`,
  `?physics`, `?stats`, `?report`) are matched as whole query keys. Before,
  any query string that contained one of the words (`?ref=autoplayer`)
  turned the switch on, which would also have silenced score reporting.
