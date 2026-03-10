use crate::taxonomy::IsaId;

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct S390Decoder;

pub static S390X: S390Decoder = S390Decoder;

impl InstructionLengthDecoder for S390Decoder {
    fn isa(&self) -> IsaId {
        IsaId::S390x
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(2)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(&opcode) = bytes.first() else {
            return 0;
        };
        match opcode {
            0x00..=0x3f => {
                if bytes.len() >= 2 && (opcode != 0 || bytes[1] != 0) {
                    2
                } else {
                    0
                }
            }
            0x40..=0xbf => {
                if bytes.len() >= 4 {
                    4
                } else {
                    0
                }
            }
            0xc0..=0xff => {
                if bytes.len() >= 6 {
                    6
                } else {
                    0
                }
            }
        }
    }
}
