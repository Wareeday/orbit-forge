#!/bin/sh
set -eu
cargo build --release --target wasm32-unknown-unknown
mkdir -p dist
python3 - <<'PY'
from pathlib import Path
import base64
wasm=Path('target/wasm32-unknown-unknown/release/orbit_forge.wasm').read_bytes()
Path('dist/index.html').write_text(Path('studio.html').read_text().replace('WASM_BINARY',base64.b64encode(wasm).decode()))
PY
zip -q dist/orbit-forge.zip src/lib.rs Cargo.toml Cargo.lock studio.html build.sh README.md dist/index.html
