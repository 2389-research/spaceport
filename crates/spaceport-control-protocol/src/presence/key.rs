//! The one Ed25519 keypair an instance signs its presence records with, and
//! the private bytes it is kept as.
use super::{Error, INSTANCE_BYTES, InstanceKey, SIGNATURE_BYTES};
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};

/// An instance's signing key. It is deliberately not `Debug` and not `Clone`:
/// the private half reaches nothing but [`SigningKey::private_bytes`], which a
/// caller writes to a file only its user can read.
pub struct SigningKey {
    key: Ed25519KeyPair,
}

impl SigningKey {
    /// A fresh keypair from the operating system's randomness. An instance
    /// makes one on its first publish and keeps it, so its peers keep
    /// accepting one key.
    pub fn generate() -> Result<Self, Error> {
        let key = Ed25519KeyPair::generate().map_err(|source| Error::Crypto { source })?;
        Ok(Self { key })
    }

    /// Reads back the private bytes a previous [`Self::private_bytes`] wrote,
    /// so an instance keeps one identity across launches.
    pub fn from_private_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let key =
            Ed25519KeyPair::from_pkcs8(bytes).map_err(|source| Error::PrivateKey { source })?;
        Ok(Self { key })
    }

    /// The private half as a PKCS#8 document: this instance's identity. Never
    /// a log, a record or a command line.
    pub fn private_bytes(&self) -> Result<Vec<u8>, Error> {
        self.key
            .to_pkcs8()
            .map(|document| document.as_ref().to_vec())
            .map_err(|source| Error::Crypto { source })
    }

    /// The public half: the instance every record this key signs carries.
    pub fn instance(&self) -> InstanceKey {
        let mut bytes = [0; INSTANCE_BYTES];
        // The system's Ed25519 public half is always `INSTANCE_BYTES` long.
        bytes.copy_from_slice(self.key.public_key().as_ref());
        InstanceKey::from_bytes(bytes)
    }

    pub(super) fn sign(&self, body: &[u8]) -> Result<[u8; SIGNATURE_BYTES], Error> {
        let signature = self
            .key
            .try_sign(body)
            .map_err(|source| Error::Crypto { source })?;
        let mut bytes = [0; SIGNATURE_BYTES];
        bytes.copy_from_slice(signature.as_ref());
        Ok(bytes)
    }
}
