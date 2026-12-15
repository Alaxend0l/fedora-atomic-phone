// SPDX-License-Identifier: AGPL-3.0-or-later
//! 0158 plan (ADR 0007): hand-rolled binder wire codec - the
//! "truest Asahi parallel" option from
//! `evidence/research/20261214-0158-host-aidl-protocol-grounding.md`.
//!
//! Pure std, no AOSP crates: `BINDER_WRITE_READ` ioctl framing
//! (`binder_write_read`), `BC_*`/`BR_*` command words computed
//! with the kernel `_IO`/`_IOWR` macro formula (uapi
//! `linux/binder.h`, Android 13 era - the same numbers the
//! archived 0015 libbinder patch speaks), and the AIDL
//! `Parcel` primitive framing (little-endian, 4/8-byte
//! alignment, UTF-16 strings with NUL terminator).
//!
//! Unit tests are hermetic (no /dev/binder, no network).

/// Kernel `_IO(_type, _nr)` encoding.
pub const fn io(type_: u32, nr: u32) -> u32 {
    nr | (type_ << 8)
}

/// Kernel `_IOW(_type, _nr, size)`.
pub const fn iow(type_: u32, nr: u32, size: u32) -> u32 {
    (1 << 30) | (size << 16) | (type_ << 8) | nr
}

/// Kernel `_IOR(_type, _nr, size)`.
pub const fn ior(type_: u32, nr: u32, size: u32) -> u32 {
    (2 << 30) | (size << 16) | (type_ << 8) | nr
}

/// Kernel `_IOWR(_type, _nr, size)`.
pub const fn iowr(type_: u32, nr: u32, size: u32) -> u32 {
    (3 << 30) | (size << 16) | (type_ << 8) | nr
}

pub mod driver {
    //! binder driver ioctls + `binder_write_read` layout.
    //! `sizeof(binder_write_read)` = 6 x u64 = 48 on aarch64.
    pub const BINDER_WRITE_READ: u32 = super::iowr(b'b' as u32, 1, 48);
    pub const BINDER_SET_CONTEXT_MGR_EXT: u32 = super::iowr(b'b' as u32, 13, 16); // flat_binder_object
    pub const BINDER_SET_CONTEXT_MGR: u32 = super::io(b'b' as u32, 7);
    pub const BINDER_THREAD_EXIT: u32 = super::io(b'b' as u32, 8);
    pub const BINDER_VERSION: u32 = super::ior(b'b' as u32, 9, 4);
}

pub mod bc {
    //! Outgoing command words (uapi enum, `_IO('c', n)` family;
    //! `sizeof(binder_transaction_data)` = 64 on aarch64,
    //! `sizeof(binder_uintptr_t)` = 8).
    pub const BC_TRANSACTION: u32 = super::iowr(b'c' as u32, 0, 64);
    pub const BC_REPLY: u32 = super::iowr(b'c' as u32, 1, 64);
    pub const BC_FREE_BUFFER: u32 = super::io(b'c' as u32, 3);
    pub const BC_INCREFS: u32 = super::io(b'c' as u32, 4);
    pub const BC_ACQUIRE: u32 = super::io(b'c' as u32, 5);
    pub const BC_RELEASE: u32 = super::io(b'c' as u32, 6);
    pub const BC_DECREFS: u32 = super::io(b'c' as u32, 7);
    pub const BC_INCREFS_DONE: u32 = super::io(b'c' as u32, 8);
    pub const BC_ACQUIRE_DONE: u32 = super::io(b'c' as u32, 9);
    pub const BC_REGISTER: u32 = super::iowr(b'c' as u32, 11, 8);
    pub const BC_REQUEST_DEATH_NOTIFICATION: u32 = super::iowr(b'c' as u32, 14, 16);
    pub const BC_CLEAR_DEATH_NOTIFICATION: u32 = super::iowr(b'c' as u32, 15, 16);
    pub const BC_DEAD_BINDER_DONE: u32 = super::io(b'c' as u32, 16);
}

pub mod br {
    //! Incoming command words (`_IO('r', n)` family).
    pub const BR_NO_ERROR: u32 = super::io(b'r' as u32, 0);
    pub const BR_ATTEMPT_ACQUIRE: u32 = super::io(b'r' as u32, 1);
    pub const BR_FINISHED: u32 = super::io(b'r' as u32, 2);
    pub const BR_TRANSACTION_COMPLETE: u32 = super::io(b'r' as u32, 3);
    pub const BR_DEAD_REPLY: u32 = super::io(b'r' as u32, 5);
    pub const BR_TRANSACTION: u32 = super::io(b'r' as u32, 6);
    pub const BR_REPLY: u32 = super::io(b'r' as u32, 7);
    pub const BR_ACQUIRE: u32 = super::io(b'r' as u32, 8);
    pub const BR_RELEASE: u32 = super::io(b'r' as u32, 9);
    pub const BR_INCREFS: u32 = super::io(b'r' as u32, 11);
    pub const BR_DECREFS: u32 = super::io(b'r' as u32, 13);
    pub const BR_DEAD_BINDER: u32 = super::io(b'r' as u32, 15);
    pub const BR_CLEAR_DEATH_NOTIFICATION_DONE: u32 = super::io(b'r' as u32, 17);
    pub const BR_FAILED_REPLY: u32 = super::io(b'r' as u32, 18);
}

pub mod flat {
    //! `flat_binder_object` header types/flags (uapi).
    pub const TYPE_BINDER: u32 = 0x01; // local: cookie = ptr
    pub const TYPE_HANDLE: u32 = 0x02; // remote: handle = index
    pub const FLAG_PRIV: u32 = 0;
    pub const FLAG_WEAK: u32 = 1 << 1;
}

