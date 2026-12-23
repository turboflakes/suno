use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keys {
    pub grandpa_bytes: [u8; 32],
    pub babe_bytes: [u8; 32],
    pub para_validator_bytes: [u8; 32],
    pub para_assignment_bytes: [u8; 32],
    pub authority_discovery_bytes: [u8; 32],
    #[serde(
        serialize_with = "serialize_beefy_bytes",
        deserialize_with = "deserialize_beefy_bytes"
    )]
    pub beefy_bytes: [u8; 33],
}

fn serialize_beefy_bytes<S>(bytes: &[u8; 33], serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_bytes(bytes)
}

fn deserialize_beefy_bytes<'de, D>(deserializer: D) -> Result<[u8; 33], D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;
    let bytes: Vec<u8> = serde::Deserialize::deserialize(deserializer)?;
    bytes
        .try_into()
        .map_err(|v: Vec<u8>| D::Error::custom(format!("expected 33 bytes, got {}", v.len())))
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            grandpa_bytes: [0u8; 32],
            babe_bytes: [0u8; 32],
            para_validator_bytes: [0u8; 32],
            para_assignment_bytes: [0u8; 32],
            authority_discovery_bytes: [0u8; 32],
            beefy_bytes: [0u8; 33],
        }
    }
}

impl std::fmt::Display for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "0x{}{}{}{}{}{}",
            hex::encode(self.grandpa_bytes),
            hex::encode(self.babe_bytes),
            hex::encode(self.para_validator_bytes),
            hex::encode(self.para_assignment_bytes),
            hex::encode(self.authority_discovery_bytes),
            hex::encode(self.beefy_bytes),
        )
    }
}

#[derive(thiserror::Error, Debug)]
pub enum KeysError {
    #[error("Keys not set")]
    NotSet,
    #[error("No hex provided")]
    MissingHex,
    #[error("Invalid hex string: {0}")]
    InvalidHex(#[from] hex::FromHexError),
    #[error("Invalid hex length: expected 193 bytes, got {0}")]
    InvalidHexLength(usize),
    #[error("Invalid hex length: expected 32 or 64 bytes, got {0}")]
    InvalidCollatorHexLength(usize),
    #[error("This chain requires aura and authority discovery keys (64 bytes)")]
    MissingAuthorityDiscovery,
    #[error("This chain only takes the aura key (32 bytes)")]
    UnexpectedAuthorityDiscovery,
    #[error("Other error: {0}")]
    Other(String),
}

impl FromStr for Keys {
    type Err = KeysError;
    fn from_str(keys: &str) -> Result<Self, Self::Err> {
        if keys.is_empty() {
            return Err(KeysError::MissingHex);
        }
        // Strip "0x" prefix if present
        let hex_str = keys.trim_start_matches("0x");

        // Decode hex to bytes
        let bytes = hex::decode(hex_str).map_err(KeysError::InvalidHex)?;

        // Parse keys from bytes
        let keys = parse_keys_from_bytes(&bytes)?;

        Ok(keys)
    }
}

impl Keys {
    pub fn new(
        grandpa_bytes: [u8; 32],
        babe_bytes: [u8; 32],
        para_validator_bytes: [u8; 32],
        para_assignment_bytes: [u8; 32],
        authority_discovery_bytes: [u8; 32],
        beefy_bytes: [u8; 33],
    ) -> Self {
        Self {
            grandpa_bytes,
            babe_bytes,
            para_validator_bytes,
            para_assignment_bytes,
            authority_discovery_bytes,
            beefy_bytes,
        }
    }

    pub fn to_compact_string(&self, size: usize) -> String {
        let keys = self.to_string();
        format!("[{}..]", &keys[..size])
    }

    pub fn into_bytes(&self) -> Vec<u8> {
        [
            self.grandpa_bytes.as_slice(),
            self.babe_bytes.as_slice(),
            self.para_validator_bytes.as_slice(),
            self.para_assignment_bytes.as_slice(),
            self.authority_discovery_bytes.as_slice(),
            self.beefy_bytes.as_slice(),
        ]
        .concat()
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeysError> {
        let keys = parse_keys_from_bytes(bytes)?;

        Ok(keys)
    }
}

/// A collator's session keys: the Aura key and, on runtimes that require it, the
/// authority discovery key. As opposed to a validator's 193-byte relay-chain bundle
/// in [`Keys`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollatorSessionKeys {
    pub aura: [u8; 32],
    pub authority_discovery: Option<[u8; 32]>,
}

impl CollatorSessionKeys {
    pub fn new(aura: [u8; 32], authority_discovery: Option<[u8; 32]>) -> Self {
        Self {
            aura,
            authority_discovery,
        }
    }

