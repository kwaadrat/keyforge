mod font;
mod gen;
mod synth;
mod ui;

use gen::{generate, KeyKind};

const ASCII_BANNER: &str = r#"
  _  __          ______
 | |/ /___ _   _|  ____|__  _ __ __ _  ___
 | ' // _ \ | | | |__ / _ \| '__/ _` |/ _ \
 | . \  __/ |_| |  __| (_) | | | (_| |  __/
 |_|\_\___|\__, |_|   \___/|_|  \__, |\___|
            __/ |                __/ |
           |___/  v0.1.2 // OS  |___/ CSPRNG
"#;

fn parse_target(s: &str) -> Option<KeyKind> {
    match s {
        "ssh" => Some(KeyKind::SshEd25519),
        "wireguard" => Some(KeyKind::WireGuard),
        "age" => Some(KeyKind::Age),
        "jwt" => Some(KeyKind::JwtHmac),
        "token" => Some(KeyKind::ApiToken),
        "passphrase" => Some(KeyKind::Passphrase),
        "env" => Some(KeyKind::EnvBundle),
        _ => None,
    }
}

fn print_help() {
    eprintln!(
        "keyforge {}\n\
         Offline CSPRNG keygen with 16-bit chiptune synth and pixel-art UI\n\n\
         USAGE:\n\
         \tkeyforge [--mute] [--beeper]\n\
         \tkeyforge --cli <ssh|wireguard|age|jwt|token|passphrase|env> [--raw]\n\n\
         FLAGS:\n\
         \t--cli <target>  Generate key on stdout (banner on stderr)\n\
         \t--raw           Suppress ASCII banner in --cli mode\n\
         \t--mute          Start GUI with chiptune audio muted\n\
         \t--beeper        Start GUI in 1-bit PC Speaker PWM mode\n\
         \t-h, --help      Print help\n\
         \t-V, --version   Print version",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() {
    let mut cli_target: Option<KeyKind> = None;
    let mut raw = false;
    let mut mute = false;
    let mut beeper = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "-V" | "--version" => {
                println!("keyforge {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--raw" => raw = true,
            "--mute" => mute = true,
            "--beeper" => beeper = true,
            "--cli" => {
                let Some(val) = args.next() else {
                    eprintln!("keyforge: --cli requires a target (ssh|wireguard|age|jwt|token|passphrase|env)");
                    std::process::exit(2);
                };
                match parse_target(&val) {
                    Some(k) => cli_target = Some(k),
                    None => {
                        eprintln!("keyforge: unknown target '{val}'");
                        std::process::exit(2);
                    }
                }
            }
            other => {
                eprintln!("keyforge: unknown argument '{other}' (see --help)");
                std::process::exit(2);
            }
        }
    }

    if let Some(kind) = cli_target {
        match generate(kind) {
            Ok(out) => {
                if !raw {
                    eprintln!("{ASCII_BANNER}");
                    eprintln!(
                        "  [{}] ({}-bit entropy) -- {}",
                        kind.label(),
                        out.entropy_bits,
                        out.tip
                    );
                    eprintln!();
                }
                println!("{}", out.format_for_clipboard());
            }
            Err(err) => {
                eprintln!("keyforge error: {err}");
                std::process::exit(1);
            }
        }
        return;
    }

    ui::run(mute, beeper);
}
