# Orbit Forge

Free to download and use. You may use your exported wallpapers for free.

Open dist/index.html in a modern browser, even offline. Drag the planet to tilt the rings. Type a seed to reproduce a world or use Shuffle to explore. Export saves the current settings as a 3840 × 2160 PNG.

The Rust library renders RGBA pixels into WebAssembly memory using layered value noise, sphere normals and an inclined ring plane. The browser draws the background stars and encodes the PNG. Lighting and ring shadows are stylized.

To rebuild on Linux or macOS, install stable Rust via rustup, Python 3 and zip. Run from the project directory.

    rustup target add wasm32-unknown-unknown
    cargo test
    sh build.sh

The build embeds WebAssembly in dist/index.html and packages the project in dist/orbit-forge.zip.

Choose Animate to preview rotation. Live wallpaper renders one full 15-second turn in 720p WebM at 20 fps. Use a browser with VP8 WebCodecs support such as Chrome or Edge. Import the file into a compatible video wallpaper player and enable looping.
