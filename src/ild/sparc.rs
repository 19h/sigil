use crate::taxonomy::{Endianness, IsaId};
use crate::util::read_u32;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct SparcDecoder {
    isa: IsaId,
}

pub static SPARC32_BE: SparcDecoder = SparcDecoder {
    isa: IsaId::Sparc32Be,
};
pub static SPARC64_BE: SparcDecoder = SparcDecoder {
    isa: IsaId::Sparc64Be,
};

impl InstructionLengthDecoder for SparcDecoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(4)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(word) = read_u32(bytes, Endianness::Big) else {
            return 0;
        };
        if is_valid_sparc_word(word) {
            4
        } else {
            0
        }
    }
}

pub fn is_valid_sparc_word(word: u32) -> bool {
    if word == 0 {
        return false;
    }
    let op = word >> 30;
    match op {
        0 => {
            let op2 = (word >> 22) & 0x7;
            matches!(op2, 0 | 2 | 4 | 6 | 7)
        }
        1 => true,
        2 | 3 => true,
        _ => false,
    }
}
