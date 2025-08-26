## Rust Pong (Bevy)

[![Screenshot of the game](assests/image.png)](https://<your-github-username>.github.io/rust_pong/)

- **Play in browser**: once GitHub Pages is enabled, open: `https://<your-github-username>.github.io/rust_pong/`
- **Controls**: Arrow Left/Right to move the bottom paddle

### Run locally (WebAssembly)

Using Nix (recommended):

1. Enter the dev shell:
   - `nix develop` (flakes)
2. Build and serve:
   - `trunk serve` (open `http://127.0.0.1:8080/`)

Without Nix:

1. Install prerequisites:
   - `rustup target add wasm32-unknown-unknown`
   - `cargo install --locked trunk`
2. Build and serve:
   - `trunk serve`

### Deploy to GitHub Pages

This repo includes a workflow that builds with Trunk and deploys to GitHub Pages.

Steps:
- Ensure Pages is enabled in the repo settings:
  - Settings → Pages → Build and deployment → Source: GitHub Actions
- Push to `main` (or run the workflow manually). The workflow will publish to Pages.
- After deployment, update the link at the top of this README with your GitHub username.

Notes:
- `Trunk.toml` sets `public_url = "/rust_pong/"` so asset paths work under the repo path on Pages.

