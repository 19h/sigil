use crate::taxonomy::IsaId;
use crate::util::read_u16;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct VariableDecoder {
    isa: IsaId,
    alignment: Option<usize>,
    decode: fn(&[u8]) -> u8,
}

impl InstructionLengthDecoder for VariableDecoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        self.alignment
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        (self.decode)(bytes)
    }
}

macro_rules! variable_decoder {
    ($name:ident, $isa:expr, $alignment:expr, $decode:path) => {
        pub static $name: VariableDecoder = VariableDecoder {
            isa: $isa,
            alignment: $alignment,
            decode: $decode,
        };
    };
}

fn checked_len(need: usize, have: usize) -> u8 {
    if have >= need {
        need as u8
    } else {
        0
    }
}

fn decode_hcs12(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let mut index = 0usize;
    if matches!(bytes[0], 0x18 | 0x1a | 0xcd) {
        index += 1;
        if bytes.len() <= index {
            return 0;
        }
    }
    let opcode = bytes[index];
    let tail = match opcode {
        0x00..=0x3f => 2,
        0x40..=0x7f => 2,
        0x80..=0xbf => 3,
        _ => 4,
    };
    checked_len(index + tail, bytes.len())
}

fn decode_hc11(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let index = if matches!(bytes[0], 0x18 | 0x1a | 0xcd) { 1 } else { 0 };
    if bytes.len() <= index {
        return 0;
    }
    let opcode = bytes[index];
    let tail = match opcode {
        0x00..=0x4f => 1,
        0x50..=0x7f => 2,
        0x80..=0xbf => 2,
        _ => 3,
    };
    checked_len(index + tail, bytes.len())
}

fn decode_jvm(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let op = bytes[0];
    let need = match op {
        0x10 | 0x12 | 0x15..=0x19 | 0x36..=0x3a | 0xa9 | 0xbc => 2,
        0x11 | 0x13 | 0x14 | 0x84 | 0x99..=0xa8 | 0xb2..=0xb8 | 0xbb | 0xbd | 0xc0 | 0xc1
        | 0xc6 | 0xc7 => 3,
        0xc5 => 4,
        0xb9 | 0xba | 0xc8 | 0xc9 => 5,
        0xaa => decode_jvm_tableswitch(bytes) as usize,
        0xab => decode_jvm_lookupswitch(bytes) as usize,
        0xc4 => decode_jvm_wide(bytes) as usize,
        _ => 1,
    };
    checked_len(need, bytes.len())
}

fn decode_jvm_tableswitch(bytes: &[u8]) -> u8 {
    if bytes.len() < 16 {
        return 0;
    }
    let pad = (4 - (1 % 4)) % 4;
    let base = 1 + pad;
    if bytes.len() < base + 12 {
        return 0;
    }
    let low = i32::from_be_bytes([
        bytes[base + 4],
        bytes[base + 5],
        bytes[base + 6],
        bytes[base + 7],
    ]);
    let high = i32::from_be_bytes([
        bytes[base + 8],
        bytes[base + 9],
        bytes[base + 10],
        bytes[base + 11],
    ]);
    if high < low {
        return 0;
    }
    let cases = (high as i64 - low as i64 + 1) as usize;
    let need = base + 12 + cases.saturating_mul(4);
    checked_len(need, bytes.len())
}

fn decode_jvm_lookupswitch(bytes: &[u8]) -> u8 {
    if bytes.len() < 12 {
        return 0;
    }
    let pad = (4 - (1 % 4)) % 4;
    let base = 1 + pad;
    if bytes.len() < base + 8 {
        return 0;
    }
    let npairs = i32::from_be_bytes([
        bytes[base + 4],
        bytes[base + 5],
        bytes[base + 6],
        bytes[base + 7],
    ]);
    if npairs < 0 {
        return 0;
    }
    let need = base + 8 + (npairs as usize).saturating_mul(8);
    checked_len(need, bytes.len())
}

fn decode_jvm_wide(bytes: &[u8]) -> u8 {
    if bytes.len() < 2 {
        return 0;
    }
    let widened = bytes[1];
    let need = if widened == 0x84 { 6 } else { 4 };
    checked_len(need, bytes.len())
}

fn decode_vax(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let op = bytes[0];
    let need = match op {
        0x00..=0x1f => 1,
        0x20..=0x4f => 2,
        0x50..=0x8f => 3,
        _ => 4,
    };
    checked_len(need, bytes.len())
}

fn decode_dalvik(bytes: &[u8]) -> u8 {
    if bytes.len() < 2 {
        return 0;
    }
    let op = bytes[0];
    let need = match op {
        0x00..=0x12 | 0x1d..=0x1e | 0x21 | 0x27 | 0x28 | 0x7b..=0x8f => 2,
        0x13 | 0x15 | 0x16 | 0x19 | 0x1a | 0x1c | 0x1f | 0x20 | 0x22 | 0x23 | 0x29
        | 0x2d..=0x3d | 0x44..=0x6d | 0x90..=0xe2 => 4,
        0x14 | 0x17 | 0x1b | 0x24 | 0x25 | 0x26 | 0x2a | 0x2b | 0x2c | 0x6e..=0x78 | 0xe3..=0xff => 6,
        0x18 => 10,
        _ => 2,
    };
    checked_len(need, bytes.len())
}

