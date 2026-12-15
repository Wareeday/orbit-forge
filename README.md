# Orbit Forge

Generate a ringed gas giant, watch it rotate, and export a wallpaper. The Rust renderer runs in your browser through WebAssembly. No account or server-side rendering required.

**[Launch the live demo](https://orbit-forge-studio.wareeday-6117.chatgpt.site/)** · [Download the offline app and source](https://orbit-forge-studio.wareeday-6117.chatgpt.site/orbit-forge.zip) · [Build from source](#build-from-source)

![Orbit Forge showing Vesper rotating with bright amber cloud bands and tilted rings](https://raw.githubusercontent.com/Wareeday/orbit-forge/main/docs/motion.png)

## Create a wallpaper

1. Select **Shuffle** to discover a planet, or enter a seed to reproduce its cloud pattern.
2. Choose one of five palettes. Drag horizontally to tilt the planet, then adjust sunlight and rings.
3. Select **Animate** to preview the rotation. Pause on a favorite frame or export a complete turn.

| Control | Output | Best for |
| --- | --- | --- |
| Export 4K | 3840 × 2160 PNG | Desktop backgrounds |
| Live wallpaper | 1280 × 720 WebM, 20 fps, 15 seconds | Video wallpaper players with looping enabled |
| Save offline | Self-contained HTML file | Running the studio without a connection |

Video export requires a browser with WebCodecs and VP8 encoding support. Try a recent Chrome or Edge release. Import the downloaded WebM into a compatible wallpaper player and enable repeat.

## Gallery

| Vesper · Ember | Aurelia · Lagoon |
| --- | --- |
| ![Vesper in the Ember palette](https://raw.githubusercontent.com/Wareeday/orbit-forge/main/docs/studio.png) | ![Aurelia in the Lagoon palette](https://raw.githubusercontent.com/Wareeday/orbit-forge/main/docs/lagoon.png) |
| Seed 48219 · Tilt 23° · Sunlight 59% | Seed 78431 · Tilt −17° · Sunlight 59% |

## How rotation works

Rust computes cloud bands from layered procedural noise and caches the surface by latitude and longitude. Each frame samples that map at a new longitude, blending neighboring values to keep motion smooth. Lighting and ring shadows stay fixed as the planet turns.

The preview uses the same resolution during playback and pause, up to 1920 × 1600. The browser schedules frames with `requestAnimationFrame`. Video export uses fixed timestamps so rendering speed does not change the length of the clip.

## Build from source

Install stable Rust with rustup, Python 3, and zip. Run these commands in a Linux or macOS shell.

```sh
git clone https://github.com/Wareeday/orbit-forge.git
cd orbit-forge
rustup target add wasm32-unknown-unknown
cargo test
sh build.sh
python3 -m http.server 3000 --directory dist
```

Open [localhost:3000](http://localhost:3000). The build embeds the compiled renderer from [src/lib.rs](src/lib.rs) into [studio.html](studio.html) and writes the standalone app and ZIP to `dist/`.

## Usage

Orbit Forge is free to download and use. You can use your exported wallpapers for free.

## Report a problem

[Browse open issues](https://github.com/Wareeday/orbit-forge/issues) or [file a bug report](https://github.com/Wareeday/orbit-forge/issues/new). Include your browser, device, planet seed, and steps to reproduce the problem. For rendering issues, attach a screenshot or short recording.

[Issue #1](https://github.com/Wareeday/orbit-forge/issues/1) tracks automated tests for preview sharpness during rotation.
