# Tiny Acres

A cozy browser farming tycoon built in Rust with Macroquad and WebAssembly.

Grow crops, complete a villager's request, upgrade your farm, and watch a tiny
meadow move from dawn through golden dusk into a lamp-lit night. This repository
contains a complete, self-contained vertical slice that runs entirely in the
browser: no game engine JS, no Phaser, no TypeScript runtime, and no backend.

- **Playable build:** Rust → WebAssembly → static files, bundled by Trunk
- **Repository:** <https://github.com/anshuzy52/tiny-acres>
- **Live deployment:** ready for Vercel; the project has not been deployed yet

## What is in the vertical slice

| Area | Implemented |
| --- | --- |
| Farm | One meadow scene, 4×4 starting plots, context-sensitive tap/click loop: wild → tilled → planted → watered → ripe → harvested → tilled |
| Expansion | One "More Land" upgrade: 30 coins unlocks two additional plots (16 → 18 total) and shifts the meadow to a 5-row layout |
| Crops | Carrot, tomato, and pumpkin with distinct seed cost, grow time, sell price, and four visual growth stages |
| Loop | Watered crops grow continuously; unwatered crops wait; ripe crops show a tap/sparkle bubble; harvests go to the basket |
| HUD | Day, clock, day phase, coins, selected seed, and contextual toast messages |
| Market | Sell 1 or sell all for each crop from Maple's sidebar / compact sheet |
| Villager | Maple's request: **"Bring me 3 carrots."** → 25 coins and a three-line unlocked dialogue; portrait opens pending dialogue |
| Day/night | 120-second full day starting at 06:00 Day 1, continuous delta-time clock, smooth dawn/day/golden hour/dusk/night ambient lighting, warm window and lamp glows, animated fireflies and water |
| Night growth | Growth eases down to 0.65× at deep night and back to 1.0× in daylight |
| Saving | Versioned JSON in `localStorage` under `tiny_acres_save_v1`; throttled autosave every 1.5 s plus immediate saves on actions; invalid or old saves start a fresh farm |
| Input | Mouse and touch; keyboard dialogue shortcuts (Space/Enter to advance, Escape to close) |
| Layouts | Wide desktop sidebar; compact landscape tabbed right sheet; compact portrait tabbed bottom sheet, with dynamic canvas sizing and DPR support |
| Performance | 60 FPS target, capped frame delta, sprite atlases embedded in the WASM, preallocated UI strings, no per-frame vector/string/texture creation in the game loop |

## How to play

1. Pick a seed from the seed bar. Carrot is selected at the start.
2. Tap or click a wild plot to **till** it.
3. Tap it again to **plant** the selected seed (the seed cost is paid).
4. Tap once more to **water** it. The plot darkens and a water icon appears while it is thirsty.
5. Wait for the sparkle bubble and glow to show the crop is ripe, then tap to **harvest** it.
6. Use the **Request / Market / More Land** panels:
   - **Request:** open Maple's introduction from the portrait; once the basket holds 3 carrots, press **Give 3 carrots** for 25 coins and the unlocked story lines. Afterward the button becomes **Talk to Maple**.
   - **Market:** sell one crop or the whole basket.
   - **More Land:** buy two extra plots for 30 coins, then till and plant them like any other plot.
7. Progress saves automatically. Reloading the page restores your farm, basket, coins, clock, request, and expansion state.

On narrow screens the three panels become tabs along the bottom (portrait) or
top of the right sheet (landscape). Dialogue is modal: tap **Next** / **Done**,
or press Space/Enter; Escape closes it.

### Balance and timing

| Crop | Seed cost | Grow time | Sell price | Profit per plot |
| --- | ---: | ---: | ---: | ---: |
| Carrot | 3 coins | 8 in-game hours | 6 coins | +3 coins |
| Tomato | 6 coins | 14 in-game hours | 13 coins | +7 coins |
| Pumpkin | 10 coins | 24 in-game hours | 28 coins | +18 coins |

- Start: 20 coins, 16 wild plots, 0 crops in basket, Day 1 at 06:00.
- One full day (24 in-game hours) takes 120 real seconds. One in-game hour is 5 real seconds.
- A carrot planted and watered at 06:00 is ripe at about 14:00, roughly 40 real seconds at full daylight speed plus a few seconds for the dawn growth ramp. Crops grow slower at night, so a pumpkin can take longer than 120 real seconds.
- Seed costs, sell prices, grow times, request reward, expansion cost, growth multiplier, and lighting keyframes all live in [`src/game/data.rs`](src/game/data.rs).
- Night growth multiplier: `0.65`; this is blended smoothly from lighting, not toggled abruptly at sunset.
- The opening state can be reset by clearing `tiny_acres_save_v1` from browser devtools → Application → Local Storage.

