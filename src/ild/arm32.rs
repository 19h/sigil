use crate::taxonomy::{Endianness, IsaId};
use crate::util::read_u32;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct Arm32Decoder {
    isa: IsaId,
    endianness: Endianness,
}

pub static ARM32_LE: Arm32Decoder = Arm32Decoder {
    isa: IsaId::Arm32Le,
    endianness: Endianness::Little,
};

pub static ARM32_BE: Arm32Decoder = Arm32Decoder {
    isa: IsaId::Arm32Be,
    endianness: Endianness::Big,
};

impl InstructionLengthDecoder for Arm32Decoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(4)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(word) = read_u32(bytes, self.endianness) else {
            return 0;
        };
        if is_valid_arm_word(word) {
            4
        } else {
            0
        }
    }
}

pub fn is_valid_arm_word(word: u32) -> bool {
    if word == 0 || word == u32::MAX {
        return false;
    }
    let cond = (word >> 28) & 0xf;
    let op1 = (word >> 25) & 0x7;

    if cond != 0xf {
        return matches!(op1, 0b000..=0b111);
    }

    matches!(op1, 0b101 | 0b111)
}
