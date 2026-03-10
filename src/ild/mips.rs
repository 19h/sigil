use crate::taxonomy::{Endianness, IsaId};
use crate::util::read_u32;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct MipsDecoder {
    isa: IsaId,
    endianness: Endianness,
}

pub static MIPS32_LE: MipsDecoder = MipsDecoder {
    isa: IsaId::Mips32Le,
    endianness: Endianness::Little,
};
pub static MIPS32_BE: MipsDecoder = MipsDecoder {
    isa: IsaId::Mips32Be,
    endianness: Endianness::Big,
};
pub static MIPS64_LE: MipsDecoder = MipsDecoder {
    isa: IsaId::Mips64Le,
    endianness: Endianness::Little,
};
pub static MIPS64_BE: MipsDecoder = MipsDecoder {
    isa: IsaId::Mips64Be,
    endianness: Endianness::Big,
};

impl InstructionLengthDecoder for MipsDecoder {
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
        if is_valid_mips_word(word) {
            4
        } else {
            0
        }
    }
}

pub fn is_valid_mips_word(word: u32) -> bool {
    if word == 0 {
        return false;
    }
    let opcode = (word >> 26) & 0x3f;
    let funct = word & 0x3f;
    let rt = (word >> 16) & 0x1f;

    match opcode {
        0x00 => valid_special_funct(funct),
        0x01 => rt <= 0x1f,
        0x1c => valid_special2_funct(funct),
        0x02..=0x1f | 0x20..=0x3f => true,
        _ => false,
    }
}

fn valid_special_funct(funct: u32) -> bool {
    matches!(
        funct,
        0x00
            | 0x02
            | 0x03
            | 0x04
            | 0x06
            | 0x07
            | 0x08
            | 0x09
            | 0x0a
            | 0x0b
            | 0x0c
            | 0x0d
            | 0x10
            | 0x11
            | 0x12
            | 0x13
            | 0x18
            | 0x19
            | 0x1a
            | 0x1b
            | 0x20
            | 0x21
            | 0x22
            | 0x23
            | 0x24
            | 0x25
            | 0x26
            | 0x27
            | 0x2a
            | 0x2b
            | 0x2d
            | 0x2f
            | 0x30
            | 0x31
            | 0x34
            | 0x3a
            | 0x3b
    )
}

fn valid_special2_funct(funct: u32) -> bool {
    matches!(funct, 0x00 | 0x02 | 0x04 | 0x20 | 0x21 | 0x22 | 0x23 | 0x24 | 0x28 | 0x2a)
}
