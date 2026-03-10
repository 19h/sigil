use crate::taxonomy::{Endianness, IsaId};
use crate::util::read_u32;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct AArch64Decoder {
    isa: IsaId,
    endianness: Endianness,
}

pub static AARCH64_LE: AArch64Decoder = AArch64Decoder {
    isa: IsaId::AArch64Le,
    endianness: Endianness::Little,
};

pub static AARCH64_BE: AArch64Decoder = AArch64Decoder {
    isa: IsaId::AArch64Be,
    endianness: Endianness::Big,
};

impl InstructionLengthDecoder for AArch64Decoder {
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
        if is_valid_aarch64_word(word) {
            4
        } else {
            0
        }
    }
}

pub fn is_valid_aarch64_word(word: u32) -> bool {
    if word == 0 || word == u32::MAX {
        return false;
    }
    let group = (word >> 25) & 0x0f;
    matches!(
        group,
        0b1000
            | 0b1001
            | 0b1010
            | 0b1011
            | 0b0100
            | 0b0110
            | 0b1100
            | 0b1110
            | 0b0101
            | 0b1101
            | 0b0111
            | 0b1111
    )
}
