// SPDX-License-Identifier: AGPL-3.0-or-later
//! Serializer for the `camera_metadata_t` packet carried by the AIDL
//! `CameraMetadata.metadata` byte vector.
//!
//! This is deliberately **not** the old flattened `{version, entry_count,
//! data_count, reserved}` representation. Android 13's AIDL provider code
//! does `reinterpret_cast<camera_metadata_t*>(metadata.data())` and calls
//! `validate_camera_metadata_structure()` directly. The packet therefore has
//! to be a native, in-memory `camera_metadata_t`, including its offsets and
//! capacities.
//!
//! A13 `camera_metadata.c` defines the wire-relevant layout as follows
//! (all integers little-endian on the OnePlus aarch64 target):
//!
//! ```text
//! camera_metadata_t                 48 bytes
//!   +0  u32 size                     total allocation, including tail padding
//!   +4  u32 version                  1
//!   +8  u32 flags                    FLAG_SORTED when entries are sorted
//!   +12 u32 entry_count
//!   +16 u32 entry_capacity
//!   +20 u32 entries_start            byte offset from this packet
//!   +24 u32 data_count               allocated external value bytes
//!   +28 u32 data_capacity
//!   +32 u32 data_start               byte offset from this packet
//!   +36 u32 padding
//!   +40 u64 vendor_id                zero = invalid/unassigned; cameraserver
//!                                    assigns its provider tag id afterwards
//! camera_metadata_buffer_entry_t    16 bytes each, at entries_start
//!   +0  u32 tag
//!   +4  u32 count                    elements, not bytes
//!   +8  u32 offset / u8 value[4]     external offset, or inline value
//!   +12 u8 type                      camera_metadata_type
//!   +13 u8 reserved[3]
//! external value data               at data_start, 8-byte aligned per entry
//! ```
//!
//! Values whose encoded size is at most four bytes live in
//! `entry.data.value`; larger values occupy `align_up(size, 8)` bytes in the
//! external data area. In particular, a two-element int32 array is external,
//! while lens facing and sensor orientation are inline. Sorting entries by
//! tag is required before setting `FLAG_SORTED`, because cameraserver uses
//! binary search for subsequent lookups.

/// `camera_metadata_enum_camera_metadata_type` values.
pub const TYPE_BYTE: u8 = 0;
pub const TYPE_INT32: u8 = 1;
pub const TYPE_FLOAT: u8 = 2;
pub const TYPE_INT64: u8 = 3;
pub const TYPE_DOUBLE: u8 = 4;
pub const TYPE_RATIONAL: u8 = 5;
const NUM_TYPES: u8 = 6;

// Numeric values compiled from android13-release
// camera/include/system/camera_metadata_tags.h. These are sequential tag
// numbers within each section, NOT (section << 16) | (type << 8) | index.
pub const ANDROID_LENS_FACING: u32 = 0x0008_0005;
pub const ANDROID_SENSOR_ORIENTATION: u32 = 0x000e_000e;
pub const ANDROID_SENSOR_INFO_ACTIVE_ARRAY_SIZE: u32 = 0x000f_0000;
pub const ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE: u32 = 0x000f_0006;

/// `camera_metadata_enum_lens_facing_t` (A13 order: front, back, external).
pub const LENS_FACING_FRONT: u8 = 0;
pub const LENS_FACING_BACK: u8 = 1;
pub const LENS_FACING_EXTERNAL: u8 = 2;

const VERSION: u32 = 1;
const FLAG_SORTED: u32 = 1;
const HEADER_SIZE: usize = 48;
const ENTRY_SIZE: usize = 16;
const ENTRY_ALIGNMENT: usize = 4;
const DATA_ALIGNMENT: usize = 8;
const INLINE_VALUE_SIZE: usize = 4;

fn align_up(value: usize, alignment: usize) -> usize {
    value.div_ceil(alignment) * alignment
}

