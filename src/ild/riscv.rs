use crate::taxonomy::IsaId;
use crate::util::{read_u16, read_u32};

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct RiscVDecoder {
    isa: IsaId,
}

pub static RISCV32: RiscVDecoder = RiscVDecoder { isa: IsaId::RiscV32 };
pub static RISCV64: RiscVDecoder = RiscVDecoder { isa: IsaId::RiscV64 };

impl InstructionLengthDecoder for RiscVDecoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(2)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(hw) = read_u16(bytes, crate::taxonomy::Endianness::Little) else {
            return 0;
        };
        if (hw & 0x3) != 0x3 {
            if valid_compressed(hw) {
                return 2;
            }
            return 0;
        }
        let Some(word) = read_u32(bytes, crate::taxonomy::Endianness::Little) else {
            return 0;
        };
        if valid_word(word) {
            4
        } else {
            0
        }
    }
}

pub fn valid_compressed(hw: u16) -> bool {
    if hw == 0 {
        return false;
    }
    let quadrant = hw & 0x3;
    quadrant != 0x3
}

pub fn valid_word(word: u32) -> bool {
    if word == 0 || word == u32::MAX {
        return false;
    }
    let opcode = word & 0x7f;
    matches!(
        opcode,
        0x03
            | 0x07
            | 0x0f
            | 0x13
            | 0x17
            | 0x1b
            | 0x23
            | 0x27
            | 0x2f
            | 0x33
            | 0x37
            | 0x3b
            | 0x43
            | 0x47
            | 0x4b
            | 0x4f
            | 0x53
            | 0x57
            | 0x5b
            | 0x63
            | 0x67
            | 0x6f
            | 0x73
            | 0x77
            | 0x7b
    )
}
