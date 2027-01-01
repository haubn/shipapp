use anyhow::{Context, Result, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::pbkdf2::{PBKDF2_HMAC_SHA256, derive};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::atomic::{Ordering, compiler_fence};

pub const VAULT_FORMAT_V1: &str = "shipapp-vault-v1";
pub const VAULT_CIPHER: &str = "AES-256-GCM";
pub const VAULT_KDF: &str = "PBKDF2-HMAC-SHA256";
pub const DEFAULT_PBKDF2_ITERATIONS: u32 = 210_000;
pub const MIN_PBKDF2_ITERATIONS: u32 = 100_000;
pub const MAX_PBKDF2_ITERATIONS: u32 = 2_000_000;
pub const ENCRYPTED_FILE_EXT: &str = ".shipapp.enc";

const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;
const TAG_LEN: usize = 16;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipAppEncryptedEnvelope {
    pub format: String,
    pub cipher: String,
    pub kdf: String,
    pub iterations: u32,
    pub salt_b64: String,
    pub nonce_b64: String,
    pub ciphertext_b64: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassphraseStrength {
    Empty,
    Weak,
    Medium,
    Strong,
}

impl PassphraseStrength {
    pub fn label_en(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::Weak => "Weak",
            Self::Medium => "Medium",
            Self::Strong => "Strong",
        }
    }

    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Empty => "Chưa nhập",
            Self::Weak => "Yếu",
            Self::Medium => "Trung bình",
            Self::Strong => "Mạnh",
        }
    }
}

pub fn evaluate_passphrase_strength(passphrase: &str) -> PassphraseStrength {
    if passphrase.is_empty() {
        return PassphraseStrength::Empty;
    }
    let len = passphrase.chars().count();
    let has_lower = passphrase.chars().any(|c| c.is_ascii_lowercase());
    let has_upper = passphrase.chars().any(|c| c.is_ascii_uppercase());
    let has_digit = passphrase.chars().any(|c| c.is_ascii_digit());
    let has_symbol = passphrase.chars().any(|c| !c.is_ascii_alphanumeric());
    let classes = [has_lower, has_upper, has_digit, has_symbol]
        .into_iter()
        .filter(|&b| b)
        .count();

    if len < 8 || classes <= 1 {
        PassphraseStrength::Weak
    } else if len >= 12 && classes >= 3 {
        PassphraseStrength::Strong
    } else {
        PassphraseStrength::Medium
    }
}

/// Overwrites a sensitive byte buffer with zeroes using volatile writes to resist dead-store elimination.
pub fn zeroize_bytes(buf: &mut [u8]) {
    for byte in buf.iter_mut() {
        // Safety: `byte` is a valid, aligned mutable reference to initialized memory within `buf`.
        unsafe {
            std::ptr::write_volatile(byte, 0u8);
        }
    }
    compiler_fence(Ordering::SeqCst);
}

/// Overwrites a sensitive UTF-8 String's backing buffer with zeroes and clears it.
pub fn zeroize_string(s: &mut String) {
    // Safety: writing 0x00 bytes is valid UTF-8, and `s.clear()` immediately sets len = 0.
    unsafe {
        zeroize_bytes(s.as_bytes_mut());
    }
    s.clear();
}

/// Atomically writes secret bytes to `path` with owner-only permissions (`0600` on Unix).
pub fn write_secret_file(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && !parent.exists()
    {
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(parent)
                .with_context(|| format!("Failed to create secret dir {}", parent.display()))?;
        }
        #[cfg(not(unix))]
        {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create secret dir {}", parent.display()))?;
        }
    }

    let rng = SystemRandom::new();
    let mut rand_suffix = [0u8; 6];
    rng.fill(&mut rand_suffix)
        .map_err(|_| anyhow::anyhow!("Failed to generate CSPRNG suffix for temp secret file"))?;
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("secret");
    let tmp_name = format!(
        ".{file_name}.tmp.{}.{}",
        std::process::id(),
        hex::encode(rand_suffix)
    );
    let tmp_path = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.join(tmp_name),
        _ => std::path::PathBuf::from(tmp_name),
    };

    let write_res = (|| -> Result<()> {
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts
            .open(&tmp_path)
            .with_context(|| format!("Failed to create temp secret file {}", tmp_path.display()))?;
        file.write_all(bytes)
            .with_context(|| format!("Failed to write temp secret file {}", tmp_path.display()))?;
        file.sync_all()
            .with_context(|| format!("Failed to sync temp secret file {}", tmp_path.display()))?;
        drop(file);
        fs::rename(&tmp_path, path)
            .with_context(|| format!("Failed to finalize secret file {}", path.display()))?;
        Ok(())
    })();

    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    write_res
}

