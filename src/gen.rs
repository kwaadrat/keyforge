use age::secrecy::ExposeSecret;
use base64::{
    engine::general_purpose::STANDARD as B64_STD,
    engine::general_purpose::URL_SAFE_NO_PAD as B64_URL, Engine,
};
use rand::rngs::OsRng;
use rand::RngCore;
use ssh_key::{Algorithm, LineEnding, PrivateKey};
use x25519_dalek::{PublicKey as X25519Public, StaticSecret};
use zeroize::Zeroize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    SshEd25519,
    WireGuard,
    Age,
    JwtHmac,
    ApiToken,
    Passphrase,
    EnvBundle,
}

impl KeyKind {
    pub const ALL: &'static [KeyKind] = &[
        KeyKind::SshEd25519,
        KeyKind::WireGuard,
        KeyKind::Age,
        KeyKind::JwtHmac,
        KeyKind::ApiToken,
        KeyKind::Passphrase,
        KeyKind::EnvBundle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            KeyKind::SshEd25519 => "SSH Keypair (Ed25519)",
            KeyKind::WireGuard => "WireGuard (X25519)",
            KeyKind::Age => "Age Encryption Identity",
            KeyKind::JwtHmac => "JWT / HMAC-SHA256 Secret",
            KeyKind::ApiToken => "API Token (kf_live_...)",
            KeyKind::Passphrase => "Diceware Passphrase (6 words)",
            KeyKind::EnvBundle => "Dotenv Secrets Bundle",
        }
    }
}

#[derive(Debug, Clone)]
pub struct GeneratedKey {
    pub primary_label: &'static str,
    pub primary: String,
    pub secondary_label: Option<&'static str>,
    pub secondary: Option<String>,
    pub entropy_bits: u32,
    pub tip: &'static str,
}

impl GeneratedKey {
    pub fn format_for_clipboard(&self) -> String {
        match (&self.secondary_label, &self.secondary) {
            (Some(sec_lbl), Some(sec)) => format!(
                "# {}\n{}\n\n# {}\n{}",
                self.primary_label, self.primary, sec_lbl, sec
            ),
            _ => self.primary.clone(),
        }
    }
}

const WORDS: &[&str] = &[
    "anchor", "beacon", "cipher", "cobalt", "copper", "cosmos", "crater", "crypto", "dagger",
    "delta", "dynamo", "ember", "enigma", "falcon", "ferrite", "flicker", "forge", "fusion",
    "galaxy", "garnet", "glacier", "granite", "helium", "horizon", "indigo", "ion", "jackal",
    "jasper", "kernel", "krypton", "laser", "lattice", "lithium", "lumen", "magnet", "mantis",
    "matrix", "mercury", "meteor", "mirage", "nebula", "neon", "neutron", "nexus", "nimbus",
    "obsidian", "omega", "onyx", "orbit", "osprey", "oxide", "ozone", "paradox", "phantom",
    "photon", "pixel", "plasma", "prism", "proton", "pulsar", "quasar", "quartz", "radar",
    "reactor", "relay", "ridge", "ripple", "rocket", "ruby", "saber", "saturn", "scalar",
    "sentinel", "shadow", "signal", "silicon", "siren", "solaris", "sonar", "spark", "specter",
    "spiral", "static", "stellar", "stratum", "surge", "synth", "tactile", "tangent", "tempest",
    "tensor", "thunder", "titanium", "token", "topaz", "torus", "tracer", "trident", "tritium",
    "turbine", "umbra", "vector", "velvet", "vertex", "vortex", "warden", "wave", "whisper",
    "xenon", "zenith", "zephyr", "zircon",
];

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    OsRng.fill_bytes(&mut buf);
    buf
}

fn pick_word() -> &'static str {
    let idx = (OsRng.next_u32() as usize) % WORDS.len();
    WORDS[idx]
}