    /// The Aura key, for runtimes whose session keys are Aura only.
    pub fn aura_only(&self) -> Result<[u8; 32], KeysError> {
        match self.authority_discovery {
            None => Ok(self.aura),
            Some(_) => Err(KeysError::UnexpectedAuthorityDiscovery),
        }
    }

    /// The Aura and authority discovery keys, for runtimes that require both.
    pub fn aura_and_authority_discovery(&self) -> Result<([u8; 32], [u8; 32]), KeysError> {
        let authority_discovery = self
            .authority_discovery
            .ok_or(KeysError::MissingAuthorityDiscovery)?;

        Ok((self.aura, authority_discovery))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = self.aura.to_vec();
        if let Some(authority_discovery) = self.authority_discovery {
            bytes.extend_from_slice(&authority_discovery);
        }
        bytes
    }

    /// Parses 32 bytes (Aura) or 64 bytes (Aura followed by authority discovery).
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeysError> {
        let invalid_length = || KeysError::InvalidCollatorHexLength(bytes.len());

        let (aura, rest) = bytes.split_first_chunk::<32>().ok_or_else(invalid_length)?;
        let authority_discovery = match rest.len() {
            0 => None,
            _ => Some(rest.try_into().map_err(|_| invalid_length())?),
        };

        Ok(Self::new(*aura, authority_discovery))
    }
}

impl std::fmt::Display for CollatorSessionKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{}", hex::encode(self.to_bytes()))
    }
}

impl FromStr for CollatorSessionKeys {
    type Err = KeysError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.is_empty() {
            return Err(KeysError::MissingHex);
        }

        let hex_str = input.trim_start_matches("0x");
        let bytes = hex::decode(hex_str).map_err(KeysError::InvalidHex)?;

        Self::from_bytes(&bytes)
    }
}

