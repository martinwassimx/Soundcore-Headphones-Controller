use openscq30_lib::settings::Equalizer;

const CODE_PREFIX: &str = "MAEQ-";
const FORMAT_VERSION: u8 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedEqCode {
    pub version: u8,
    pub fraction_digits: i16,
    pub min: i16,
    pub max: i16,
    pub band_hz: Vec<u16>,
    pub values: Vec<i16>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum EqShareError {
    #[error("EQ code cannot be empty")]
    EmptyCode,
    #[error("Invalid EQ code prefix (expected MAEQ-...)")]
    InvalidPrefix,
    #[error("Invalid EQ code format")]
    InvalidFormat,
    #[error("EQ code checksum mismatch (code may be corrupted or truncated)")]
    ChecksumMismatch,
    #[error("Unsupported EQ code version: {0}")]
    UnsupportedVersion(u8),
    #[error("Invalid band count in EQ code: {0}")]
    InvalidBandCount(usize),
    #[error("Band value {value} is out of range ({min}..={max})")]
    ValueOutOfRange { value: i16, min: i16, max: i16 },
    #[error(
        "Device band count mismatch: code has {code_bands} bands, device expects {device_bands}"
    )]
    IncompatibleBandCount {
        code_bands: usize,
        device_bands: usize,
    },
    #[error(
        "Device frequency mismatch at band {index}: code has {code_hz} Hz, device has {device_hz} Hz"
    )]
    IncompatibleFrequency {
        index: usize,
        code_hz: u16,
        device_hz: u16,
    },
    #[error("Band value {value} exceeds device range ({device_min}..={device_max})")]
    IncompatibleRange {
        value: i16,
        device_min: i16,
        device_max: i16,
    },
}

pub fn encode_eq_code(setting: &Equalizer, values: &[i16]) -> Result<String, EqShareError> {
    if values.is_empty() || values.len() > u8::MAX as usize {
        return Err(EqShareError::InvalidBandCount(values.len()));
    }
    if values.len() != setting.band_hz.len() {
        return Err(EqShareError::IncompatibleBandCount {
            code_bands: values.len(),
            device_bands: setting.band_hz.len(),
        });
    }
    for &v in values {
        if v < setting.min || v > setting.max {
            return Err(EqShareError::ValueOutOfRange {
                value: v,
                min: setting.min,
                max: setting.max,
            });
        }
    }

    let mut payload = Vec::with_capacity(7 + values.len() * 4);
    payload.push(FORMAT_VERSION);
    payload.push(setting.fraction_digits.clamp(0, 4) as u8);
    payload.extend_from_slice(&setting.min.to_be_bytes());
    payload.extend_from_slice(&setting.max.to_be_bytes());
    payload.push(values.len() as u8);
    for &hz in setting.band_hz.iter() {
        payload.extend_from_slice(&hz.to_be_bytes());
    }
    for &val in values {
        payload.extend_from_slice(&val.to_be_bytes());
    }

    let checksum = crc32(&payload);
    let encoded = base64url_encode(&payload);
    Ok(format!("{CODE_PREFIX}{encoded}-{checksum:08X}"))
}

