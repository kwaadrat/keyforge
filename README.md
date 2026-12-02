# KEYFORGE ⚡

> **Old-school 16-bit keygen vibes, powered by real cryptography.**  
> Generate SSH Ed25519, WireGuard, Age, JWT/HMAC, API tokens, Diceware passphrases, and `.env` secret bundles — 100% offline using your OS CSPRNG, with a procedural 16-bit chiptune soundtrack and a retro scroller.

![CI](https://github.com/kwaadrat/keyforge/actions/workflows/ci.yml/badge.svg)
![Security & CVE Scan](https://github.com/kwaadrat/keyforge/actions/workflows/security.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-00FF9C?style=flat-square)
![Rust](https://img.shields.io/badge/Built_with-Rust-000000?style=flat-square&logo=rust)
![Offline](https://img.shields.io/badge/Network-Zero_Telemetry-38BDF8?style=flat-square)

---

### ✨ Features

- 🔑 **Real CSPRNG Keys (100% offline):**
  - **SSH Keypair** (`Ed25519`, OpenSSH public + private PEM)
  - **WireGuard** (`X25519` Base64 peer public + interface private key)
  - **Age Identity** (`age1...` recipient + `AGE-SECRET-KEY-1...` secret)
  - **JWT / HMAC-SHA256 Secret** (256-bit Base64URL + Hex)
  - **API Token** (`kf_live_...` prefixed, 192-bit)
  - **Diceware Passphrase** (6-word dash-separated)
  - **`.env` Secrets Bundle** (ready-to-paste `APP_SECRET_KEY`, `JWT_SECRET`, `ENCRYPTION_KEY_HEX`, `API_TOKEN`)
- 🎵 **Procedural 16-bit Chiptune Synth:** 4-channel A-minor arpeggio + bass + percussion synthesized in memory (`tinyaudio`), with a `[ MUTE ♫ ]` toggle and `--mute` flag.
- 🖥️ **Retro Keygen UI + Fast CLI:** Tiny fixed-size window with starfield banner, clipboard copy, and `--cli <target>` for scripts/CI.

---

### 🚀 Quick Start

#### Download Prebuilt Binary
Grab the latest release for **Linux (`x86_64`)**, **Windows (`.exe` / `.zip`)**, or **macOS (`arm64` / `x86_64`)** from [Releases](../../releases).

#### CLI Usage
```bash
# Launch the retro 16-bit GUI
keyforge

# Launch GUI muted
keyforge --mute

# Headless CLI mode (with retro ASCII banner on stderr, clean key on stdout)
keyforge --cli ssh
keyforge --cli wireguard
keyforge --cli age
keyforge --cli jwt
keyforge --cli token
keyforge --cli passphrase
keyforge --cli env

# Pipe-friendly raw output (no ASCII banner)
keyforge --cli token --raw
```

#### Build from Source
```bash
cargo build --release
```

---

### 🔒 Security Note
- All randomness comes directly from `OsRng` (`getrandom` / OS CSPRNG).
- Temporary secret byte buffers are zeroized (`zeroize`).
- Zero network calls, zero analytics, zero telemetry.
