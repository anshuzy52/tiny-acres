# tiny-acres
A cozy browser farming tycoon built in Rust with Macroquad and WebAssembly.
# Tiny Acres

A cozy browser farming tycoon game built in Rust with Macroquad and WebAssembly.

Grow crops, complete villager requests, upgrade your farm, and turn a tiny plot of land into a charming little village.

## Status

Early development. The first goal is a playable vertical slice with a small farm, three crops, one villager, and a day/night cycle.

## Planned Features

- Plant, water, and harvest crops
- Sell produce at the village market
- Complete villager requests for coins and reputation
- Upgrade plots, tools, and farm buildings
- Collect tiny villagers with short story moments
- Smooth day/night cycle with ambient lighting
- Local save data in the browser
- Responsive desktop and mobile controls

## Tech Stack

- Rust
- Macroquad
- WebAssembly
- Trunk
- localStorage via web-sys
- Vercel for hosting

## Getting Started

### Prerequisites

- Rust and Cargo
- The WebAssembly target
- Trunk

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

### Run locally

```bash
trunk serve
```

### Build for production

```bash
trunk build --release
```

The production files will be generated in `dist/`.

## Deploying to Vercel

- Build command: `trunk build --release`
- Output directory: `dist`

## Project Structure

```text
src/
  main.rs
  game/
    mod.rs
    farm.rs
    crops.rs
    villagers.rs
    day_night.rs
    save.rs
    ui.rs
assets/
  tiles/
  crops/
  characters/
  ui/
  fonts/
```

## Roadmap

- [ ] Project scaffold and WASM build
- [ ] Farm grid and crop planting
- [ ] Harvesting and market selling
- [ ] Villager request system
- [ ] Day/night cycle
- [ ] Save and load system
- [ ] First farm upgrade
- [ ] Sound effects and music
- [ ] Vercel deployment

## Assets and Licenses

All third-party assets and their licenses are documented in [ASSET_SOURCES.md](ASSET_SOURCES.md).

## License

MIT
