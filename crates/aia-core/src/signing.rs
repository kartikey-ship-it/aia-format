use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// An Ed25519 signing key pair for document signing
pub struct KeyPair {
    pub signing_key: SigningKey,
}

/// A signature attached to an AIA document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiaSignature {
    /// Ed25519 public key (32 bytes, hex-encoded)
    pub public_key: String,
    /// Ed25519 signature (64 bytes, hex-encoded)
    pub signature: String,
    /// SHA-256 hash of the signed content
    pub content_hash: String,
    /// Timestamp of signing
    pub signed_at: u64,
    /// Signer identity (name, org, agent ID, etc.)
    pub signer_id: String,
}

impl KeyPair {
    /// Generate a new random key pair
    pub fn generate() -> Self {
        let signing_key = SigningKey::generate(&mut OsRng);
        Self { signing_key }
    }

    /// Load a key pair from raw bytes (32-byte seed)
    pub fn from_bytes(secret: &[u8; 32]) -> Self {
        let signing_key = SigningKey::from_bytes(secret);
        Self { signing_key }
    }

    /// Export the secret key as hex
    pub fn secret_hex(&self) -> String {
        hex::encode(self.signing_key.to_bytes())
    }

    /// Export the public key as hex
    pub fn public_hex(&self) -> String {
        hex::encode(self.signing_key.verifying_key().to_bytes())
    }

    /// Sign data and return an AiaSignature
    pub fn sign(&self, data: &[u8], signer_id: &str) -> AiaSignature {
        let content_hash = hash_hex(data);
        let signature = self.signing_key.sign(data);

        AiaSignature {
            public_key: self.public_hex(),
            signature: hex::encode(signature.to_bytes()),
            content_hash,
            signed_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            signer_id: signer_id.to_string(),
        }
    }
}

/// Verify an AiaSignature against data
pub fn verify(data: &[u8], sig: &AiaSignature) -> Result<(), SigningError> {
    // 1. Check content hash matches
    let actual_hash = hash_hex(data);
    if actual_hash != sig.content_hash {
        return Err(SigningError::ContentModified {
            expected: sig.content_hash.clone(),
            actual: actual_hash,
        });
    }

    // 2. Parse public key
    let pk_bytes = hex::decode(&sig.public_key).map_err(|_| SigningError::InvalidPublicKey)?;
    if pk_bytes.len() != 32 {
        return Err(SigningError::InvalidPublicKey);
    }
    let mut pk_arr = [0u8; 32];
    pk_arr.copy_from_slice(&pk_bytes);
    let verifying_key =
        VerifyingKey::from_bytes(&pk_arr).map_err(|_| SigningError::InvalidPublicKey)?;

    // 3. Parse signature
    let sig_bytes = hex::decode(&sig.signature).map_err(|_| SigningError::InvalidSignature)?;
    if sig_bytes.len() != 64 {
        return Err(SigningError::InvalidSignature);
    }
    let mut sig_arr = [0u8; 64];
    sig_arr.copy_from_slice(&sig_bytes);
    let signature = Signature::from_bytes(&sig_arr);

    // 4. Verify
    verifying_key
        .verify(data, &signature)
        .map_err(|_| SigningError::VerificationFailed)?;

    Ok(())
}

/// Compute SHA-256 hash as hex string
pub fn hash_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

/// Compute raw SHA-256 hash
pub fn hash(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&result);
    out
}

#[derive(Debug, thiserror::Error)]
pub enum SigningError {
    #[error("Content has been modified (expected hash {expected}, got {actual})")]
    ContentModified { expected: String, actual: String },

    #[error("Invalid public key")]
    InvalidPublicKey,

    #[error("Invalid signature")]
    InvalidSignature,

    #[error("Signature verification failed")]
    VerificationFailed,

    #[error("No signature found in document")]
    NoSignature,
}
