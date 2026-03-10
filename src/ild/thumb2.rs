use crate::taxonomy::{Endianness, IsaId};
use crate::util::read_u16;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct Thumb2Decoder {
    isa: IsaId,
    endianness: Endianness,
}

pub static THUMB2_LE: Thumb2Decoder = Thumb2Decoder {
    isa: IsaId::Thumb2Le,
    endianness: Endianness::Little,
};

impl InstructionLengthDecoder for Thumb2Decoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(2)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(hw1) = read_u16(bytes, self.endianness) else {
            return 0;
        };
        if is_32bit_prefix(hw1) {
            let Some(hw2) = bytes.get(2..4).and_then(|b| read_u16(b, self.endianness)) else {
                return 0;
            };
            if valid_32(hw1, hw2) {
                4
            } else {
                0
            }
        } else if valid_16(hw1) {
            2
        } else {
            0
        }
    }
}

pub fn is_32bit_prefix(hw: u16) -> bool {
    matches!(hw >> 11, 0b11101 | 0b11110 | 0b11111)
}

fn valid_16(hw: u16) -> bool {
    hw != 0 && !is_32bit_prefix(hw)
}

fn valid_32(hw1: u16, hw2: u16) -> bool {
    let top = hw1 >> 11;
    if !matches!(top, 0b11101 | 0b11110 | 0b11111) {
        return false;
    }
    let hw2_top = hw2 >> 14;
    hw2_top != 0 || top == 0b11101
}