pub fn decode_eq_code(raw: &str) -> Result<DecodedEqCode, EqShareError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(EqShareError::EmptyCode);
    }
    let body = trimmed
        .strip_prefix(CODE_PREFIX)
        .ok_or(EqShareError::InvalidPrefix)?;
    let (encoded_payload, checksum_hex) =
        body.rsplit_once('-').ok_or(EqShareError::InvalidFormat)?;
    if checksum_hex.len() != 8 {
        return Err(EqShareError::InvalidFormat);
    }
    let expected_crc =
        u32::from_str_radix(checksum_hex, 16).map_err(|_| EqShareError::InvalidFormat)?;
    let payload = base64url_decode(encoded_payload).ok_or(EqShareError::InvalidFormat)?;
    if crc32(&payload) != expected_crc {
        return Err(EqShareError::ChecksumMismatch);
    }

    if payload.len() < 7 {
        return Err(EqShareError::InvalidFormat);
    }
    let version = payload[0];
    if version != FORMAT_VERSION {
        return Err(EqShareError::UnsupportedVersion(version));
    }
    let fraction_digits = i16::from(payload[1]);
    let min = i16::from_be_bytes([payload[2], payload[3]]);
    let max = i16::from_be_bytes([payload[4], payload[5]]);
    let band_count = usize::from(payload[6]);
    if band_count == 0 {
        return Err(EqShareError::InvalidBandCount(0));
    }
    let expected_len = 7 + band_count * 4;
    if payload.len() != expected_len {
        return Err(EqShareError::InvalidFormat);
    }

    let mut band_hz = Vec::with_capacity(band_count);
    let mut offset = 7;
    for _ in 0..band_count {
        band_hz.push(u16::from_be_bytes([payload[offset], payload[offset + 1]]));
        offset += 2;
    }

    let mut values = Vec::with_capacity(band_count);
    for _ in 0..band_count {
        let v = i16::from_be_bytes([payload[offset], payload[offset + 1]]);
        if v < min || v > max {
            return Err(EqShareError::ValueOutOfRange { value: v, min, max });
        }
        values.push(v);
        offset += 2;
    }

    Ok(DecodedEqCode {
        version,
        fraction_digits,
        min,
        max,
        band_hz,
        values,
    })
}

pub fn adapt_to_device(
    decoded: &DecodedEqCode,
    device_eq: &Equalizer,
) -> Result<Vec<i16>, EqShareError> {
    if decoded.band_hz.len() != device_eq.band_hz.len() {
        return Err(EqShareError::IncompatibleBandCount {
            code_bands: decoded.band_hz.len(),
            device_bands: device_eq.band_hz.len(),
        });
    }
    for (index, (&code_hz, &device_hz)) in decoded
        .band_hz
        .iter()
        .zip(device_eq.band_hz.iter())
        .enumerate()
    {
        if code_hz != device_hz {
            return Err(EqShareError::IncompatibleFrequency {
                index,
                code_hz,
                device_hz,
            });
        }
    }

    let src_scale = 10f64.powi(i32::from(decoded.fraction_digits));
    let dst_scale = 10f64.powi(i32::from(device_eq.fraction_digits));
    let mut out = Vec::with_capacity(decoded.values.len());
    for &raw_val in &decoded.values {
        let converted = if decoded.fraction_digits == device_eq.fraction_digits {
            raw_val
        } else {
            ((f64::from(raw_val) / src_scale) * dst_scale).round() as i16
        };
        if converted < device_eq.min || converted > device_eq.max {
            return Err(EqShareError::IncompatibleRange {
                value: converted,
                device_min: device_eq.min,
                device_max: device_eq.max,
            });
        }
        out.push(converted);
    }
    Ok(out)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

const B64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64url_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 4).div_ceil(3));
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(B64_ALPHABET[(triple & 0x3F) as usize] as char);
        }
    }
    out
}

fn b64_val(c: u8) -> Option<u32> {
    match c {
        b'A'..=b'Z' => Some(u32::from(c - b'A')),
        b'a'..=b'z' => Some(u32::from(c - b'a') + 26),
        b'0'..=b'9' => Some(u32::from(c - b'0') + 52),
        b'-' => Some(62),
        b'_' => Some(63),
        _ => None,
    }
}

