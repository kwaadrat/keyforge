```text
 _  __          _____
| |/ /___ _   _|  ___|__  _ __ __ _  ___
| ' // _ \ | | | |_ / _ \| '__/ _` |/ _ \
| . \  __/ |_| |  _| (_) | | | (_| |  __/
|_|\_\___|\__, |_|  \___/|_|  \__, |\___|
          |___/               |___/
```

[![CI](https://github.com/kwaadrat/keyforge/actions/workflows/ci.yml/badge.svg)](https://github.com/kwaadrat/keyforge/actions/workflows/ci.yml)
[![Security](https://github.com/kwaadrat/keyforge/actions/workflows/security.yml/badge.svg)](https://github.com/kwaadrat/keyforge/actions/workflows/security.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Offline cryptographic key, identity, and token generator with a software-rendered 480x300 keygen UI, real-time 16-bit chiptune synth, and scriptable CLI. Written in Rust (`minifb` + `tinyaudio`, zero webview, zero telemetry).

![Keyforge GUI](docs/preview.png)

## Primitives

| Target | Algorithm / Format | Entropy |
| :--- | :--- | :--- |
| `ssh` | Ed25519 OpenSSH keypair (`ssh-ed25519` + PEM) | 256-bit |
| `wireguard` | Curve25519 private + public key (base64) | 256-bit |
| `age` | `age` X25519 identity + `age1...` recipient | 256-bit |
| `jwt` | HS256 / HMAC-SHA256 secret (base64url) | 256-bit |
| `token` | OS CSPRNG URL-safe base64 (`kf_live_` prefix) | 192-bit |
| `passphrase` | 6-word diceware-style passphrase + 2-digit suffix | ~48-bit |
| `env` | `.env` secrets bundle (`APP_KEY`, `JWT_SECRET`, `DB_PASS`, `API_TOKEN`) | 256-bit |

All randomness comes from OS CSPRNG via `OsRng`. Secret buffers are wiped with `zeroize`.

## Usage

### GUI (`480x300` software framebuffer)

Launch without arguments:

```sh
keyforge
```

Hotkeys:
- `SPACE` / `ENTER` / `G` — generate new material
- `C` — copy active output to clipboard
- `M` — mute/unmute chiptune tracker
- `LEFT` / `RIGHT` / `TAB` — switch primitive
- `ESC` — quit

### CLI (pipes & scripts)

```sh
keyforge --cli ssh
keyforge --cli ssh --raw > ~/.ssh/id_ed25519
keyforge --cli ssh --raw --pub > ~/.ssh/id_ed25519.pub
keyforge --cli wireguard --raw
keyforge --cli age --raw > key.age
keyforge --cli jwt --raw
keyforge --cli token --raw
keyforge --cli passphrase --raw
keyforge --cli env --raw > .env
```

Flags:
- `--cli <target>` — headless stdout mode (`ssh`, `wireguard`, `age`, `jwt`, `token`, `passphrase`, `env`)
- `--raw` — emit only the raw primary secret without banner, borders, or headers (script-friendly)
- `--pub` — emit only the public key (`ssh`, `wireguard`, `age`)
- `--mute` — launch GUI without audio

## Build

Requires Rust stable (`1.80+`). On Linux, `libasound2-dev` and `libxkbcommon-dev` are needed for audio and X11/Wayland input.

```sh
cargo build --release
```

Release profile (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`).

## Verification & Supply Chain

CI enforces:
- `cargo fmt --check` & `cargo clippy --all-targets -- -D warnings` on Linux and Windows
- `cargo test --locked`
- `cargo audit` & `cargo deny check` (`deny.toml`: bans unapproved licenses and known RustSec advisories)
- GitHub Actions SHA-pinned workflows & release SHA256 checksums

## License

MIT — see [LICENSE](LICENSE).
