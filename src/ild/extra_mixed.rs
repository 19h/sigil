use crate::taxonomy::{Endianness, IsaId};
use crate::util::read_u16;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct MixedDecoder {
    isa: IsaId,
    endianness: Endianness,
    long_len: u8,
    is_long: fn(u16) -> bool,
    valid_short: fn(u16) -> bool,
    valid_long: fn(u16, &[u8], Endianness) -> bool,
    alignment: usize,
}

impl InstructionLengthDecoder for MixedDecoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(self.alignment)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(hw) = read_u16(bytes, self.endianness) else {
            return 0;
        };
        if (self.is_long)(hw) {
            let len = self.long_len as usize;
            if bytes.len() < len {
                return 0;
            }
            if (self.valid_long)(hw, &bytes[..len], self.endianness) {
                self.long_len
            } else {
                0
            }
        } else if (self.valid_short)(hw) {
            2
        } else {
            0
        }
    }
}

macro_rules! mixed_decoder {
    ($name:ident, $isa:expr, $end:expr, $long:path) => {
        pub static $name: MixedDecoder = MixedDecoder {
            isa: $isa,
            endianness: $end,
            long_len: 4,
            is_long: $long,
            valid_short: valid_short_default,
            valid_long: valid_long_default,
            alignment: 2,
        };
    };
}

fn non_trivial16(word: u16) -> bool {
    word != 0 && word != u16::MAX
}

fn valid_short_default(word: u16) -> bool {
    non_trivial16(word)
}

fn valid_long_default(first: u16, bytes: &[u8], endianness: Endianness) -> bool {
    if bytes.len() < 4 || !non_trivial16(first) {
        return false;
    }
    read_u16(&bytes[2..], endianness)
        .map(non_trivial16)
        .unwrap_or(false)
}

pub fn is_avr_long(hw: u16) -> bool {
    (hw & 0xfe0e) == 0x940c
        || (hw & 0xfe0e) == 0x940e
        || (hw & 0xfe0f) == 0x9000
        || (hw & 0xfe0f) == 0x9200
}

pub fn is_csky_long(hw: u16) -> bool {
    matches!(hw >> 11, 0b11101 | 0b11110 | 0b11111)
}

pub fn is_ppcvle_long(hw: u16) -> bool {
    matches!(hw >> 11, 0b11100 | 0b11101 | 0b11110 | 0b11111) || (hw & 0xf000) == 0x7000
}

pub fn is_blackfin_long(hw: u16) -> bool {
    (hw & 0xe000) == 0xc000
}

pub fn is_arc_long(hw: u16) -> bool {
    matches!(hw >> 11, 0b11100 | 0b11101 | 0b11110 | 0b11111)
}

pub fn is_fr30_long(hw: u16) -> bool {
    matches!(hw >> 12, 0x9 | 0xa | 0xb | 0xc | 0xd)
}

pub fn is_tricore_long(hw: u16) -> bool {
    (hw & 0xc000) == 0x8000 || (hw & 0xf800) == 0xf000
}

pub fn is_msp430_long(hw: u16) -> bool {
    matches!(hw >> 12, 0x4..=0xf)
}

pub fn is_v850_long(hw: u16) -> bool {
    matches!(hw >> 11, 0b11110 | 0b11111) || (hw & 0x0780) == 0x0700
}

mixed_decoder!(AVR, IsaId::Avr, Endianness::Little, is_avr_long);
mixed_decoder!(CSKY, IsaId::Csky, Endianness::Little, is_csky_long);
mixed_decoder!(PPCVLE, IsaId::PpcVle, Endianness::Big, is_ppcvle_long);
mixed_decoder!(BLACKFIN, IsaId::Blackfin, Endianness::Little, is_blackfin_long);
mixed_decoder!(ARC, IsaId::Arc, Endianness::Little, is_arc_long);
mixed_decoder!(FR30, IsaId::Fr30, Endianness::Big, is_fr30_long);
mixed_decoder!(TRICORE, IsaId::TriCore, Endianness::Little, is_tricore_long);
mixed_decoder!(MSP430, IsaId::Msp430, Endianness::Little, is_msp430_long);
mixed_decoder!(V850, IsaId::V850, Endianness::Little, is_v850_long);