fn build_aad(iterations: u32, salt: &[u8]) -> Vec<u8> {
    let mut aad = Vec::with_capacity(
        VAULT_FORMAT_V1.len() + VAULT_CIPHER.len() + VAULT_KDF.len() + 3 + 4 + salt.len(),
    );
    aad.extend_from_slice(VAULT_FORMAT_V1.as_bytes());
    aad.push(b'|');
    aad.extend_from_slice(VAULT_CIPHER.as_bytes());
    aad.push(b'|');
    aad.extend_from_slice(VAULT_KDF.as_bytes());
    aad.push(b'|');
    aad.extend_from_slice(&iterations.to_be_bytes());
    aad.extend_from_slice(salt);
    aad
}

fn derive_key(passphrase: &str, salt: &[u8], iterations: u32) -> Result<[u8; KEY_LEN]> {
    let iter_nz = NonZeroU32::new(iterations)
        .ok_or_else(|| anyhow::anyhow!("Invalid PBKDF2 iteration count: 0"))?;
    let mut key = [0u8; KEY_LEN];
    derive(
        PBKDF2_HMAC_SHA256,
        iter_nz,
        salt,
        passphrase.as_bytes(),
        &mut key,
    );
    Ok(key)
}

/// Encrypts `plaintext` with AES-256-GCM using a key derived via PBKDF2-HMAC-SHA256 (210k rounds).
pub fn encrypt_bytes(plaintext: &[u8], passphrase: &str) -> Result<ShipAppEncryptedEnvelope> {
    if passphrase.is_empty() {
        bail!("Master passphrase must not be empty.");
    }
    let rng = SystemRandom::new();
    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rng.fill(&mut salt)
        .map_err(|_| anyhow::anyhow!("Failed to generate CSPRNG salt"))?;
    rng.fill(&mut nonce_bytes)
        .map_err(|_| anyhow::anyhow!("Failed to generate CSPRNG nonce"))?;

    let iterations = DEFAULT_PBKDF2_ITERATIONS;
    let mut key_bytes = derive_key(passphrase, &salt, iterations)?;
    let unbound = UnboundKey::new(&AES_256_GCM, &key_bytes)
        .map_err(|_| anyhow::anyhow!("Failed to initialize AES-256-GCM key"));
    zeroize_bytes(&mut key_bytes);
    let sealing_key = LessSafeKey::new(unbound?);

    let aad_bytes = build_aad(iterations, &salt);
    let mut in_out = plaintext.to_vec();
    sealing_key
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce_bytes),
            Aad::from(aad_bytes.as_slice()),
            &mut in_out,
        )
        .map_err(|_| anyhow::anyhow!("AES-256-GCM encryption failed"))?;

    Ok(ShipAppEncryptedEnvelope {
        format: VAULT_FORMAT_V1.to_string(),
        cipher: VAULT_CIPHER.to_string(),
        kdf: VAULT_KDF.to_string(),
        iterations,
        salt_b64: STANDARD.encode(salt),
        nonce_b64: STANDARD.encode(nonce_bytes),
        ciphertext_b64: STANDARD.encode(in_out),
    })
}

