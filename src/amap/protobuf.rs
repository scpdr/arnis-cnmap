//! Minimal protobuf reader for AMap vector tile payloads.
//!
//! AMap ships its own protobuf schema (not Mapbox MVT) and only a handful of fields are
//! needed here, so this is a small hand-rolled reader instead of a protobuf dependency.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value<'a> {
    Varint(u64),
    Fixed64(u64),
    Fixed32(u32),
    Bytes(&'a [u8]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field<'a> {
    pub number: u64,
    pub value: Value<'a>,
}

/// Parse one protobuf message into its fields. Fails on malformed input rather than
/// silently skipping bytes, so a garbled tile is noticed.
pub fn read_fields(bytes: &[u8]) -> Result<Vec<Field<'_>>, String> {
    let mut fields = Vec::new();
    let mut pos = 0;
    while pos < bytes.len() {
        let tag = read_varint(bytes, &mut pos)?;
        let number = tag >> 3;
        let wire = tag & 7;
        if number == 0 {
            return Err(format!("protobuf field number 0 at byte {pos}"));
        }
        let value = match wire {
            0 => Value::Varint(read_varint(bytes, &mut pos)?),
            1 => {
                if pos + 8 > bytes.len() {
                    return Err(format!("truncated 64-bit protobuf field at byte {pos}"));
                }
                let mut raw = [0u8; 8];
                raw.copy_from_slice(&bytes[pos..pos + 8]);
                pos += 8;
                Value::Fixed64(u64::from_le_bytes(raw))
            }
            2 => {
                let len = read_varint(bytes, &mut pos)? as usize;
                if len > bytes.len() - pos {
                    return Err(format!(
                        "protobuf length-delimited field runs past the message at byte {pos}"
                    ));
                }
                let slice = &bytes[pos..pos + len];
                pos += len;
                Value::Bytes(slice)
            }
            5 => {
                if pos + 4 > bytes.len() {
                    return Err(format!("truncated 32-bit protobuf field at byte {pos}"));
                }
                let mut raw = [0u8; 4];
                raw.copy_from_slice(&bytes[pos..pos + 4]);
                pos += 4;
                Value::Fixed32(u32::from_le_bytes(raw))
            }
            other => {
                return Err(format!(
                    "unsupported protobuf wire type {other} for field {number} at byte {pos}"
                ));
            }
        };
        fields.push(Field { number, value });
    }
    Ok(fields)
}

fn read_varint(bytes: &[u8], pos: &mut usize) -> Result<u64, String> {
    let mut value = 0u64;
    let mut shift = 0u32;
    loop {
        if *pos >= bytes.len() {
            return Err(format!("truncated protobuf varint at byte {pos}"));
        }
        let byte = bytes[*pos];
        *pos += 1;
        value |= ((byte & 0x7f) as u64) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
        shift += 7;
        if shift >= 64 {
            return Err(format!("protobuf varint too long at byte {pos}"));
        }
    }
}

/// Decode a protobuf zigzag-encoded signed value.
pub fn zigzag(value: u64) -> i64 {
    ((value >> 1) as i64) ^ -((value & 1) as i64)
}

/// Decode a packed run of zigzag-encoded sint32 values, such as AMap building polygons.
pub fn zigzag_values(bytes: &[u8]) -> Result<Vec<i64>, String> {
    let mut values = Vec::new();
    let mut pos = 0;
    while pos < bytes.len() {
        values.push(zigzag(read_varint(bytes, &mut pos)?));
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_varint_length_delimited_fixed64_and_fixed32_fields() {
        let bytes = [
            0x08, 0x96, 0x01, // field 1, varint 150
            0x12, 0x03, 0x66, 0x6f, 0x6f, // field 2, bytes "foo"
            0x19, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, // field 3, fixed64
            0x25, 0x01, 0x02, 0x03, 0x04, // field 4, fixed32
        ];
        let fields = read_fields(&bytes).unwrap();
        assert_eq!(fields.len(), 4);
        assert_eq!(fields[0].number, 1);
        assert_eq!(fields[0].value, Value::Varint(150));
        assert_eq!(fields[1].number, 2);
        assert_eq!(fields[1].value, Value::Bytes(b"foo"));
        assert_eq!(fields[2].number, 3);
        assert_eq!(
            fields[2].value,
            Value::Fixed64(u64::from_le_bytes([1, 2, 3, 4, 5, 6, 7, 8]))
        );
        assert_eq!(fields[3].number, 4);
        assert_eq!(
            fields[3].value,
            Value::Fixed32(u32::from_le_bytes([1, 2, 3, 4]))
        );
    }

    #[test]
    fn zigzag_decode_handles_signs() {
        assert_eq!(zigzag(0), 0);
        assert_eq!(zigzag(1), -1);
        assert_eq!(zigzag(2), 1);
        assert_eq!(zigzag(3), -2);
        assert_eq!(zigzag(0xffff_ffff), i32::MIN as i64);
    }

    #[test]
    fn packed_zigzag_values_decode() {
        assert_eq!(zigzag_values(&[1, 2, 3]).unwrap(), vec![-1, 1, -2]);
        assert_eq!(zigzag_values(&[]).unwrap(), Vec::<i64>::new());
    }

    #[test]
    fn rejects_malformed_messages() {
        assert!(read_fields(&[0x08]).is_err()); // truncated varint
        assert!(read_fields(&[0x80]).is_err()); // never terminates
        assert!(read_fields(&[0x0b]).is_err()); // unsupported wire type 3
        assert!(read_fields(&[0x00]).is_err()); // field number 0
        assert_eq!(
            read_fields(&[0x12, 0x05, 0x61]).unwrap_err(),
            "protobuf length-delimited field runs past the message at byte 2"
        );
        assert_eq!(
            read_fields(&[0x19, 0x01]).unwrap_err(),
            "truncated 64-bit protobuf field at byte 1"
        );
    }
}
