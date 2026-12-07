use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::error::{AppError, AppResult};

// ─── Password & PIN hashing ─────────────────────────────────────────────────

pub fn hash_password(secret: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(secret.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("password hashing failed: {e}")))
}

pub fn verify_password(secret: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default().verify_password(secret.as_bytes(), &parsed).is_ok(),
        Err(_) => false,
    }
}

/// A PIN is only 4 digits, so it is peppered with the server key in addition to
/// being salted with Argon2id. A leaked database alone cannot brute force it.
pub fn hash_pin(pin: &str, pepper: &[u8; 32]) -> AppResult<String> {
    let mut material = Vec::with_capacity(32 + pin.len());
    material.extend_from_slice(pepper);
    material.extend_from_slice(pin.as_bytes());
    hash_password(&B64.encode(material))
}

pub fn verify_pin(pin: &str, hash: &str, pepper: &[u8; 32]) -> bool {
    let mut material = Vec::with_capacity(32 + pin.len());
    material.extend_from_slice(pepper);
    material.extend_from_slice(pin.as_bytes());
    verify_password(&B64.encode(material), hash)
}

// ─── One-time codes ─────────────────────────────────────────────────────────

pub fn generate_otp() -> String {
    format!("{:06}", rand::thread_rng().gen_range(0..1_000_000u32))
}

/// OTPs are short lived and attempt limited, so a fast keyed digest is the right
/// trade-off versus Argon2 while still keeping plaintext codes out of the DB.
pub fn hash_otp(code: &str, pepper: &[u8; 32]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(pepper);
    hasher.update(b"kovapay-otp:");
    hasher.update(code.trim().as_bytes());
    hex::encode(hasher.finalize())
}

pub fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    a.len() == b.len() && a.ct_eq(b).into()
}

// ─── Secret storage (KovaPay API keys) ──────────────────────────────────────

pub fn seal(plaintext: &str, key: &[u8; 32]) -> AppResult<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("cipher init failed: {e}")))?;
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext.as_bytes())
        .map_err(|_| AppError::Internal(anyhow::anyhow!("secret encryption failed")))?;
    let mut out = Vec::with_capacity(12 + ciphertext.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

pub fn open(sealed: &[u8], key: &[u8; 32]) -> AppResult<String> {
    if sealed.len() < 13 {
        return Err(AppError::Internal(anyhow::anyhow!("sealed secret is malformed")));
    }
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("cipher init failed: {e}")))?;
    let (nonce, ciphertext) = sealed.split_at(12);
    let plaintext = cipher
        .decrypt(Nonce::from_slice(nonce), ciphertext)
        .map_err(|_| AppError::Internal(anyhow::anyhow!("secret decryption failed")))?;
    String::from_utf8(plaintext)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("secret is not utf8: {e}")))
}

// ─── Opaque refresh tokens ──────────────────────────────────────────────────

pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn sha256_hex(value: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    hex::encode(hasher.finalize())
}

// ─── Session / transaction JWTs ─────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// User id (UUID as string).
    pub sub: String,
    /// Session id, so logout revokes outstanding access tokens.
    pub sid: String,
    /// "access" | "txn"
    pub typ: String,
    /// Id used for single-use enforcement of transaction tokens.
    pub jti: String,
    pub exp: i64,
    pub iat: i64,
}

pub fn issue_jwt(
    secret: &[u8],
    user_id: uuid::Uuid,
    session_id: uuid::Uuid,
    typ: &str,
    token_id: uuid::Uuid,
    ttl_secs: i64,
) -> AppResult<String> {
    let now = chrono::Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        sid: session_id.to_string(),
        typ: typ.to_string(),
        jti: token_id.to_string(),
        exp: now + ttl_secs,
        iat: now,
    };
    encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(secret))
        .map_err(|e| AppError::Internal(anyhow::anyhow!("token signing failed: {e}")))
}

pub fn read_jwt(secret: &[u8], token: &str, expected_typ: &str) -> AppResult<Claims> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.leeway = 5;
    let data = decode::<Claims>(token, &DecodingKey::from_secret(secret), &validation)
        .map_err(|_| AppError::Unauthorized("Session expired. Please sign in again."))?;
    if data.claims.typ != expected_typ {
        return Err(AppError::Unauthorized("Invalid token for this action."));
    }
    Ok(data.claims)
}

/// Generates a random 4-digit PIN — used only by tests/seed tooling.
pub fn sample_pin() -> String {
    format!("{:04}", rand::thread_rng().gen_range(0..10_000u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_roundtrip_and_pepper() {
        let pepper = [7u8; 32];
        let hash = hash_pin("1234", &pepper).unwrap();
        assert!(verify_pin("1234", &hash, &pepper));
        assert!(!verify_pin("1243", &hash, &pepper));
        let other = [9u8; 32];
        assert!(!verify_pin("1234", &hash, &other));
    }

    #[test]
    fn secrets_are_sealed_with_nonce() {
        let key = [3u8; 32];
        let a = seal("kk_test_secret", &key).unwrap();
        let b = seal("kk_test_secret", &key).unwrap();
        assert_ne!(a, b, "nonce must make ciphertexts unique");
        assert_eq!(open(&a, &key).unwrap(), "kk_test_secret");
        assert!(open(&a, &[4u8; 32]).is_err());
    }

    #[test]
    fn otp_digest_is_keyed() {
        let a = hash_otp("123456", &[1u8; 32]);
        let b = hash_otp("123456", &[2u8; 32]);
        assert_ne!(a, b);
        assert!(ct_eq(&a, &hash_otp("123456", &[1u8; 32])));
    }
}
