//! Binary protocol between the Explorer bridge and the standalone overlay process.
//! Paths travel as UTF-16 code units, preserving Windows' native path representation
//! (including characters outside Unicode scalar values and long/UNC paths).

use std::fmt;

const MAGIC: &[u8; 4] = b"TT01";
const HEADER_LEN: usize = 4 + 4 + 8;
const MAX_PATHS: usize = 10_000;
const MAX_PATH_UNITS: usize = 32_768;
/// Upper bound read by the receiver from an inherited stdin pipe.
pub const MAX_PAYLOAD_BYTES: usize = 32 * 1024 * 1024;

/// Anchor and selection captured before the overlay opens.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionPayload {
    /// Normalised cursor position on the monitor under the pointer (x right, y down).
    pub anchor: [f32; 2],
    /// Selected filesystem paths, each as UTF-16 code units.
    pub paths: Vec<Vec<u16>>,
}

/// Why a payload could not be decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadError {
    BadMagic,
    Truncated,
    TooLarge,
    InvalidCount,
    InvalidPath,
    InvalidAnchor,
}

impl fmt::Display for PayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadMagic => "not a throw-to-trash selection payload",
            Self::Truncated => "truncated selection payload",
            Self::TooLarge => "selection payload exceeds the size limit",
            Self::InvalidCount => "selection payload has an invalid item count",
            Self::InvalidPath => "selection payload has an invalid path",
            Self::InvalidAnchor => "selection payload has a non-finite anchor",
        })
    }
}

impl std::error::Error for PayloadError {}

impl SelectionPayload {
    /// Encode an already-normalised payload.
    pub fn encode(&self) -> Result<Vec<u8>, PayloadError> {
        if self.paths.is_empty()
            || self.paths.len() > MAX_PATHS
            || self
                .paths
                .iter()
                .any(|p| p.is_empty() || p.len() > MAX_PATH_UNITS)
        {
            return Err(PayloadError::InvalidCount);
        }
        if !self.anchor.iter().all(|v| v.is_finite()) {
            return Err(PayloadError::InvalidAnchor);
        }
        let total = HEADER_LEN
            + self
                .paths
                .iter()
                .map(|p| 4 + p.len().saturating_mul(2))
                .try_fold(0usize, usize::checked_add)
                .ok_or(PayloadError::TooLarge)?;
        if total > MAX_PAYLOAD_BYTES {
            return Err(PayloadError::TooLarge);
        }
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(self.paths.len() as u32).to_le_bytes());
        out.extend_from_slice(&clamp_anchor(self.anchor[0]).to_le_bytes());
        out.extend_from_slice(&clamp_anchor(self.anchor[1]).to_le_bytes());
        for path in &self.paths {
            out.extend_from_slice(&(path.len() as u32).to_le_bytes());
            for unit in path {
                out.extend_from_slice(&unit.to_le_bytes());
            }
        }
        Ok(out)
    }

    /// Decode and validate a payload. Rejects truncated, oversized or empty data.
    pub fn decode(bytes: &[u8]) -> Result<Self, PayloadError> {
        if bytes.len() > MAX_PAYLOAD_BYTES {
            return Err(PayloadError::TooLarge);
        }
        if bytes.len() < HEADER_LEN {
            return Err(PayloadError::Truncated);
        }
        if &bytes[..4] != MAGIC {
            return Err(PayloadError::BadMagic);
        }
        let count = read_u32(bytes, 4) as usize;
        if count == 0 || count > MAX_PATHS {
            return Err(PayloadError::InvalidCount);
        }
        let x = f32::from_le_bytes(bytes[8..12].try_into().unwrap());
        let y = f32::from_le_bytes(bytes[12..16].try_into().unwrap());
        if !x.is_finite() || !y.is_finite() {
            return Err(PayloadError::InvalidAnchor);
        }
        let mut cursor = HEADER_LEN;
        let mut paths = Vec::with_capacity(count);
        for _ in 0..count {
            if cursor + 4 > bytes.len() {
                return Err(PayloadError::Truncated);
            }
            let len = read_u32(bytes, cursor) as usize;
            cursor += 4;
            if len == 0 || len > MAX_PATH_UNITS {
                return Err(PayloadError::InvalidPath);
            }
            let byte_len = len.checked_mul(2).ok_or(PayloadError::InvalidPath)?;
            if cursor
                .checked_add(byte_len)
                .is_none_or(|end| end > bytes.len())
            {
                return Err(PayloadError::Truncated);
            }
            let mut path = Vec::with_capacity(len);
            for chunk in bytes[cursor..cursor + byte_len].as_chunks::<2>().0 {
                path.push(u16::from_le_bytes([chunk[0], chunk[1]]));
            }
            cursor += byte_len;
            paths.push(path);
        }
        if cursor != bytes.len() {
            return Err(PayloadError::InvalidPath);
        }
        Ok(Self {
            anchor: [clamp_anchor(x), clamp_anchor(y)],
            paths,
        })
    }
}

fn clamp_anchor(value: f32) -> f32 {
    value.clamp(0.05, 0.95)
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SelectionPayload {
        SelectionPayload {
            anchor: [0.25, 0.75],
            paths: vec![
                "C:\\Users\\José\\nota.txt".encode_utf16().collect(),
                "C:\\carpeta con espacios".encode_utf16().collect(),
            ],
        }
    }

    #[test]
    fn round_trip_preserves_unicode_paths_and_anchor() {
        let payload = sample();
        let bytes = payload.encode().unwrap();
        assert_eq!(SelectionPayload::decode(&bytes), Ok(payload));
    }

    #[test]
    fn rejects_bad_or_truncated_payloads() {
        let mut bytes = sample().encode().unwrap();
        assert_eq!(
            SelectionPayload::decode(&bytes[..3]),
            Err(PayloadError::Truncated)
        );
        bytes[0] = b'X';
        assert_eq!(
            SelectionPayload::decode(&bytes),
            Err(PayloadError::BadMagic)
        );

        let mut bytes = sample().encode().unwrap();
        bytes.truncate(bytes.len() - 2);
        assert_eq!(
            SelectionPayload::decode(&bytes),
            Err(PayloadError::Truncated)
        );

        let empty = SelectionPayload {
            anchor: [0.5, 0.5],
            paths: vec![],
        };
        assert_eq!(empty.encode(), Err(PayloadError::InvalidCount));

        let nan = SelectionPayload {
            anchor: [f32::NAN, 0.5],
            paths: vec![vec![b'a' as u16]],
        };
        assert_eq!(nan.encode(), Err(PayloadError::InvalidAnchor));
    }

    #[test]
    fn rejects_oversized_counts_and_paths() {
        let mut header = Vec::new();
        header.extend_from_slice(MAGIC);
        header.extend_from_slice(&(MAX_PATHS as u32 + 1).to_le_bytes());
        header.extend_from_slice(&0.5f32.to_le_bytes());
        header.extend_from_slice(&0.5f32.to_le_bytes());
        assert_eq!(
            SelectionPayload::decode(&header),
            Err(PayloadError::InvalidCount)
        );

        let mut bad_path = Vec::new();
        bad_path.extend_from_slice(MAGIC);
        bad_path.extend_from_slice(&1u32.to_le_bytes());
        bad_path.extend_from_slice(&0.5f32.to_le_bytes());
        bad_path.extend_from_slice(&0.5f32.to_le_bytes());
        bad_path.extend_from_slice(&(MAX_PATH_UNITS as u32 + 1).to_le_bytes());
        assert_eq!(
            SelectionPayload::decode(&bad_path),
            Err(PayloadError::InvalidPath)
        );
    }
}