/// Decrypts an authenticated `ShipAppEncryptedEnvelope`, verifying format, KDF bounds, and AAD.
pub fn decrypt_bytes(envelope: &ShipAppEncryptedEnvelope, passphrase: &str) -> Result<Vec<u8>> {
    if passphrase.is_empty() {
        bail!("Master passphrase must not be empty.");
    }
    if envelope.format != VAULT_FORMAT_V1 {
        bail!("Unsupported vault format: {}", envelope.format);
    }
    if envelope.cipher != VAULT_CIPHER {
        bail!("Unsupported vault cipher: {}", envelope.cipher);
    }
    if envelope.kdf != VAULT_KDF {
        bail!("Unsupported vault KDF: {}", envelope.kdf);
    }
    if envelope.iterations < MIN_PBKDF2_ITERATIONS || envelope.iterations > MAX_PBKDF2_ITERATIONS {
        bail!(
            "Refusing vault with unsafe PBKDF2 iteration count ({}) — expected {}..={}",
            envelope.iterations,
            MIN_PBKDF2_ITERATIONS,
            MAX_PBKDF2_ITERATIONS
        );
    }

    let salt = STANDARD
        .decode(envelope.salt_b64.trim())
        .context("Invalid vault salt encoding")?;
    if salt.len() != SALT_LEN {
        bail!("Invalid vault salt length ({})", salt.len());
    }
    let nonce_vec = STANDARD
        .decode(envelope.nonce_b64.trim())
        .context("Invalid vault nonce encoding")?;
    let nonce_bytes: [u8; NONCE_LEN] = nonce_vec
        .try_into()
        .map_err(|_| anyhow::anyhow!("Invalid vault nonce length"))?;
    let mut ciphertext = STANDARD
        .decode(envelope.ciphertext_b64.trim())
        .context("Invalid vault ciphertext encoding")?;
    if ciphertext.len() < TAG_LEN {
        bail!("Vault ciphertext is truncated");
    }

    let mut key_bytes = derive_key(passphrase, &salt, envelope.iterations)?;
    let unbound = UnboundKey::new(&AES_256_GCM, &key_bytes)
        .map_err(|_| anyhow::anyhow!("Failed to initialize AES-256-GCM key"));
    zeroize_bytes(&mut key_bytes);
    let opening_key = LessSafeKey::new(unbound?);

    let aad_bytes = build_aad(envelope.iterations, &salt);
    let plaintext_slice = opening_key
        .open_in_place(
            Nonce::assume_unique_for_key(nonce_bytes),
            Aad::from(aad_bytes.as_slice()),
            &mut ciphertext,
        )
        .map_err(|_| {
            anyhow::anyhow!(
                "Failed to decrypt vault/file: incorrect passphrase or corrupted/tampered data"
            )
        })?;
    let plaintext_len = plaintext_slice.len();
    let out = ciphertext[..plaintext_len].to_vec();
    zeroize_bytes(&mut ciphertext);
    Ok(out)
}

/// Fast check determining whether raw bytes contain a `shipapp-vault-v1` encrypted envelope.
pub fn is_encrypted_envelope_bytes(bytes: &[u8]) -> bool {
    let trimmed = match std::str::from_utf8(bytes) {
        Ok(s) => s.trim_start(),
        Err(_) => return false,
    };
    if !trimmed.starts_with('{') {
        return false;
    }
    serde_json::from_str::<ShipAppEncryptedEnvelope>(trimmed)
        .is_ok_and(|env| env.format == VAULT_FORMAT_V1)
}