fn parse_keys_from_bytes(bytes: &[u8]) -> Result<Keys, KeysError> {
    // Validate length: 32+32+32+32+32+33 = 193 bytes
    if bytes.len() != 193 {
        return Err(KeysError::InvalidHexLength(bytes.len()));
    }

    // Parse each key from the concatenated bytes
    let mut offset = 0;

    // Grandpa (32 bytes)
    let mut grandpa_bytes = [0u8; 32];
    grandpa_bytes.copy_from_slice(&bytes[offset..offset + 32]);
    offset += 32;

    // Babe (32 bytes)
    let mut babe_bytes = [0u8; 32];
    babe_bytes.copy_from_slice(&bytes[offset..offset + 32]);
    offset += 32;

    // Para Validator (32 bytes)
    let mut para_validator_bytes = [0u8; 32];
    para_validator_bytes.copy_from_slice(&bytes[offset..offset + 32]);
    offset += 32;

    // Para Assignment (32 bytes)
    let mut para_assignment_bytes = [0u8; 32];
    para_assignment_bytes.copy_from_slice(&bytes[offset..offset + 32]);
    offset += 32;

    // Authority Discovery (32 bytes)
    let mut authority_discovery_bytes = [0u8; 32];
    authority_discovery_bytes.copy_from_slice(&bytes[offset..offset + 32]);
    offset += 32;

    // Beefy (33 bytes - ECDSA public key)
    let mut beefy_bytes = [0u8; 33];
    beefy_bytes.copy_from_slice(&bytes[offset..offset + 33]);

    Ok(Keys {
        grandpa_bytes,
        babe_bytes,
        para_validator_bytes,
        para_assignment_bytes,
        authority_discovery_bytes,
        beefy_bytes,
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proof(Vec<u8>);

impl Proof {
    pub fn new(data: Vec<u8>) -> Self {
        Proof(data)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

impl std::fmt::Display for Proof {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{}", hex::encode(self.as_bytes()),)
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ProofError {
    #[error("No hex provided")]
    MissingHex,
    #[error("Invalid hex string: {0}")]
    InvalidHex(#[from] hex::FromHexError),
    #[error("Other error: {0}")]
    Other(String),
}

impl FromStr for Proof {
    type Err = ProofError;
    fn from_str(keys: &str) -> Result<Self, Self::Err> {
        if keys.is_empty() {
            return Err(ProofError::MissingHex);
        }
        // Strip "0x" prefix if present
        let hex_str = keys.trim_start_matches("0x");

        // Decode hex to bytes
        let bytes = hex::decode(hex_str).map_err(ProofError::InvalidHex)?;

        Ok(Self(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_SESSION_KEYS: &str = "0xe107640186c4cd86fe87b791c577207c5da12792485dec2fb266956094f059a36402031bfc45d8d60828e74bff23aa289616fb628cdc05c74f904de0754ba943128595e6edeaf17d3c0b30bad6ea7198f8ac524f710b9e17e71e72f0529a9c011e1b9724dfd5d2bd54dea69cb2ced1728e590f3e9a5860f9b2181c81884e88083276f1653b8b1db8491928f63bb41091bb33e1a93d2d8d9a0d86e7e034e23741035f56c8a251e0189bf636daace9671ebb6562976f054cd2252114f3e2b3cbc28e";

    #[test]
    fn test_keys_from_str_valid_with_0x_prefix() {
        let result = Keys::from_str(VALID_SESSION_KEYS);
        assert!(
            result.is_ok(),
            "Should parse valid session keys with 0x prefix"
        );

        let keys = result.unwrap();

        // Verify lengths
        assert_eq!(keys.grandpa_bytes.len(), 32);
        assert_eq!(keys.babe_bytes.len(), 32);
        assert_eq!(keys.para_validator_bytes.len(), 32);
        assert_eq!(keys.para_assignment_bytes.len(), 32);
        assert_eq!(keys.authority_discovery_bytes.len(), 32);
        assert_eq!(keys.beefy_bytes.len(), 33);

        // Verify first key (grandpa)
        let expected_grandpa =
            hex::decode("e107640186c4cd86fe87b791c577207c5da12792485dec2fb266956094f059a3")
                .unwrap();
        assert_eq!(keys.grandpa_bytes, expected_grandpa.as_slice());
    }

    #[test]
    fn test_keys_from_str_valid_without_0x_prefix() {
        let keys_without_prefix = VALID_SESSION_KEYS.trim_start_matches("0x");
        let result = Keys::from_str(keys_without_prefix);
        assert!(
            result.is_ok(),
            "Should parse valid session keys without 0x prefix"
        );
    }

    #[test]
    fn test_keys_from_str_all_keys_parsed_correctly() {
        let keys = Keys::from_str(VALID_SESSION_KEYS).unwrap();

        // Expected values for each key
        let expected_grandpa = "e107640186c4cd86fe87b791c577207c5da12792485dec2fb266956094f059a3";
        let expected_babe = "6402031bfc45d8d60828e74bff23aa289616fb628cdc05c74f904de0754ba943";
        let expected_para_validator =
            "128595e6edeaf17d3c0b30bad6ea7198f8ac524f710b9e17e71e72f0529a9c01";
        let expected_para_assignment =
            "1e1b9724dfd5d2bd54dea69cb2ced1728e590f3e9a5860f9b2181c81884e8808";
        let expected_authority_discovery =
            "3276f1653b8b1db8491928f63bb41091bb33e1a93d2d8d9a0d86e7e034e23741";
        let expected_beefy = "035f56c8a251e0189bf636daace9671ebb6562976f054cd2252114f3e2b3cbc28e";

        assert_eq!(hex::encode(keys.grandpa_bytes), expected_grandpa);
        assert_eq!(hex::encode(keys.babe_bytes), expected_babe);
        assert_eq!(
            hex::encode(keys.para_validator_bytes),
            expected_para_validator
        );
        assert_eq!(
            hex::encode(keys.para_assignment_bytes),
            expected_para_assignment
        );
        assert_eq!(
            hex::encode(keys.authority_discovery_bytes),
            expected_authority_discovery
        );
        assert_eq!(hex::encode(keys.beefy_bytes), expected_beefy);
    }

    #[test]
    fn test_keys_from_str_invalid_hex() {
        let invalid_hex = "0xZZZZ640186c4cd86fe87b791c577207c5da12792485dec2fb266956094f059a36402031bfc45d8d60828e74bff23aa289616fb628cdc05c74f904de0754ba943128595e6edeaf17d3c0b30bad6ea7198f8ac524f710b9e17e71e72f0529a9c011e1b9724dfd5d2bd54dea69cb2ced1728e590f3e9a5860f9b2181c81884e88083276f1653b8b1db8491928f63bb41091bb33e1a93d2d8d9a0d86e7e034e23741035f56c8a251e0189bf636daace9671ebb6562976f054cd2252114f3e2b3cbc28e";

        let result = Keys::from_str(invalid_hex);
        assert!(result.is_err(), "Should fail with invalid hex characters");

        match result.unwrap_err() {
            KeysError::InvalidHex(_) => {}
            _ => panic!("Expected InvalidHex error"),
        }
    }

    #[test]
    fn test_keys_from_str_too_short() {
        // Only 192 bytes instead of 193
        let too_short = "0xe107640186c4cd86fe87b791c577207c5da12792485dec2fb266956094f059a36402031bfc45d8d60828e74bff23aa289616fb628cdc05c74f904de0754ba943128595e6edeaf17d3c0b30bad6ea7198f8ac524f710b9e17e71e72f0529a9c011e1b9724dfd5d2bd54dea69cb2ced1728e590f3e9a5860f9b2181c81884e88083276f1653b8b1db8491928f63bb41091bb33e1a93d2d8d9a0d86e7e034e23741035f56c8a251e0189bf636daace9671ebb6562976f054cd2252114f3e2b3cbc2";

        let result = Keys::from_str(too_short);
        assert!(result.is_err(), "Should fail with incorrect length");

        match result.unwrap_err() {
            KeysError::InvalidHexLength(len) => {
                assert_eq!(len, 192, "Should report length of 192");
            }
            _ => panic!("Expected InvalidHexLength error"),
        }
    }

    #[test]
    fn test_keys_from_str_too_long() {
        // 194 bytes instead of 193
        let too_long = format!("{}ff", VALID_SESSION_KEYS);

        let result = Keys::from_str(&too_long);
        assert!(result.is_err(), "Should fail with incorrect length");

        match result.unwrap_err() {
            KeysError::InvalidHexLength(len) => {
                assert_eq!(len, 194, "Should report length of 194");
            }
            _ => panic!("Expected InvalidHexLength error"),
        }
    }

    #[test]
    fn test_keys_from_str_empty_string() {
        let result = Keys::from_str("");
        assert!(result.is_err(), "Should fail with empty string");
    }

    #[test]
    fn test_keys_from_str_only_0x() {
        let result = Keys::from_str("0x");
        assert!(result.is_err(), "Should fail with only 0x prefix");

        match result.unwrap_err() {
            KeysError::InvalidHexLength(len) => {
                assert_eq!(len, 0, "Should report length of 0");
            }
            _ => panic!("Expected InvalidHexLength error"),
        }
    }

    #[test]
    fn test_keys_from_str_odd_length_hex() {
        // Hex string with odd number of characters (invalid)
        let odd_hex = "0xe107640186c4cd86fe87b791c577207c5da12792485dec2fb266956094f059a36402031bfc45d8d60828e74bff23aa289616fb628cdc05c74f904de0754ba943128595e6edeaf17d3c0b30bad6ea7198f8ac524f710b9e17e71e72f0529a9c011e1b9724dfd5d2bd54dea69cb2ced1728e590f3e9a5860f9b2181c81884e88083276f1653b8b1db8491928f63bb41091bb33e1a93d2d8d9a0d86e7e034e23741035f56c8a251e0189bf636daace9671ebb6562976f054cd2252114f3e2b3cbc28";

        let result = Keys::from_str(odd_hex);
        assert!(result.is_err(), "Should fail with odd-length hex string");
    }

    #[test]
    fn test_keys_roundtrip() {
        // Parse keys from string
        let keys = Keys::from_str(VALID_SESSION_KEYS).unwrap();

        // Convert back to hex string
        let hex_output = format!(
            "0x{}{}{}{}{}{}",
            hex::encode(keys.grandpa_bytes),
            hex::encode(keys.babe_bytes),
            hex::encode(keys.para_validator_bytes),
            hex::encode(keys.para_assignment_bytes),
            hex::encode(keys.authority_discovery_bytes),
            hex::encode(keys.beefy_bytes),
        );

        // Should match original
        assert_eq!(
            hex_output.to_lowercase(),
            VALID_SESSION_KEYS.to_lowercase(),
            "Roundtrip should produce same hex string"
        );
    }

    #[test]
    fn test_keys_clone_and_eq() {
        let keys1 = Keys::from_str(VALID_SESSION_KEYS).unwrap();
        let keys2 = keys1.clone();

        assert_eq!(keys1, keys2, "Cloned keys should be equal");
    }

    #[test]
    fn test_keys_debug() {
        let keys = Keys::from_str(VALID_SESSION_KEYS).unwrap();
        let debug_str = format!("{:?}", keys);

        assert!(
            debug_str.contains("Keys"),
            "Debug output should contain Keys"
        );
    }

    #[test]
    fn test_keys_display() {
        let keys = Keys::from_str(VALID_SESSION_KEYS).unwrap();
        let display_str = format!("{}", keys);

        // Should display as concatenated hex
        assert!(
            display_str.starts_with("0x"),
            "Display should start with 0x"
        );
        assert_eq!(
            display_str.len(),
            2 + (193 * 2), // "0x" + 193 bytes * 2 hex chars per byte
            "Display should have correct length"
        );
    }

    #[test]
    fn test_keys_error_display() {
        let err1 = KeysError::InvalidHexLength(100);
        assert_eq!(
            err1.to_string(),
            "Invalid hex length: expected 193 bytes, got 100"
        );

        let err2 = KeysError::Other("custom error".to_string());
        assert_eq!(err2.to_string(), "Other error: custom error");
    }

    #[test]
    fn test_keys_into_bytes() {
        let keys = Keys::from_str(VALID_SESSION_KEYS).unwrap();
        let bytes = keys.into_bytes();

        // 32 + 32 + 32 + 32 + 32 + 33 = 193 raw bytes
        assert_eq!(bytes.len(), 193);

        // Each field occupies its expected slice
        assert_eq!(&bytes[0..32], keys.grandpa_bytes);
        assert_eq!(&bytes[32..64], keys.babe_bytes);
        assert_eq!(&bytes[64..96], keys.para_validator_bytes);
        assert_eq!(&bytes[96..128], keys.para_assignment_bytes);
        assert_eq!(&bytes[128..160], keys.authority_discovery_bytes);
        assert_eq!(&bytes[160..193], keys.beefy_bytes);

        // Roundtrip: hex-encode the raw bytes and parse back
        let recovered = Keys::from_str(&format!("0x{}", hex::encode(&bytes))).unwrap();
        assert_eq!(recovered, keys);
    }
}

#[cfg(test)]
mod collator_session_keys_tests {
    use super::*;

    #[test]
    fn parses_aura_only() {
        let keys = CollatorSessionKeys::from_bytes(&[1; 32]).unwrap();

        assert_eq!(keys.aura_only().unwrap(), [1; 32]);
        assert!(matches!(
            keys.aura_and_authority_discovery(),
            Err(KeysError::MissingAuthorityDiscovery)
        ));
    }

    #[test]
    fn parses_aura_followed_by_authority_discovery() {
        let bytes = [[1; 32], [2; 32]].concat();
        let keys = CollatorSessionKeys::from_bytes(&bytes).unwrap();

        assert_eq!(
            keys.aura_and_authority_discovery().unwrap(),
            ([1; 32], [2; 32])
        );
        assert!(matches!(
            keys.aura_only(),
            Err(KeysError::UnexpectedAuthorityDiscovery)
        ));
        assert_eq!(
            keys.to_string().parse::<CollatorSessionKeys>().unwrap(),
            keys
        );
    }

    #[test]
    fn rejects_other_lengths() {
        for len in [31, 33, 63, 65] {
            assert!(matches!(
                CollatorSessionKeys::from_bytes(&vec![0; len]),
                Err(KeysError::InvalidCollatorHexLength(l)) if l == len
            ));
        }
    }
}
