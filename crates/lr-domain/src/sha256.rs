use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// A SHA-256 digest stored as 32 raw bytes.
///
/// The canonical string form is 64 lowercase hexadecimal characters.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sha256([u8; 32]);

impl Sha256 {
    /// Parses a hexadecimal digest. Accepts upper- and lowercase input.
    pub fn from_hex(value: &str) -> Result<Self, DomainError> {
        let bytes = value.as_bytes();
        if bytes.len() != 64 {
            return Err(DomainError::InvalidSha256);
        }

        let mut digest = [0_u8; 32];
        for (index, pair) in bytes.as_chunks::<2>().0.iter().enumerate() {
            let high = hex_value(pair[0]).ok_or(DomainError::InvalidSha256)?;
            let low = hex_value(pair[1]).ok_or(DomainError::InvalidSha256)?;
            digest[index] = (high << 4) | low;
        }
        Ok(Self(digest))
    }

    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Returns the canonical lowercase hexadecimal representation.
    #[must_use]
    pub fn to_hex(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";

        let mut out = String::with_capacity(64);
        for byte in self.0 {
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
        out
    }
}

const fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl fmt::Debug for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sha256({self})")
    }
}

impl FromStr for Sha256 {
    type Err = DomainError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::from_hex(value)
    }
}

impl TryFrom<String> for Sha256 {
    type Error = DomainError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::from_hex(&value)
    }
}

impl From<Sha256> for String {
    fn from(value: Sha256) -> Self {
        value.to_hex()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn parses_and_normalises_hex() {
        let digest = Sha256::from_hex(&ABC.to_uppercase()).expect("valid digest");
        assert_eq!(digest.to_hex(), ABC);
        assert_eq!(digest.to_string(), ABC);
    }

    #[test]
    fn known_empty_digest_round_trips() {
        let digest = Sha256::from_hex(EMPTY).expect("valid digest");
        assert_eq!(digest.to_hex(), EMPTY);
    }

    #[test]
    fn rejects_wrong_length_and_non_hex() {
        assert_eq!(
            Sha256::from_hex("abcd").unwrap_err(),
            DomainError::InvalidSha256
        );
        let invalid = "z".repeat(64);
        assert_eq!(
            Sha256::from_hex(&invalid).unwrap_err(),
            DomainError::InvalidSha256
        );
    }

    #[test]
    fn serde_uses_canonical_hex() {
        let digest = Sha256::from_hex(ABC).expect("valid digest");
        let json = serde_json::to_string(&digest).expect("serialise");
        assert_eq!(json, format!("\"{ABC}\""));
        let parsed: Sha256 = serde_json::from_str(&json).expect("deserialise");
        assert_eq!(parsed, digest);
    }
}
