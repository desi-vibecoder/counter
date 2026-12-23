# Simple Counter (Rust + WebAssembly)

A faithful replica of [simplecounter.app](https://simplecounter.app) built in **Rust** and compiled to **WebAssembly** with `wasm-bindgen` and `web-sys`.

## Features

- **Minimal full-viewport counter** (`-9999` to `9999`) with responsive `clamp(...)` typography scaling by character length (1–5 characters, including minus sign).
- **Keyboard shortcuts**: `ArrowUp`, `ArrowRight`, `+`, `=` to increment; `ArrowDown`, `ArrowLeft`, `-` to decrement (ignored while typing in inputs or when a modal is open).
- **Settings**:
  - Live **Set count** numeric input (clamped to `-9999..=9999`, `Enter` commits and closes).
  - **Limit Tracking** toggle with advisory remaining count (`AVAILABLE` / flashing `LIMIT REACHED`, continues counting past limit into negative availability).
  - **24 color themes** in a 6×4 swatch grid with smooth background transitions.
- **Reset confirmation** that resets the count to `0` while keeping your chosen theme and limit configuration.
- **Fullscreen toggle** synchronized with the browser Fullscreen API.
- **Local persistence** via `localStorage` across reloads.
- **Responsive layout** adapting between landscape (side buttons) and portrait (bottom buttons).

## Local Development

```bash
# Install wasm32 target (once)
rustup target add wasm32-unknown-unknown

# Run unit tests
cargo test

# Build WASM bundle (requires wasm-bindgen-cli 0.2.130)
cargo build --release --target wasm32-unknown-unknown
mkdir -p dist/pkg
wasm-bindgen --target web --no-typescript --out-dir dist/pkg target/wasm32-unknown-unknown/release/counter.wasm
cp index.html style.css favicon.svg dist/

# Serve locally
python3 -m http.server 8080 --directory dist
```

## Credits

Inspired by [Simple Counter](https://simplecounter.app) by [Henry Egloff](https://henryegloff.com/).
