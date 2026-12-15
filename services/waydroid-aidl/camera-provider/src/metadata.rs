// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 step 3 prep: hand-serialized `camera_metadata_t`
//! ("camera metadata table", the stable documented ABI in
//! AOSP `system/camera_metadata.h`) for the static
//! characteristics blobs `ICameraDevice::
//! getCameraCharacteristics` returns.
//!
//! Flat layout implemented here (version 1):
//!   header  : u32 version | u32 entry_count | u32 data_count
//!             | u32 reserved                       (16 B)
//!   entries : entry_count x { u32 tag, u8 type, u8 pad[3],
//!             u32 count, u32 data_offset }          (16 B each)
//!   data    : entry values, each 4-byte aligned;
//!             data_offset is relative to the data section
//!
//! Tag ids follow the documented formula
//! `(section << 16) | (type << 8) | index`. The exact tag
//! constants below are the Android-13 public section values;
//! they MUST be cross-checked against the container image's
//! `system/camera_metadata_tags.h` at 0210 integration
//! (verification-pinned, like the AIDL method codes).

/// `camera_metadata_enum_camera_metadata_type` values.
pub const TYPE_BYTE: u8 = 0;
pub const TYPE_INT32: u8 = 1;
pub const TYPE_FLOAT: u8 = 2;
pub const TYPE_INT64: u8 = 3;
pub const TYPE_DOUBLE: u8 = 4;
pub const TYPE_RATIONAL: u8 = 5;

/// Public tag ids (section<<16 | type<<8 | index).
pub const ANDROID_LENS_FACING: u32 = 0x000b_0001; // BYTE
pub const ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE: u32 = 0x000e_000d; // INT32[2]
pub const ANDROID_SENSOR_INFO_ACTIVE_ARRAY_SIZE: u32 = 0x000e_000e; // INT32[2]
pub const ANDROID_SENSOR_ORIENTATION: u32 = 0x000e_000f; // INT32

/// `camera_metadata_enum_lens_facing_t`.
pub const LENS_FACING_BACK: u8 = 0;
pub const LENS_FACING_FRONT: u8 = 1;

const VERSION: u32 = 1;
const HEADER_SIZE: usize = 16;
const ENTRY_SIZE: usize = 16;

/// One table entry with its value bytes.
struct Entry {
    tag: u32,
    type_: u8,
    values: Vec<u8>, // little-endian, count derived from size
}

impl Entry {
    fn count(&self) -> u32 {
        let unit = match self.type_ {
            TYPE_BYTE => 1,
            TYPE_INT32 | TYPE_FLOAT => 4,
            TYPE_INT64 | TYPE_DOUBLE => 8,
            TYPE_RATIONAL => 8,
            _ => 1,
        };
        (self.values.len() / unit) as u32
    }
}

/// Builder producing the flat `camera_metadata_t` buffer.
#[derive(Default)]
pub struct MetadataTable {
    entries: Vec<Entry>,
}

impl MetadataTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_byte(&mut self, tag: u32, v: u8) {
        self.entries.push(Entry {
            tag,
            type_: TYPE_BYTE,
            values: vec![v],
        });
    }

    pub fn add_int32(&mut self, tag: u32, vs: &[i32]) {
        let mut values = Vec::with_capacity(vs.len() * 4);
        for v in vs {
            values.extend_from_slice(&v.to_le_bytes());
        }
        self.entries.push(Entry {
            tag,
            type_: TYPE_INT32,
            values,
        });
    }

    /// Serialize to the flat buffer: header, entry table
    /// (sorted by tag as the framework requires), then the
    /// 4-byte-aligned data section with per-entry offsets.
    pub fn build(&self) -> Vec<u8> {
        // Framework sorts entries by tag for binary search.
        let mut sorted: Vec<&Entry> = self.entries.iter().collect();
        sorted.sort_unstable_by_key(|e| e.tag);

        // First pass: data section offsets.
        let mut offsets = Vec::with_capacity(sorted.len());
        let mut data_len = 0usize;
        for e in &sorted {
            data_len = data_len.div_ceil(4) * 4; // 4-byte align
            offsets.push(data_len);
            data_len += e.values.len();
        }

        let mut out = Vec::with_capacity(HEADER_SIZE + sorted.len() * ENTRY_SIZE + data_len);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&(sorted.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data_len as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes()); // reserved

        for (e, off) in sorted.iter().zip(&offsets) {
            out.extend_from_slice(&e.tag.to_le_bytes());
            out.push(e.type_);
            out.extend_from_slice(&[0, 0, 0]); // pad
            out.extend_from_slice(&e.count().to_le_bytes());
            out.extend_from_slice(&(*off as u32).to_le_bytes());
        }
        for (e, off) in sorted.iter().zip(&offsets) {
            while out.len() < HEADER_SIZE + sorted.len() * ENTRY_SIZE + off {
                out.push(0);
            }
            out.extend_from_slice(&e.values);
        }
        out
    }
}

/// Read one `u32` count from the serialized header (test
/// helper + provider self-check).
pub fn entry_count(buf: &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(buf.get(4..8)?.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_counts_and_tag_order() {
        let mut t = MetadataTable::new();
        // add out of order; build must sort by tag
        t.add_int32(ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE, &[4080, 3072]);
        t.add_byte(ANDROID_LENS_FACING, LENS_FACING_BACK);
        let buf = t.build();
        assert_eq!(entry_count(&buf), Some(2));
        assert_eq!(&buf[0..4], &VERSION.to_le_bytes());
        // entry table starts at 16; first tag sorted lowest
        let tag0 = u32::from_le_bytes(buf[16..20].try_into().unwrap());
        let tag1 = u32::from_le_bytes(buf[32..36].try_into().unwrap());
        assert_eq!(tag0, ANDROID_LENS_FACING);
        assert_eq!(tag1, ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE);
        assert_eq!(buf[20], TYPE_BYTE);
        assert_eq!(buf[21..24], [0, 0, 0]); // pad
                                            // counts: 1 byte, 2 int32
        assert_eq!(u32::from_le_bytes(buf[24..28].try_into().unwrap()), 1);
        assert_eq!(u32::from_le_bytes(buf[40..44].try_into().unwrap()), 2);
    }

    #[test]
    fn data_offsets_are_4_byte_aligned() {
        let mut t = MetadataTable::new();
        t.add_byte(ANDROID_LENS_FACING, LENS_FACING_BACK); // 1 B
        t.add_int32(ANDROID_SENSOR_ORIENTATION, &[90]); // aligned after
        let buf = t.build();
        let data_start = HEADER_SIZE + 2 * ENTRY_SIZE;
        let off0 = u32::from_le_bytes(buf[28..32].try_into().unwrap()) as usize;
        let off1 = u32::from_le_bytes(buf[44..48].try_into().unwrap()) as usize;
        assert_eq!(off0, 0);
        assert_eq!(off1, 4); // 1 B byte value padded to 4
        assert_eq!(buf[data_start + off0], LENS_FACING_BACK);
        assert_eq!(
            i32::from_le_bytes(
                buf[data_start + off1..data_start + off1 + 4]
                    .try_into()
                    .unwrap()
            ),
            90
        );
    }
}
