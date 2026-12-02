mod gen;
mod synth;
mod ui;

use clap::{Parser, ValueEnum};
use eframe::egui;
use gen::{generate, KeyKind};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliTarget {
    Ssh,
    Wireguard,
    Age,
    Jwt,
    Token,
    Passphrase,
    Env,
}

impl From<CliTarget> for KeyKind {
    fn from(t: CliTarget) -> Self {
        match t {
            CliTarget::Ssh => KeyKind::SshEd25519,
            CliTarget::Wireguard => KeyKind::WireGuard,
            CliTarget::Age => KeyKind::Age,
            CliTarget::Jwt => KeyKind::JwtHmac,
            CliTarget::Token => KeyKind::ApiToken,
            CliTarget::Passphrase => KeyKind::Passphrase,
            CliTarget::Env => KeyKind::EnvBundle,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "keyforge",
    version,
    about = "Old-school 16-bit keygen-style cryptographic key, token & secret generator"
)]
struct Args {
    /// Run in headless CLI mode and print a generated key to stdout
    #[arg(long, value_enum)]
    cli: Option<CliTarget>,

    /// Suppress the retro ASCII banner in --cli mode (pipe-friendly)
    #[arg(long)]
    raw: bool,

    /// Start the retro GUI with chiptune audio muted
    #[arg(long)]
    mute: bool,
}

const ASCII_BANNER: &str = r#"
  _  __          ______
 | |/ /___ _   _|  ____|__  _ __ __ _  ___
 | ' // _ \ | | | |__ / _ \| '__/ _` |/ _ \
 | . \  __/ |_| |  __| (_) | | | (_| |  __/
 |_|\_\___|\__, |_|   \___/|_|  \__, |\___|
            __/ |                __/ |
           |___/  v0.1.0 // OS  |___/ CSPRNG
"#;

fn main() -> eframe::Result<()> {
    let args = Args::parse();

    if let Some(target) = args.cli {
        let kind: KeyKind = target.into();
        match generate(kind) {
            Ok(out) => {
                if !args.raw {
                    eprintln!("{ASCII_BANNER}");
                    eprintln!(
                        "  [{}] ({}-bit entropy) — {}",
                        kind.label(),
                        out.entropy_bits,
                        out.tip
                    );
                    eprintln!();
                }
                println!("{}", out.format_for_clipboard());
                return Ok(());
            }
            Err(err) => {
                eprintln!("keyforge error: {err}");
                std::process::exit(1);
            }
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([520.0, 385.0])
            .with_resizable(false)
            .with_title("KEYFORGE v0.1.0 // 16-BIT CRYPTO KEYGEN"),
        ..Default::default()
    };

    let start_muted = args.mute;
    eframe::run_native(
        "keyforge",
        options,
        Box::new(move |_cc| Ok(Box::new(ui::KeyforgeApp::new(start_muted)))),
    )
}