## Tech stack and architecture

- **Rust** (edition 2021, tested with rustc/cargo 1.100.1) compiled to `wasm32-unknown-unknown`
- **Macroquad 0.4.16** (resolved from `macroquad = "0.4.14"`) for windowing, input, sprites, text, and drawing
- **Trunk 0.22.3** for building, hashing, and bundling the static site
- **wasm-bindgen 0.2.131** + **wasm-opt** (from `index.html`, release build)
- **serde / serde_json** for versioned save data
- **web-sys** (`Storage`, `Window` features, WASM target only) for `localStorage`
- **Vercel** static hosting config, no server or database
- No JavaScript or TypeScript is used for game logic; `web/` contains only the thin runtime bridge needed to boot Macroquad's WASM under wasm-bindgen (see [`web/README.md`](web/README.md))

The code separates data, simulation, rendering, and layout:

```text
src/
  main.rs                 App loop: compute layout → update → redraw
  game/
    mod.rs                Game state, action dispatch, notices, input, save timing
    data.rs               All balance numbers, crop definitions, colors, lighting keys
    farm.rs               Plots, context interaction, inventory, market, expansion
    crops.rs              Crop kinds, growth stages, growth math
    villagers.rs          Maple's request and dialogue state
    day_night.rs          Continuous clock, ambient light curve, phase names, growth factor
    save.rs               Versioned SaveData, validation/sanitization, localStorage adapter
    ui.rs                 Responsive Layout, hit testing, UiCache, HUD/panels/dialogue drawing
    render.rs             World layout, atlas-based scene drawing, lighting, lamps, particles
    assets.rs             Embedded atlases/fonts and sprite/nine-slice draw helpers
assets/
  tiles/                  Curated tile atlas (Kenney Tiny Farm/Town + generated plot/water cells)
  crops/                  3 crop rows × 4 growth stages
  characters/             Player and Maple bob frames
  ui/                     Icons atlas, nine-slice panel/button frames
  fonts/                  Fredoka and Nunito (OFL 1.1) with license texts
web/                      Browser runtime bridge (runtime bundle, env shim, instantiation bridge)
scripts/
  build_assets.py         Deterministic atlas generator from the Kenney source packs
  gen_web_env.py          Regenerates web/env.js from WASM import metadata
  vercel-build.sh         Installs Rust target + Trunk on Vercel and runs the release build
index.html                Trunk entry, favicon, import map, canvas loader, wasm-opt flags
Trunk.toml                Trunk build/serve settings
vercel.json               Vercel build command, output directory, security/cache headers
ASSET_SOURCES.md          Source, license, and modification log for every asset
```

## Getting started

### Prerequisites