fn put_u32(out: &mut [u8], offset: usize, value: u32) {
    out[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_u64(out: &mut [u8], offset: usize, value: u64) {
    out[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

/// One entry and its encoded value bytes. `count` is derived from the
/// element width, so a two-int32 array has count 2 but an 8-byte payload.
struct Entry {
    tag: u32,
    type_: u8,
    values: Vec<u8>,
}

impl Entry {
    fn unit_size(&self) -> usize {
        match self.type_ {
            TYPE_BYTE => 1,
            TYPE_INT32 | TYPE_FLOAT => 4,
            TYPE_INT64 | TYPE_DOUBLE | TYPE_RATIONAL => 8,
            _ => unreachable!("validated when the entry is added"),
        }
    }

    fn count(&self) -> u32 {
        (self.values.len() / self.unit_size()) as u32
    }

    /// Bytes reserved in the external data area. Small values are inline and
    /// consume no external capacity; larger values retain A13's 8-byte
    /// alignment even when their actual payload ends earlier.
    fn external_size(&self) -> usize {
        if self.values.len() <= INLINE_VALUE_SIZE {
            0
        } else {
            align_up(self.values.len(), DATA_ALIGNMENT)
        }
    }
}

/// Builder producing a complete native A13 `camera_metadata_t` allocation.
#[derive(Default)]
pub struct MetadataTable {
    entries: Vec<Entry>,
}

impl MetadataTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an already encoded value array. This is the common path for the
    /// additional scalar/array tags needed by Camera2 request/result metadata.
    pub fn add_raw(&mut self, tag: u32, type_: u8, values: &[u8]) {
        assert!(type_ < NUM_TYPES, "invalid camera metadata type {type_}");
        let unit = match type_ {
            TYPE_BYTE => 1,
            TYPE_INT32 | TYPE_FLOAT => 4,
            TYPE_INT64 | TYPE_DOUBLE | TYPE_RATIONAL => 8,
            _ => unreachable!(),
        };
        assert_eq!(values.len() % unit, 0, "partial metadata element");
        self.entries.push(Entry {
            tag,
            type_,
            values: values.to_vec(),
        });
    }

    pub fn add_byte(&mut self, tag: u32, v: u8) {
        self.add_raw(tag, TYPE_BYTE, &[v]);
    }

    pub fn add_int32(&mut self, tag: u32, vs: &[i32]) {
        let mut values = Vec::with_capacity(vs.len() * 4);
        for v in vs {
            values.extend_from_slice(&v.to_le_bytes());
        }
        self.add_raw(tag, TYPE_INT32, &values);
    }

    pub fn add_int64(&mut self, tag: u32, vs: &[i64]) {
        let mut values = Vec::with_capacity(vs.len() * 8);
        for v in vs {
            values.extend_from_slice(&v.to_le_bytes());
        }
        self.add_raw(tag, TYPE_INT64, &values);
    }

    pub fn add_float(&mut self, tag: u32, vs: &[f32]) {
        let mut values = Vec::with_capacity(vs.len() * 4);
        for v in vs {
            values.extend_from_slice(&v.to_le_bytes());
        }
        self.add_raw(tag, TYPE_FLOAT, &values);
    }

    /// Serialize in the same order as `place_camera_metadata()` +
    /// `add_camera_metadata_entry_raw()` + `sort_camera_metadata()` in A13.
    pub fn build(&self) -> Vec<u8> {
        let mut sorted: Vec<&Entry> = self.entries.iter().collect();
        sorted.sort_unstable_by_key(|e| e.tag);

        let entry_count = sorted.len();
        let entries_start = align_up(HEADER_SIZE, ENTRY_ALIGNMENT);
        let data_start = align_up(entries_start + entry_count * ENTRY_SIZE, DATA_ALIGNMENT);

        // Assign external offsets before writing the entry table. Inline
        // entries do not consume data capacity.
        let mut offsets = Vec::with_capacity(entry_count);
        let mut data_len = 0usize;
        for entry in &sorted {
            if entry.external_size() == 0 {
                offsets.push(0);
            } else {
                offsets.push(data_len);
                data_len += entry.external_size();
            }
        }

        // calculate_camera_metadata_size(entry_count, data_count), with
        // entry_capacity == entry_count and no unused capacity.
        let size = align_up(data_start + data_len, DATA_ALIGNMENT);
        let mut out = vec![0u8; size];

        put_u32(&mut out, 0, size as u32);
        put_u32(&mut out, 4, VERSION);
        put_u32(&mut out, 8, FLAG_SORTED);
        put_u32(&mut out, 12, entry_count as u32);
        put_u32(&mut out, 16, entry_count as u32);
        put_u32(&mut out, 20, entries_start as u32);
        put_u32(&mut out, 24, data_len as u32);
        put_u32(&mut out, 28, data_len as u32);
        put_u32(&mut out, 32, data_start as u32);
        // +36 padding remains zero; +40 vendor_id remains the invalid/zero
        // value until CameraProviderManager assigns its tag id.
        put_u64(&mut out, 40, 0);

        for (i, (entry, offset)) in sorted.iter().zip(offsets.iter()).enumerate() {
            let entry_pos = entries_start + i * ENTRY_SIZE;
            put_u32(&mut out, entry_pos, entry.tag);
            put_u32(&mut out, entry_pos + 4, entry.count());
            if entry.external_size() == 0 {
                // The union is value[4], not an offset for small values.
                out[entry_pos + 8..entry_pos + 8 + entry.values.len()]
                    .copy_from_slice(&entry.values);
            } else {
                put_u32(&mut out, entry_pos + 8, *offset as u32);
                let data_pos = data_start + *offset;
                out[data_pos..data_pos + entry.values.len()].copy_from_slice(&entry.values);
            }
            out[entry_pos + 12] = entry.type_;
            // entry_pos + 13..16 reserved bytes remain zero.
        }
        out
    }
}

/// Read `entry_count` from the native packet header (offset 12).
pub fn entry_count(buf: &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(buf.get(12..16)?.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u32_at(buf: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap())
    }

    #[test]
    fn header_counts_and_tag_order_match_a13() {
        let mut t = MetadataTable::new();
        t.add_int32(ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE, &[4080, 3072]);
        t.add_byte(ANDROID_LENS_FACING, LENS_FACING_BACK);
        let buf = t.build();

        assert_eq!(entry_count(&buf), Some(2));
        assert_eq!(u32_at(&buf, 0), 88); // 48 + 2*16 + 8 external bytes
        assert_eq!(u32_at(&buf, 4), VERSION);
        assert_eq!(u32_at(&buf, 8), FLAG_SORTED);
        assert_eq!(u32_at(&buf, 12), 2);
        assert_eq!(u32_at(&buf, 16), 2);
        assert_eq!(u32_at(&buf, 20), 48);
        assert_eq!(u32_at(&buf, 24), 8);
        assert_eq!(u32_at(&buf, 28), 8);
        assert_eq!(u32_at(&buf, 32), 80);

        // Lens facing sorts before the sensor-info tags and is inline.
        assert_eq!(u32_at(&buf, 48), ANDROID_LENS_FACING);
        assert_eq!(u32_at(&buf, 52), 1);
        assert_eq!(buf[56], LENS_FACING_BACK);
        assert_eq!(buf[60], TYPE_BYTE);
        // Pixel array is external, with count 2 and offset zero.
        assert_eq!(u32_at(&buf, 64), ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE);
        assert_eq!(u32_at(&buf, 68), 2);
        assert_eq!(u32_at(&buf, 72), 0);
        assert_eq!(buf[76], TYPE_INT32);
        assert_eq!(u32_at(&buf, 80), 4080);
        assert_eq!(u32_at(&buf, 84), 3072);
    }

    #[test]
    fn small_values_are_inline_and_arrays_are_8_byte_aligned() {
        let mut t = MetadataTable::new();
        t.add_byte(ANDROID_LENS_FACING, LENS_FACING_BACK);
        t.add_int32(ANDROID_SENSOR_ORIENTATION, &[90]);
        t.add_int32(ANDROID_SENSOR_INFO_ACTIVE_ARRAY_SIZE, &[8160, 6120]);
        t.add_int32(ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE, &[8160, 6120]);
        let buf = t.build();

        // Four entries: 48 + 64 = 112, already 8-byte aligned; two
        // external int32[2] values occupy 16 bytes, total 128.
        assert_eq!(buf.len(), 128);
        assert_eq!(u32_at(&buf, 0), 128);
        assert_eq!(u32_at(&buf, 12), 4);
        assert_eq!(u32_at(&buf, 16), 4);
        assert_eq!(u32_at(&buf, 20), 48);
        assert_eq!(u32_at(&buf, 24), 16);
        assert_eq!(u32_at(&buf, 28), 16);
        assert_eq!(u32_at(&buf, 32), 112);

        // Sorted tags: lens, orientation, active array, pixel array.
        assert_eq!(u32_at(&buf, 48), ANDROID_LENS_FACING);
        assert_eq!(buf[56], LENS_FACING_BACK);
        assert_eq!(buf[60], TYPE_BYTE);
        assert_eq!(u32_at(&buf, 64), ANDROID_SENSOR_ORIENTATION);
        assert_eq!(u32_at(&buf, 68), 1);
        assert_eq!(u32_at(&buf, 72), 90); // inline int32
        assert_eq!(buf[76], TYPE_INT32);
        assert_eq!(u32_at(&buf, 80), ANDROID_SENSOR_INFO_ACTIVE_ARRAY_SIZE);
        assert_eq!(u32_at(&buf, 84), 2);
        assert_eq!(u32_at(&buf, 88), 0);
        assert_eq!(u32_at(&buf, 96), ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE);
        assert_eq!(u32_at(&buf, 100), 2);
        assert_eq!(u32_at(&buf, 104), 8);
        assert_eq!(u32_at(&buf, 112), 8160);
        assert_eq!(u32_at(&buf, 116), 6120);
        assert_eq!(u32_at(&buf, 120), 8160);
        assert_eq!(u32_at(&buf, 124), 6120);
    }

    #[test]
    fn public_tag_values_are_the_a13_values() {
        assert_eq!(ANDROID_LENS_FACING, 0x0008_0005);
        assert_eq!(ANDROID_SENSOR_ORIENTATION, 0x000e_000e);
        assert_eq!(ANDROID_SENSOR_INFO_ACTIVE_ARRAY_SIZE, 0x000f_0000);
        assert_eq!(ANDROID_SENSOR_INFO_PIXEL_ARRAY_SIZE, 0x000f_0006);
        assert_eq!(LENS_FACING_FRONT, 0);
        assert_eq!(LENS_FACING_BACK, 1);
    }
}
