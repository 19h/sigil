use crate::taxonomy::{Endianness, IsaId};
use crate::util::read_u32;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct PpcDecoder {
    isa: IsaId,
    endianness: Endianness,
}

pub static PPC32_BE: PpcDecoder = PpcDecoder {
    isa: IsaId::Ppc32Be,
    endianness: Endianness::Big,
};
pub static PPC64_BE: PpcDecoder = PpcDecoder {
    isa: IsaId::Ppc64Be,
    endianness: Endianness::Big,
};

impl InstructionLengthDecoder for PpcDecoder {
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
        if is_valid_ppc_word(word) {
            4
        } else {
            0
        }
    }
}

pub fn is_valid_ppc_word(word: u32) -> bool {
    if word == 0 || word == u32::MAX {
        return false;
    }
    let major = word >> 26;
    !matches!(major, 0 | 1 | 4 | 5 | 6 | 9 | 22 | 30)
}