- Rust and Cargo via [rustup](https://rustup.rs/) (stable toolchain; the vertical slice was built and tested with Rust 1.100.1)
- The WebAssembly target:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- Trunk 0.22.3:
  ```bash
  cargo install trunk --locked
  # or download a prebuilt binary from https://github.com/trunk-rs/trunk/releases
  ```
- A modern browser with WebGL (Chrome, Edge, Firefox, Safari)
- Optional, only for regenerating art: Python 3 with Pillow (see [`ASSET_SOURCES.md`](ASSET_SOURCES.md))

### Run locally

```bash
trunk serve
```

Open <http://127.0.0.1:8080>. Trunk watches `src/` and `index.html` and rebuilds
on change. The first build downloads the matching `wasm-bindgen` CLI and
`wasm-opt` into Trunk's cache. The target and `wasm-opt` flags in `index.html`
enable the bulk-memory and related features that modern LLVM emits.

### Build for production

```bash
trunk build --release
```

Output goes to `dist/` (git-ignored). With `data-wasm-opt="z"` and `-Oz`-style
size optimization the current release WASM is about **0.95 MB**; the rest of
the site is a small HTML shell, one generated JS module, and the runtime glue.
To preview the production build locally with any static server:

```bash
python -m http.server 8080 --bind 127.0.0.1 --directory dist
```

The build uses root-relative URLs (`public_url = "/"`), so the production bundle
is intended to be served from a domain root (as Vercel does).

### Tests and checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The Rust unit tests cover crop growth, plot interactions, insufficient coins,
locked plots, expansion, market sales, the request reward and dialogue unlock,
clock rollover, continuous ambient lighting across a full day, night growth
slowing, and save round-trip/validation/sanitization. There are 18 tests and no
browser-only test runner is required.

Optional native check (no save persistence, native `write_save` is a no-op):

```bash
cargo run
```

The primary target is the browser build above.

## Saving and compatibility

- Storage key: `tiny_acres_save_v1`; format version: `1`.
- Saved fields: coins, day, hour, selected seed, unlocked plot count, all 20 plot states (wild / tilled / planted with crop, growth hours, watered), inventory, and request completion.
- Saves are written after actions that change state and at most every 1.5 seconds otherwise; the clock advances while the page is open.
- On load, the save is validated and sanitized: wrong versions, invalid clock/day, unexpected plot counts, and wrong plot array lengths are rejected (fresh farm); out-of-range growth hours are clamped and plots beyond the unlocked land are reset to wild. A corrupt save never blocks startup.
- If `localStorage` is unavailable (for example, strict private-mode configurations), the game still runs and shows "Saving is unavailable in this browser." once.
- Saves are per browser origin. `http://127.0.0.1:8080` and a deployed Vercel domain have separate saves.

## Responsive behavior and browser support

`Layout::compute` picks one of three modes from the logical viewport:

| Mode | Condition | Layout |
| --- | --- | --- |
| Wide | width ≥ 980 and height ≥ 640 | World and seed bar on the left; stacked Request, Market, and More Land cards on the right |
| Compact landscape | width ≥ 640 and wider than 1.22 × height | World + seed bar on the left; tabs and one panel sheet on the right |
| Compact portrait | everything else | HUD, world, seed bar, tabs, and one panel sheet stacked vertically |

World tile size, grid centering, seed buttons, market rows, portrait sizes, and
dialogue geometry are all computed from the live canvas size. The canvas uses
the full dynamic viewport with `touch-action: none` and `overscroll-behavior:
none`; pointer input accepts both touch and mouse. High-DPI backing stores are
enabled (`high_dpi: true`).

Tested during development in Chrome via Playwright automation at 1280×800
(desktop), 390×844 at DPR 2 (portrait touch), and 844×390 at DPR 2 (landscape
touch): planting, harvesting, Maple's request and dialogue, market selling,
expansion, touch input, and save/reload all passed. Headless Chromium with
SwiftShader was used for these checks; it can log harmless `glBindTexture`
console noise around page reloads or high-DPI resizes. See
[`web/README.md`](web/README.md).

## Browser runtime bridge (`web/`)

wasm-bindgen 0.2.131 emits bare `"env"` imports for Macroquad/miniquad's raw
WASM imports, which browsers cannot resolve directly. The committed glue solves
this without a JS game runtime:

- `web/mq_js_bundle.js` — Macroquad/miniquad's WebGL/input/audio runtime, copied from Macroquad 0.4.16 with two small declaration fixes documented in [`web/README.md`](web/README.md).
- `web/env.js` — generated ES module forwarding the 104 `env` imports to the runtime's `importObject.env`; mapped from `"env"` by the import map in `index.html`.
- `web/wasm_bridge.js` — publishes `wasm_memory` / `wasm_exports` at instantiation time so miniquad's start function works under wasm-bindgen's loader.

If you change Rust dependencies or host imports, regenerate with
`python scripts/gen_web_env.py` after a Cargo build (see [`web/README.md`](web/README.md)).
Everything gameplay-related remains in Rust.

## Deploying to Vercel

Vercel configuration is already committed, but **no deployment is performed by
this repository setup**. The user will create the Vercel project later.

1. Push this repository to `https://github.com/anshuzy52/tiny-acres` (branch `main`).
2. In the Vercel dashboard choose **Add New → Project** and import `anshuzy52/tiny-acres`.
3. Framework preset: **Other**. Leave root directory as the repository root.
4. Build and output settings come from [`vercel.json`](vercel.json):
   - **Build Command:** `bash scripts/vercel-build.sh` (overrides the dashboard field)
   - **Output Directory:** `dist`
   - **Install Command:** `echo 'Tiny Acres has no npm dependencies.'`
5. No environment variables are required.
6. Deploy. There is no serverless function; Vercel serves the contents of `dist/`.

What `scripts/vercel-build.sh` does on Vercel's Linux builder:

- ensures Rust/rustup is installed (via rustup if missing) and adds the `wasm32-unknown-unknown` target;
- downloads the pinned Trunk `0.22.3` release binary for x86_64 or aarch64 Linux when `trunk` is not already present (override with `TRUNK_VERSION` if desired);
- runs `trunk build --release`, during which Trunk downloads its matching wasm-bindgen CLI and `wasm-opt` and applies the size/feature flags from `index.html`;
- verifies that `dist/index.html` exists.

`vercel.json` also adds `X-Content-Type-Options` and `Referrer-Policy` headers
and long-lived immutable caching for hashed `.wasm` files. Trunk hashes JS and
WASM filenames, so those assets are safe to cache indefinitely; `index.html`
should not be cached long-term by browsers under Vercel's default behavior.

If you prefer the CLI after creating the project:

```bash
npm i -g vercel   # only for deployment tooling; not a project dependency
vercel link
vercel --prod
```

### Vercel notes and troubleshooting

- The build relies on outbound GitHub access from Vercel to fetch Trunk and Trunk's tools (wasm-bindgen, wasm-opt). If a build machine blocks those downloads, pre-populate Trunk's tool cache or add the tools to `PATH` and rerun the build script.
- `scripts/vercel-build.sh` targets Linux (Vercel's build image). On Windows, develop with `trunk serve` / `trunk build --release` directly or use WSL/Git Bash.
- `dist/` and `.vercel/` are git-ignored; Vercel always builds from source.
- Nothing in the app requires server-side routing, so no SPA rewrites are needed.

## Assets and licenses

- **Kenney Tiny Farm** and **Kenney Tiny Town** — CC0 1.0. Curated into 16 px atlases by `scripts/build_assets.py`.
- **Generated original art** — plot states, water animation, UI nine-slice frames, and most icons, produced deterministically by the same script (project MIT).
- **Fredoka** and **Nunito** fonts — SIL Open Font License 1.1, with license texts in `assets/fonts/`.
- **Macroquad / miniquad runtime bundle** — MIT OR Apache-2.0; license texts and patch notes in `web/`.
- No Stardew Valley, Animal Crossing, or other commercial game assets are used. No audio assets are included yet.

Full per-cell provenance, derivative edits, license text locations, and
placeholder notes are in [`ASSET_SOURCES.md`](ASSET_SOURCES.md).

## Implemented, placeholders, and next steps

### Implemented in this slice

- Complete single-farm gameplay loop with three crops, market, one villager request with coin reward and unlocked dialogue, one land expansion, continuous day/night clock and lighting, lamps/windows/fireflies, responsive layout, touch + mouse input, and versioned `localStorage` saving.
- Rust unit tests (18) plus browser automation validation at desktop, phone portrait, and phone landscape sizes, including a real reload persistence check.
- Curated CC0/font assets embedded in the binary, deterministic asset pipeline, asset/license documentation, Trunk release build with `wasm-opt`, and Vercel build configuration.

### Placeholders and deliberate stand-ins

- **Generated UI frames/icons and plot tiles** are original script-made art intended to be shippable for a vertical slice, but they are simpler than the Kenney tiles and are the first candidates for a hand-painted art pass.
- **Pumpkin recolor, sparkle overlays, and bob frames** are small derivative edits layered on Kenney CC0 tiles (documented in `ASSET_SOURCES.md`).
- **Maple is represented by the world sprite plus dialogue portrait**, not a separate animated character rig or walk cycle.
- **No audio** (music/SFX) is included; there is no mute control.
- **Only one save slot, one expansion, one request, and one farm scene** exist by design for the vertical slice.

### Next steps

- Create and link the Vercel project, verify the first production build on the live URL, then add the deployment badge/URL to this README.
- Add optional sound effects and a small music loop with a persisted volume toggle.
- Replace generated placeholders with a larger hand-painted tileset and add seasonal tile variants.
- Expand the request system with rotating requests, additional villagers, and dialogue history.
- Consider multiple farm scenes, more upgrades (tools, buildings, automation), and additional crops.
- Add an in-browser end-to-end test script to CI alongside `cargo test` and release builds.
- Finish favicon/PWA polish (web app manifest, touch icon) and run a real-device Safari/iOS and Android Chrome pass.

## Roadmap

- [x] Project scaffold and WASM build
- [x] Farm grid and crop planting
- [x] Harvesting and market selling
- [x] Villager request system (Maple: 3 carrots → 25 coins + unlocked dialogue)
- [x] Day/night cycle with smooth ambient lighting and warm lamps/windows
- [x] Save and load system (`localStorage`, versioned, validated)
- [x] First farm upgrade (More Land: +2 plots for 30 coins)
- [x] Responsive desktop/mobile layouts with mouse + touch input
- [x] Asset and license documentation
- [x] Vercel build configuration (deployment pending user-created Vercel project)
- [ ] Sound effects and music
- [ ] Additional crops, requests, villagers, and scenes (post-slice)

## License

Project code and original generated assets are MIT-licensed; see [`LICENSE`](LICENSE).
Third-party assets and fonts remain under their listed licenses (CC0, OFL 1.1,
MIT OR Apache-2.0) as detailed in [`ASSET_SOURCES.md`](ASSET_SOURCES.md) and
[`web/README.md`](web/README.md).