fn read_uleb_len(bytes: &[u8], max_bytes: usize) -> Option<usize> {
    let mut used = 0usize;
    for byte in bytes.iter().copied().take(max_bytes) {
        used += 1;
        if (byte & 0x80) == 0 {
            return Some(used);
        }
    }
    None
}

fn read_sleb_len(bytes: &[u8], max_bytes: usize) -> Option<usize> {
    let mut used = 0usize;
    for byte in bytes.iter().copied().take(max_bytes) {
        used += 1;
        let done = (byte & 0x80) == 0;
        if done {
            return Some(used);
        }
    }
    None
}

fn decode_wasm(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let op = bytes[0];
    let need = match op {
        0x02 | 0x03 | 0x04 => {
            if bytes.len() < 2 {
                return 0;
            }
            match bytes[1] {
                0x40 | 0x7f | 0x7e | 0x7d | 0x7c | 0x7b | 0x70 | 0x6f => 2,
                _ => 1 + read_sleb_len(&bytes[1..], 5).unwrap_or(0),
            }
        }
        0x0c | 0x0d | 0x10 | 0x20..=0x24 => 1 + read_uleb_len(&bytes[1..], 5).unwrap_or(0),
        0x11 => {
            let type_len = read_uleb_len(&bytes[1..], 5).unwrap_or(0);
            1 + type_len + usize::from(bytes.get(1 + type_len).is_some())
        }
        0x28..=0x3e => {
            let align_len = read_uleb_len(&bytes[1..], 5).unwrap_or(0);
            let offset_len = read_uleb_len(&bytes[1 + align_len..], 5).unwrap_or(0);
            1 + align_len + offset_len
        }
        0x41 => 1 + read_sleb_len(&bytes[1..], 5).unwrap_or(0),
        0x42 => 1 + read_sleb_len(&bytes[1..], 10).unwrap_or(0),
        0x43 => 5,
        0x44 => 9,
        0xfc | 0xfd => 1 + read_uleb_len(&bytes[1..], 5).unwrap_or(0),
        _ => 1,
    };
    checked_len(need, bytes.len())
}

fn decode_c166(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let op = bytes[0];
    if op == 0xff {
        return 0;
    }
    let need = match op >> 4 {
        0x0..=0x7 => 2,
        0x8..=0xb => 4,
        _ => 4,
    };
    checked_len(need, bytes.len())
}

fn decode_rl78(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let op = bytes[0];
    let need = match op {
        0x61 | 0x71 | 0x72 | 0x73 | 0x74 | 0x75 => 2,
        0x78..=0x7f => 3,
        0x31 | 0x76 | 0x77 => 2,
        0xff => 0,
        _ => 1,
    };
    checked_len(need, bytes.len())
}

fn decode_m68k(bytes: &[u8]) -> u8 {
    let Some(op) = read_u16(bytes, crate::taxonomy::Endianness::Big) else {
        return 0;
    };
    let need = match op {
        0x4e71 | 0x4e75 | 0x4e72 | 0x4e73 | 0x4e74 | 0x4e77 => 2,
        _ if (op >> 12) == 0x6 => {
            if (op & 0x00ff) == 0 {
                4
            } else {
                2
            }
        }
        _ if (op >> 12) == 0x7 => 2,
        _ if (op & 0xffc0) == 0x303c || (op & 0xffc0) == 0x203c => 4,
        _ if (op & 0xff00) == 0x4e00 => 2,
        _ => 2,
    };
    checked_len(need, bytes.len())
}

fn decode_s12z(bytes: &[u8]) -> u8 {
    if bytes.len() < 2 {
        return 0;
    }
    let need = if matches!(bytes[0], 0x18 | 0x1a | 0x27 | 0x4b | 0x5b) { 4 } else { 2 };
    checked_len(need, bytes.len())
}

fn decode_xtensa(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let op = bytes[0];
    if op == 0xff {
        return 0;
    }
    let need = if matches!(op & 0x0f, 0x0 | 0x1 | 0x8 | 0x9 | 0xc | 0xd) { 3 } else { 2 };
    checked_len(need, bytes.len())
}

fn decode_mod(bytes: &[u8]) -> u8 {
    if bytes.is_empty() {
        return 0;
    }
    let op = bytes[0];
    if op == 0xff {
        return 0;
    }
    let need = match op >> 6 {
        0b00 => 1,
        0b01 => 2,
        0b10 => 3,
        _ => 4,
    };
    checked_len(need, bytes.len())
}

variable_decoder!(HCS12, IsaId::Hcs12, Some(1), decode_hcs12);
variable_decoder!(JVM, IsaId::Jvm, Some(1), decode_jvm);
variable_decoder!(VAX, IsaId::Vax, Some(1), decode_vax);
variable_decoder!(DALVIK, IsaId::Dalvik, Some(2), decode_dalvik);
variable_decoder!(WASM, IsaId::Wasm, Some(1), decode_wasm);
variable_decoder!(C166, IsaId::C166, Some(1), decode_c166);
variable_decoder!(RL78, IsaId::Rl78, Some(1), decode_rl78);
variable_decoder!(HC11, IsaId::Hc11, Some(1), decode_hc11);
variable_decoder!(M68K, IsaId::M68k, Some(2), decode_m68k);
variable_decoder!(S12Z, IsaId::S12z, Some(2), decode_s12z);
variable_decoder!(XTENSA, IsaId::Xtensa, Some(1), decode_xtensa);
variable_decoder!(MOD, IsaId::Mod, Some(1), decode_mod);
