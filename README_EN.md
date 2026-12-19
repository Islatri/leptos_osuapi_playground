# LeptosOsuapiPlayground

[![CI](https://github.com/Islatri/leptos_osuapi_playground/actions/workflows/ci.yml/badge.svg)](https://github.com/Islatri/leptos_osuapi_playground/actions/workflows/ci.yml)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

English · [中文](README.md)

LeptosOsuapiPlayground is a browser playground for
[osynic_osuapi](https://github.com/Osynicite/osynic_osuapi), written in Rust with Leptos (CSR)
and WebAssembly. It demonstrates selected osu! API v1 and v2 workflows. It is not an official
osu! product and is not the client library itself.

## Supported scope

| Capability | Status | Notes |
| --- | --- | --- |
| osu! API v1 demos | WebAssembly | Beatmap, user, recent, best-score and score queries; requires an API Key and a CORS proxy |
| osu! API v2 OAuth | WebAssembly | Authorization-code callback; tokens stay in the current tab's `sessionStorage`, with no refresh-token flow |
| osu! API v2 profiles | WebAssembly | Current user and lookup by ID or username; a missing `statistics` field shows an empty state |
| Multilingual UI | WebAssembly | Seven locales; parts of the V2 demo still use English copy |
| Hosting | Migrated | Production site: <https://osynic-osuapi.hakochest.deno.net>; new Deno Deploy uses prebuilt static uploads and is scheduled to sunset in April 2027 |

This is a static frontend with no resident backend. The production site has been migrated to
the new Deno Deploy, with `https://osynic-cors.hakochest.deno.net/` as the default CORS proxy
and `https://osynic-oauth.hakochest.deno.net/auth` as the default OAuth entrypoint. The OAuth
button opens that dedicated backend, which keeps the Client Secret, validates a signed state
cookie, exchanges the code, and returns to this site through a URL fragment. A browser cannot
keep an OAuth Client Secret confidential, so this app never asks for or submits one. A complete
authorization still requires the backend callback
`https://osynic-oauth.hakochest.deno.net/callback` to be registered for the osu! application.

## Requirements

- Rust 1.85 or newer (edition 2024; the project MSRV is 1.85.0).
- The `wasm32-unknown-unknown` target.
- Trunk 0.21.14 or a compatible version.
- Deno 2.7+ only for deployment; authenticate with interactive `deno deploy` login or a temporary `DENO_DEPLOY_TOKEN`.

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.21.14 --locked
```

## Project structure

```text
src/
  app.rs              Page entry and section composition
  auth.rs             OAuth callback parsing and session expiry
  config.rs           Build-time endpoint configuration
  display.rs          Profile formatting helpers
  components/         Demo components, OAuth panel and UI sections
  layouts/ stores/    Layouts and theme settings
locales/              Seven Fluent translation files
deno.jsonc            New Deno Deploy org/app configuration
scripts/              Documentation validation and prebuilt deployment scripts
public/               Static source assets
```

## Run locally

```bash
trunk serve
```

Open `http://localhost:1420`. For a production static bundle, run:

```bash
trunk build --release --locked
```

The output is written to the Git-ignored `dist/` directory and can be served by any static file
server. The project has no server entrypoint and no longer uses `serve.js`.

## Deployment configuration

These variables are read while compiling the WASM bundle; rebuild after changing them.

| Variable | Purpose | Default |
| --- | --- | --- |
| `OSYNIC_OSU_OAUTH_START_URL` | OAuth authorization entrypoint | `https://osynic-oauth.hakochest.deno.net/auth` |
| `OSYNIC_OSU_PROXY_URL` | CORS proxy prefix | `https://osynic-cors.hakochest.deno.net/` |

```bash
OSYNIC_OSU_OAUTH_START_URL=https://oauth.example.org/auth \
OSYNIC_OSU_PROXY_URL=https://proxy.example.org/ \
trunk build --release --locked
```

## Deploying to Deno Deploy

The new Deno Deploy build environment does not include Rust, Cargo or Trunk, so this project
builds locally and uploads the prebuilt `dist/`. The deploy script copies the output to a
temporary directory outside the checkout so the CLI's `.gitignore` handling cannot skip `dist/`.

```bash
python scripts/deploy-deno.py
```

The script reads `hakochest/osynic-osuapi` from [deno.jsonc](deno.jsonc), runs the release build,
uploads it, requires the revision to be `routed`, and requests the production URL to verify the
HTML. Use `--skip-build` to reuse an existing build. Before the first run, authenticate with an
interactive `deno deploy` login or set a temporary `DENO_DEPLOY_TOKEN` in the current process.
Normal CI only runs quality gates and never deploys.

## Usage conventions

- The V1 API Key stays in current-page memory and is not written to browser storage; requests
  are forwarded through the CORS proxy to osu!, so use a dedicated demo Key rather than a
  production secret.
- OAuth callback fragments are decoded as `application/x-www-form-urlencoded`; error callbacks
  and expired sessions explain the problem and ask for re-authorization.
- Tokens have a 60-second expiry safety margin; future timestamps, empty tokens and invalid
  `expires_in` values are rejected.
- This demo does not perform automatic token refresh and never handles a Client Secret in the
  browser.
- User profiles come directly from osu! API responses. Missing fields render as an empty state
  or `N/A`; do not treat them as a complete data model.
- Upstream 0.1.12 does not URL-encode the username path segment yet; usernames with spaces or
  reserved characters may fail, so prefer a numeric user ID.
- The new Deno Deploy is also scheduled to sunset in April 2027; keep `dist/` portable rather
  than treating it as a permanent host.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo check --all-features --locked --target wasm32-unknown-unknown
trunk build --release --locked
python scripts/validate-docs.py
```

Run MSRV verification with `cargo +1.85.0 test --all-features --locked`. CI runs the same gates
on stable, MSRV 1.85.0 and the WASM/Trunk target.

- Contribution workflow: [CONTRIBUTING.md](CONTRIBUTING.md)
- Coding-agent guidance: [AGENTS.md](AGENTS.md)
- Changelog: [CHANGELOG.md](CHANGELOG.md)
- Upstream client: [Osynicite/osynic_osuapi](https://github.com/Osynicite/osynic_osuapi)

## Credits and license

This project uses [osynic_osuapi](https://crates.io/crates/osynic_osuapi), Leptos, Gloo and the
Fluent ecosystem. osu! is a trademark of ppy; this project is not affiliated with osu!.

This project is licensed under the [MIT License](LICENSE).