pub fn encrypt_to_json_bytes(plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>> {
    let envelope = encrypt_bytes(plaintext, passphrase)?;
    serde_json::to_vec_pretty(&envelope).context("Failed to serialize encrypted envelope JSON")
}

pub fn decrypt_from_json_bytes(envelope_bytes: &[u8], passphrase: &str) -> Result<Vec<u8>> {
    let envelope: ShipAppEncryptedEnvelope = serde_json::from_slice(envelope_bytes)
        .context("File is not a valid ShipApp encrypted envelope JSON")?;
    decrypt_bytes(&envelope, passphrase)
}

/// Encrypts `src` into `dst` using AES-256-GCM (`0600` atomic write) and scrubs the plaintext buffer.
pub fn encrypt_file(src: &Path, dst: &Path, passphrase: &str) -> Result<()> {
    let mut plaintext = fs::read(src)
        .with_context(|| format!("Failed to read source file {}", src.display()))?;
    let enc_res = encrypt_to_json_bytes(&plaintext, passphrase);
    zeroize_bytes(&mut plaintext);
    let enc_bytes = enc_res?;
    write_secret_file(dst, &enc_bytes)
}

/// Decrypts an encrypted `.shipapp.enc` file `src` to `dst` (`0600` atomic write) and scrubs plaintext.
pub fn decrypt_file(src: &Path, dst: &Path, passphrase: &str) -> Result<()> {
    let enc_bytes = fs::read(src)
        .with_context(|| format!("Failed to read encrypted file {}", src.display()))?;
    let mut plaintext = decrypt_from_json_bytes(&enc_bytes, passphrase)?;
    let write_res = write_secret_file(dst, &plaintext);
    zeroize_bytes(&mut plaintext);
    write_res
}

/// Reads a UTF-8 credential file that may be plaintext or a `shipapp-vault-v1` encrypted envelope.
pub fn read_maybe_encrypted_utf8(
    path: &Path,
    passphrase: Option<&str>,
    label: &str,
) -> Result<String> {
    let bytes = fs::read(path)
        .with_context(|| format!("Failed to read {label} file at {}", path.display()))?;
    if is_encrypted_envelope_bytes(&bytes) {
        let pass = passphrase.filter(|s| !s.is_empty()).ok_or_else(|| {
            anyhow::anyhow!(
                "{label} file at {} is encrypted ({VAULT_FORMAT_V1}). Set SHIPAPP_VAULT_PASSPHRASE (or unlock the Vault in ShipApp Studio → MCP) to decrypt it in memory.",
                path.display()
            )
        })?;
        let mut decrypted = decrypt_from_json_bytes(&bytes, pass)?;
        let text_res = std::str::from_utf8(&decrypted)
            .map(str::to_string)
            .with_context(|| format!("Decrypted {label} file is not valid UTF-8"));
        zeroize_bytes(&mut decrypted);
        text_res
    } else {
        String::from_utf8(bytes)
            .with_context(|| format!("{label} file at {} is not valid UTF-8", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("shipapp_vault_test_{name}_{nanos}"))
    }

    #[test]
    fn aes_256_gcm_roundtrip_uniqueness_and_tamper_checks() {
        let secret = b"{\"private_key\":\"SUPER-SECRET-RSA-KEY\"}";
        let pass = "Correct!HorseBattery2027";

        let e1 = encrypt_bytes(secret, pass).unwrap();
        let e2 = encrypt_bytes(secret, pass).unwrap();
        assert_eq!(e1.format, VAULT_FORMAT_V1);
        assert_eq!(e1.cipher, VAULT_CIPHER);
        assert_eq!(e1.kdf, VAULT_KDF);
        assert_eq!(e1.iterations, DEFAULT_PBKDF2_ITERATIONS);
        assert_ne!(e1.salt_b64, e2.salt_b64, "salt must be unique per encryption");
        assert_ne!(e1.nonce_b64, e2.nonce_b64, "nonce must be unique per encryption");

        let env_json = serde_json::to_vec(&e1).unwrap();
        assert!(is_encrypted_envelope_bytes(&env_json));
        assert!(!String::from_utf8_lossy(&env_json).contains("SUPER-SECRET-RSA-KEY"));

        let dec = decrypt_bytes(&e1, pass).unwrap();
        assert_eq!(dec, secret);

        // Wrong passphrase
        assert!(decrypt_bytes(&e1, "WrongPassphrase!123").is_err());

        // Tampered ciphertext
        let mut tampered_ct = e1.clone();
        let mut ct = STANDARD.decode(&tampered_ct.ciphertext_b64).unwrap();
        ct[0] ^= 0xFF;
        tampered_ct.ciphertext_b64 = STANDARD.encode(ct);
        assert!(decrypt_bytes(&tampered_ct, pass).is_err());

        // Tampered AAD (iterations header)
        let mut tampered_iter = e1.clone();
        tampered_iter.iterations = DEFAULT_PBKDF2_ITERATIONS + 1;
        assert!(decrypt_bytes(&tampered_iter, pass).is_err());

        // Downgrade rejection
        let mut downgraded = e1;
        downgraded.iterations = 50_000;
        assert!(decrypt_bytes(&downgraded, pass).is_err());
    }

    #[test]
    fn file_encrypt_decrypt_atomic_0600_and_strength_meter() {
        assert_eq!(evaluate_passphrase_strength(""), PassphraseStrength::Empty);
        assert_eq!(evaluate_passphrase_strength("abc"), PassphraseStrength::Weak);
        assert_eq!(evaluate_passphrase_strength("123456789012"), PassphraseStrength::Weak);
        assert_eq!(evaluate_passphrase_strength("Abcd1234"), PassphraseStrength::Medium);
        assert_eq!(
            evaluate_passphrase_strength("Strong!Pass2027"),
            PassphraseStrength::Strong
        );

        let dir = temp_path("file_rt");
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("secret.p8");
        let enc = dir.join("secret.p8.shipapp.enc");
        let dec = dir.join("secret_dec.p8");
        fs::write(&src, "-----BEGIN PRIVATE KEY-----\nTEST\n-----END PRIVATE KEY-----\n").unwrap();

        let pass = "Vault!Master2027";
        encrypt_file(&src, &enc, pass).unwrap();
        let enc_raw = fs::read_to_string(&enc).unwrap();
        assert!(!enc_raw.contains("BEGIN PRIVATE KEY"));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&enc).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        // Transparent read fails without passphrase, succeeds with passphrase
        assert!(read_maybe_encrypted_utf8(&enc, None, "test key").is_err());
        let in_mem = read_maybe_encrypted_utf8(&enc, Some(pass), "test key").unwrap();
        assert!(in_mem.contains("BEGIN PRIVATE KEY"));

        decrypt_file(&enc, &dec, pass).unwrap();
        assert_eq!(fs::read_to_string(&dec).unwrap(), in_mem);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&dec).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn zeroize_helpers_wipe_buffers() {
        let mut buf = vec![0xAAu8; 32];
        zeroize_bytes(&mut buf);
        assert!(buf.iter().all(|&b| b == 0));

        let mut s = String::from("super-secret-passphrase");
        zeroize_string(&mut s);
        assert!(s.is_empty());
    }
}