fn base64url_decode(input: &str) -> Option<Vec<u8>> {
    let bytes = input.as_bytes();
    if bytes.is_empty() || bytes.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity((bytes.len() * 3) / 4);
    for chunk in bytes.chunks(4) {
        let v0 = b64_val(chunk[0])?;
        let v1 = b64_val(chunk[1])?;
        let v2 = if chunk.len() > 2 {
            b64_val(chunk[2])?
        } else {
            0
        };
        let v3 = if chunk.len() > 3 {
            b64_val(chunk[3])?
        } else {
            0
        };
        let triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((triple >> 16) & 0xFF) as u8);
        if chunk.len() > 2 {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if chunk.len() > 3 {
            out.push((triple & 0xFF) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::*;

    fn sample_eq_8_band() -> Equalizer {
        Equalizer {
            band_hz: Cow::Borrowed(&[100, 200, 400, 800, 1600, 3200, 6400, 12800]),
            fraction_digits: 1,
            min: -120,
            max: 120,
        }
    }

    fn sample_eq_10_band() -> Equalizer {
        Equalizer {
            band_hz: Cow::Borrowed(&[50, 100, 200, 400, 800, 1600, 3200, 6400, 12800, 16000]),
            fraction_digits: 1,
            min: -60,
            max: 60,
        }
    }

    #[test]
    fn encode_decode_round_trip() {
        let eq = sample_eq_8_band();
        let values = vec![45, 30, 10, -5, 0, 15, 25, 40];
        let code = encode_eq_code(&eq, &values).unwrap();
        assert!(code.starts_with("MAEQ-"));

        let decoded = decode_eq_code(&code).unwrap();
        assert_eq!(decoded.version, 1);
        assert_eq!(decoded.band_hz, eq.band_hz.as_ref());
        assert_eq!(decoded.values, values);

        let adapted = adapt_to_device(&decoded, &eq).unwrap();
        assert_eq!(adapted, values);
    }

    #[test]
    fn detects_corrupted_codes() {
        let eq = sample_eq_8_band();
        let values = vec![10, 20, 0, -10, 5, 15, 25, 30];
        let mut code = encode_eq_code(&eq, &values).unwrap();

        // Flip a character in the payload
        let bytes = unsafe { code.as_bytes_mut() };
        bytes[8] = if bytes[8] == b'A' { b'B' } else { b'A' };
        assert_eq!(decode_eq_code(&code), Err(EqShareError::ChecksumMismatch));

        assert_eq!(decode_eq_code(""), Err(EqShareError::EmptyCode));
        assert_eq!(decode_eq_code("BAD-123"), Err(EqShareError::InvalidPrefix));
    }

    #[test]
    fn rejects_invalid_version() {
        let payload = vec![99u8, 1, 0, 0, 0, 10, 1, 0, 100, 0, 0];
        let crc = crc32(&payload);
        let code = format!("MAEQ-{}-{crc:08X}", base64url_encode(&payload));
        assert_eq!(
            decode_eq_code(&code),
            Err(EqShareError::UnsupportedVersion(99))
        );
    }

    #[test]
    fn rejects_invalid_band_counts_and_incompatible_devices() {
        let eq8 = sample_eq_8_band();
        let eq10 = sample_eq_10_band();

        assert_eq!(
            encode_eq_code(&eq8, &[]),
            Err(EqShareError::InvalidBandCount(0))
        );

        let code8 = encode_eq_code(&eq8, &[0; 8]).unwrap();
        let decoded8 = decode_eq_code(&code8).unwrap();
        assert_eq!(
            adapt_to_device(&decoded8, &eq10),
            Err(EqShareError::IncompatibleBandCount {
                code_bands: 8,
                device_bands: 10,
            })
        );
    }

    #[test]
    fn rejects_out_of_range_values() {
        let eq8 = sample_eq_8_band();
        assert_eq!(
            encode_eq_code(&eq8, &[200, 0, 0, 0, 0, 0, 0, 0]),
            Err(EqShareError::ValueOutOfRange {
                value: 200,
                min: -120,
                max: 120,
            })
        );

        // Code valid for -120..=120, but out of range for a -60..=60 device with matching bands
        let narrow_eq = Equalizer {
            band_hz: eq8.band_hz.clone(),
            fraction_digits: 1,
            min: -60,
            max: 60,
        };
        let code = encode_eq_code(&eq8, &[90, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        let decoded = decode_eq_code(&code).unwrap();
        assert_eq!(
            adapt_to_device(&decoded, &narrow_eq),
            Err(EqShareError::IncompatibleRange {
                value: 90,
                device_min: -60,
                device_max: 60,
            })
        );
    }

    #[test]
    fn adapts_different_fraction_digits_across_devices() {
        let eq_1digit = sample_eq_8_band();
        let eq_2digits = Equalizer {
            band_hz: eq_1digit.band_hz.clone(),
            fraction_digits: 2,
            min: -1200,
            max: 1200,
        };
        let code = encode_eq_code(&eq_1digit, &[35, -20, 0, 10, 15, -5, 25, 40]).unwrap();
        let decoded = decode_eq_code(&code).unwrap();
        let adapted = adapt_to_device(&decoded, &eq_2digits).unwrap();
        assert_eq!(adapted, vec![350, -200, 0, 100, 150, -50, 250, 400]);
    }
}