pub fn generate(kind: KeyKind) -> Result<GeneratedKey, String> {
    match kind {
        KeyKind::SshEd25519 => {
            let private_key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519)
                .map_err(|e| format!("failed to generate Ed25519 key: {e}"))?;
            let public_openssh = private_key
                .public_key()
                .to_openssh()
                .map_err(|e| format!("failed to encode OpenSSH public key: {e}"))?;
            let private_openssh = private_key
                .to_openssh(LineEnding::LF)
                .map_err(|e| format!("failed to encode OpenSSH private key: {e}"))?;
            Ok(GeneratedKey {
                primary_label: "Public Key (authorized_keys)",
                primary: public_openssh,
                secondary_label: Some("Private Key (id_ed25519)"),
                secondary: Some(private_openssh.to_string()),
                entropy_bits: 256,
                tip: "Save private key with chmod 600 ~/.ssh/id_ed25519",
            })
        }
        KeyKind::WireGuard => {
            let secret = StaticSecret::random_from_rng(OsRng);
            let public = X25519Public::from(&secret);
            let mut priv_bytes = secret.to_bytes();
            let priv_b64 = B64_STD.encode(priv_bytes);
            priv_bytes.zeroize();
            let pub_b64 = B64_STD.encode(public.as_bytes());
            Ok(GeneratedKey {
                primary_label: "Public Key (Peer)",
                primary: pub_b64,
                secondary_label: Some("Private Key (Interface)"),
                secondary: Some(priv_b64),
                entropy_bits: 256,
                tip: "Never commit WireGuard PrivateKey to git",
            })
        }
        KeyKind::Age => {
            let identity = age::x25519::Identity::generate();
            let recipient = identity.to_public().to_string();
            let secret = identity.to_string().expose_secret().to_string();
            Ok(GeneratedKey {
                primary_label: "Public Recipient (age -r)",
                primary: recipient,
                secondary_label: Some("Secret Identity (keys.txt)"),
                secondary: Some(secret),
                entropy_bits: 256,
                tip: "Encrypt with: age -r <recipient> -o secret.age file",
            })
        }
        KeyKind::JwtHmac => {
            let mut raw = random_bytes::<32>();
            let b64 = B64_URL.encode(raw);
            let hex_str = hex::encode(raw);
            raw.zeroize();
            Ok(GeneratedKey {
                primary_label: "JWT Secret (Base64URL, 256-bit)",
                primary: b64,
                secondary_label: Some("Hex Representation"),
                secondary: Some(hex_str),
                entropy_bits: 256,
                tip: "Suitable for HS256/HS384/HS512 signing secrets",
            })
        }
        KeyKind::ApiToken => {
            let mut raw = random_bytes::<24>();
            let token = format!("kf_live_{}", B64_URL.encode(raw));
            raw.zeroize();
            Ok(GeneratedKey {
                primary_label: "Bearer / API Token",
                primary: token,
                secondary_label: None,
                secondary: None,
                entropy_bits: 192,
                tip: "Prefixed token format for easy secret scanning detection",
            })
        }
        KeyKind::Passphrase => {
            let words: Vec<&str> = (0..6).map(|_| pick_word()).collect();
            let phrase = words.join("-");
            Ok(GeneratedKey {
                primary_label: "Passphrase (6 random words)",
                primary: phrase,
                secondary_label: None,
                secondary: None,
                entropy_bits: 40,
                tip: "Use 8+ words or a password manager for master keys",
            })
        }
        KeyKind::EnvBundle => {
            let mut app_secret = random_bytes::<32>();
            let mut jwt_secret = random_bytes::<32>();
            let mut enc_key = random_bytes::<32>();
            let mut api_tok = random_bytes::<24>();
            let bundle = format!(
                "APP_SECRET_KEY={}\nJWT_SECRET={}\nENCRYPTION_KEY_HEX={}\nAPI_TOKEN=kf_live_{}",
                B64_URL.encode(app_secret),
                B64_URL.encode(jwt_secret),
                hex::encode(enc_key),
                B64_URL.encode(api_tok),
            );
            app_secret.zeroize();
            jwt_secret.zeroize();
            enc_key.zeroize();
            api_tok.zeroize();
            Ok(GeneratedKey {
                primary_label: "Dotenv Secrets Bundle",
                primary: bundle,
                secondary_label: None,
                secondary: None,
                entropy_bits: 256,
                tip: "Keep dotenv files in .gitignore before your first commit",
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_ssh_ed25519() {
        let out = generate(KeyKind::SshEd25519).unwrap();
        assert!(out.primary.starts_with("ssh-ed25519 "));
        let priv_key = out.secondary.unwrap();
        assert!(priv_key.contains("OPENSSH PRIVATE KEY"));
    }

    #[test]
    fn generates_valid_wireguard_keys() {
        let out = generate(KeyKind::WireGuard).unwrap();
        assert_eq!(out.primary.len(), 44);
        assert!(out.primary.ends_with('='));
        let priv_key = out.secondary.unwrap();
        assert_eq!(priv_key.len(), 44);
        assert_ne!(out.primary, priv_key);
    }

    #[test]
    fn generates_valid_age_identity() {
        let out = generate(KeyKind::Age).unwrap();
        assert!(out.primary.starts_with("age1"));
        assert!(out.secondary.unwrap().starts_with("AGE-SECRET-KEY-1"));
    }

    #[test]
    fn generates_valid_jwt_token_passphrase_and_env() {
        let jwt = generate(KeyKind::JwtHmac).unwrap();
        assert_eq!(jwt.primary.len(), 43);
        assert_eq!(jwt.secondary.unwrap().len(), 64);

        let tok = generate(KeyKind::ApiToken).unwrap();
        assert!(tok.primary.starts_with("kf_live_"));

        let pass = generate(KeyKind::Passphrase).unwrap();
        assert_eq!(pass.primary.split('-').count(), 6);

        let env = generate(KeyKind::EnvBundle).unwrap();
        assert!(env.primary.contains("APP_SECRET_KEY="));
        assert!(env.primary.contains("JWT_SECRET="));
        assert!(env.primary.contains("ENCRYPTION_KEY_HEX="));
        assert!(env.primary.contains("API_TOKEN=kf_live_"));
    }
}