/// AIDL `Parcel` buffer: little-endian scalars, 4-byte
/// alignment for int32/string-length and 8-byte for int64/
/// binder objects, UTF-16 strings NUL-terminated, object
/// offsets appended after the data section.
#[derive(Default, Debug)]
pub struct Parcel {
    data: Vec<u8>,
    offsets: Vec<u64>, // byte positions of flat_binder_objects
}

impl Parcel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn offsets(&self) -> &[u64] {
        &self.offsets
    }

    fn align(&mut self, to: usize) {
        let pad = (to - (self.data.len() % to)) % to;
        self.data.resize(self.data.len() + pad, 0);
    }

    pub fn write_int32(&mut self, v: i32) {
        self.align(4);
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_int64(&mut self, v: i64) {
        self.align(8);
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    /// AIDL Java/Kotlin String: int32 length (in UTF-16 code
    /// units, -1 for null) then UTF-16LE units + NUL.
    pub fn write_string16(&mut self, s: Option<&str>) {
        match s {
            None => self.write_int32(-1),
            Some(s) => {
                let units: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
                self.write_int32(units.len() as i32 - 1);
                self.align(2);
                for u in units {
                    self.data.extend_from_slice(&u.to_le_bytes());
                }
            }
        }
    }

    /// `flat_binder_object` (8-byte aligned): hdr(type|flags),
    /// binder/handle, cookie, ref count `len`.
    pub fn write_binder(&mut self, handle: u32) {
        self.align(8);
        self.offsets.push(self.data.len() as u64);
        self.data
            .extend_from_slice(&flat::TYPE_HANDLE.to_le_bytes());
        self.data.extend_from_slice(&flat::FLAG_PRIV.to_le_bytes());
        self.data.extend_from_slice(&handle.to_le_bytes());
        self.data.extend_from_slice(&0u32.to_le_bytes()); // union pad
        self.data.extend_from_slice(&0u64.to_le_bytes()); // cookie
        self.data.extend_from_slice(&0u32.to_le_bytes()); // ref_count
        self.data.extend_from_slice(&0u32.to_le_bytes()); // tail pad
    }

    // --- read side -------------------------------------------------
    // (see `ParcelReader`, a top-level type: items may not nest
    // inside `impl` blocks)
}

/// Sequential cursor over a written `Parcel` buffer.
pub struct ParcelReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> ParcelReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    fn align(&mut self, to: usize) {
        self.pos += (to - (self.pos % to)) % to;
    }
    pub fn read_int32(&mut self) -> Option<i32> {
        self.align(4);
        let v = self.buf.get(self.pos..self.pos + 4)?.try_into().ok()?;
        self.pos += 4;
        Some(i32::from_le_bytes(v))
    }
    pub fn read_int64(&mut self) -> Option<i64> {
        self.align(8);
        let v = self.buf.get(self.pos..self.pos + 8)?.try_into().ok()?;
        self.pos += 8;
        Some(i64::from_le_bytes(v))
    }
    pub fn read_string16(&mut self) -> Option<Option<String>> {
        let len = self.read_int32()?;
        if len < 0 {
            return Some(None);
        }
        self.align(2);
        let end = self.pos + (len as usize) * 2;
        let units: Vec<u16> = (self.pos..end)
            .step_by(2)
            .map(|i| u16::from_le_bytes([self.buf[i], self.buf[i + 1]]))
            .collect();
        self.pos = end;
        Some(String::from_utf16(&units).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioctl_words_match_uapi_formula() {
        // _IO('c', 3) = 'c'<<8 | 3
        assert_eq!(bc::BC_FREE_BUFFER, 0x0000_6303);
        // _IOWR('c', 0, 64) = 3<<30 | 64<<16 | 'c'<<8
        assert_eq!(bc::BC_TRANSACTION, 0xc040_6300);
        // _IOWR('b', 1, 48) = 3<<30 | 48<<16 | 'b'<<8 | 1
        assert_eq!(driver::BINDER_WRITE_READ, 0xc030_6201);
        // _IO('r', 5)
        assert_eq!(br::BR_DEAD_REPLY, 0x0000_7205);
    }

    #[test]
    fn parcel_alignment_and_framing() {
        let mut p = Parcel::new();
        p.write_int32(7); // 0..4
        p.write_string16(Some("ab")); // len=2 (excl NUL): 4..8, units 8..14
        p.write_int64(-1); // aligned to 16: 16..24
        assert_eq!(&p.data()[0..4], &7i32.to_le_bytes());
        assert_eq!(&p.data()[4..8], &2i32.to_le_bytes());
        assert_eq!(&p.data()[8..14], b"a\0b\0\0\0");
        assert_eq!(&p.data()[16..24], &(-1i64).to_le_bytes());

        let mut r = ParcelReader::new(p.data());
        assert_eq!(r.read_int32(), Some(7));
        assert_eq!(r.read_string16(), Some(Some("ab".into())));
        assert_eq!(r.read_int64(), Some(-1));
    }

    #[test]
    fn parcel_null_string() {
        let mut p = Parcel::new();
        p.write_string16(None);
        let mut r = ParcelReader::new(p.data());
        assert_eq!(r.read_string16(), Some(None));
    }

    #[test]
    fn parcel_binder_object_records_offset() {
        let mut p = Parcel::new();
        p.write_int32(1); // 0..4
        p.write_binder(5); // aligned to 8
        assert_eq!(p.offsets(), &[8]);
        assert_eq!(&p.data()[8..12], &flat::TYPE_HANDLE.to_le_bytes());
        assert_eq!(&p.data()[16..20], &5u32.to_le_bytes());
    }
}
