# Critters

A Rust port of **Critter Stack**, a physics stacking game: build the
tallest tower of forest critters you can without anyone falling off the
stump. Rebuilt on [agg-gui](https://github.com/larsbrubaker/agg-gui) with
[box2d-rust](https://github.com/larsbrubaker/box2d-rust) physics, running
native (Windows/macOS/Linux) and in the browser via WebAssembly.

**Play it:** https://larsbrubaker.github.io/Critters/

[![Critter Stack](hero_readme.png)](https://larsbrubaker.github.io/Critters/)

## How to play

- Tap anywhere to dismiss the intro card, then tap or click a critter in
  the tray to pick it up. Its slot stays empty until you drop, then refills.
- The held critter follows your pointer. Move it over the tower, then tap
  or release to drop it, or drag straight up from the tray onto the stage
  and let go. Picking another slot while holding swaps them.
- You can only drop once every piece on the tower has come to rest.
- Scroll down to admire the tower with the mouse wheel, a vertical drag on
  the play area, or `↓` / `↑`.
- Keyboard: `1` / `2` / `3` pick a slot, `←` `→` move, `Space` drop or
  restart.
- The round ends only when a piece hits the ground. Overhangs are fair game:
  build as far sideways as you can keep balanced, and the view zooms out to
  follow. After a game over the fallen critter is ringed; tap outside the
  card to put it away and scroll the tower. (The original also ended the
  round for a piece resting past the stump's edge; this port does not.)

Every shape has a fixed resident critter; harder shapes carry more points,
multiplied by how high the piece sits (100 px = 1 m). The altitude tiers,
wind gusts, idle animations, expressions and synthesized sounds are all
the original's — see `reference/README.md`.

## Building

Requires the [agg-gui](https://github.com/larsbrubaker/agg-gui) and
[box2d-rust](https://github.com/larsbrubaker/box2d-rust) repos checked out
as sibling directories (`../agg-gui`, `../box2d-rust`).

```powershell
cargo run --release -p critters-native   # desktop
cargo test --workspace                   # tests
```

Web build:

```powershell
wasm-pack build critters-wasm --target web --out-dir ../demo/public/pkg --no-typescript
cd demo; bun install; bun run dev
```

Debug switches (native env vars; the web build takes the same names as
query parameters, e.g. `?stress=100&stats`):

| Env var | Effect |
|---|---|
| `CRITTERS_SCREENSHOT=shot.png` | capture a frame (after `CRITTERS_SCREENSHOT_FRAMES`) and exit |
| `CRITTERS_AUTOPLAY=1` | the game plays itself |
| `CRITTERS_STRESS=N` | start with an N-piece tower (`CRITTERS_STRESS_PHYSICS=1` for live bodies) |
| `CRITTERS_STATS=1` | print per-frame physics and per-section draw times |
| `CRITTERS_GALLERY=1` | draw every shape at 2.6x for comparison with the original |
| `CRITTERS_MOBILE=1`, `CRITTERS_WINDOW=WxH` | preview the touch layout / set the window size |

## Hosting the web build on another page

`demo/dist` is self-contained and refers to its files with relative URLs, so
it can be served from any folder. When a run ends the game dispatches one
DOM event on `window`, which a hosting page can listen for to keep score
boards:

```js
window.addEventListener("gfg:score", (e) => {
  e.detail; // { board: "score", score: 1234 }
});
```

It fires once per run with the score on the game-over card (a run that
scores nothing reports 0); runs under `?autoplay` or `?stress=N` are not
reported. The report is only that event: the game makes no request for it
and holds no address or account; where nothing listens, nothing happens.

## Layout

- `critters-core` — game, rendering, audio synthesis (target-agnostic)
- `critters-native` — winit + wgpu shell, cpal audio, settings file
- `critters-wasm` — browser shell, Web Audio, `localStorage`, the
  `gfg:score` event
- `demo` — Vite bundle deployed to GitHub Pages
- `reference` — the JavaScript original (read-only ground truth)

## License

MIT. Bundled fonts: Nunito and Liberation Sans (SIL OFL), Noto Emoji
(SIL OFL), Font Awesome Free (SIL OFL).
