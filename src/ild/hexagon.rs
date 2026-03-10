use crate::taxonomy::{Endianness, IsaId};
use crate::util::read_u32;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct HexagonDecoder;

pub static HEXAGON: HexagonDecoder = HexagonDecoder;

impl InstructionLengthDecoder for HexagonDecoder {
    fn isa(&self) -> IsaId {
        IsaId::Hexagon
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(4)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(word) = read_u32(bytes, Endianness::Little) else {
            return 0;
        };
        if is_valid_hexagon_word(word) {
            4
        } else {
            0
        }
    }
}

pub fn is_valid_hexagon_word(word: u32) -> bool {
    if word == 0 {
        return false;
    }
    let parse_bits = (word >> 14) & 0x3;
    parse_bits != 0b10
}
