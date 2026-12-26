# CLIO

A terminal-style website written in Rust, compiled to WebAssembly.

## Run locally
    rustup target add wasm32-unknown-unknown
    cargo install --locked trunk
    trunk serve --open

## Deploy
1. Push this folder to a GitHub repository, on the `main` branch.
2. In the repository: Settings > Pages > Source: **GitHub Actions**.
3. If the first run failed before step 2, re-run it from the Actions tab.

## Add a page
Create `pages/name.txt`, then add one line to `src/pages.rs`.
