use crate::taxonomy::{Endianness, IsaId};
use crate::util::{read_u16, read_u32};

use super::InstructionLengthDecoder;

#[derive(Debug, Clone, Copy)]
pub struct Fixed16Decoder {
    isa: IsaId,
    endianness: Endianness,
    validator: fn(u16) -> bool,
    alignment: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Fixed32Decoder {
    isa: IsaId,
    endianness: Endianness,
    validator: fn(u32) -> bool,
    alignment: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct FixedBundleDecoder {
    isa: IsaId,
    width: usize,
    validator: fn(&[u8]) -> bool,
    alignment: usize,
}

impl InstructionLengthDecoder for Fixed16Decoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(self.alignment)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(word) = read_u16(bytes, self.endianness) else {
            return 0;
        };
        if (self.validator)(word) {
            2
        } else {
            0
        }
    }
}

impl InstructionLengthDecoder for Fixed32Decoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(self.alignment)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        let Some(word) = read_u32(bytes, self.endianness) else {
            return 0;
        };
        if (self.validator)(word) {
            4
        } else {
            0
        }
    }
}

impl InstructionLengthDecoder for FixedBundleDecoder {
    fn isa(&self) -> IsaId {
        self.isa
    }

    fn fixed_alignment(&self) -> Option<usize> {
        Some(self.alignment)
    }

    fn decode_length(&self, bytes: &[u8]) -> u8 {
        if bytes.len() < self.width {
            return 0;
        }
        if (self.validator)(&bytes[..self.width]) {
            self.width as u8
        } else {
            0
        }
    }
}

macro_rules! fixed16_decoder {
    ($name:ident, $isa:expr, $end:expr, $validator:path) => {
        pub static $name: Fixed16Decoder = Fixed16Decoder {
            isa: $isa,
            endianness: $end,
            validator: $validator,
            alignment: 2,
        };
    };
}

macro_rules! fixed32_decoder {
    ($name:ident, $isa:expr, $end:expr, $validator:path) => {
        pub static $name: Fixed32Decoder = Fixed32Decoder {
            isa: $isa,
            endianness: $end,
            validator: $validator,
            alignment: 4,
        };
    };
}

fn non_trivial16(word: u16) -> bool {
    word != 0 && word != u16::MAX
}

fn non_trivial32(word: u32) -> bool {
    word != 0 && word != u32::MAX
}

fn bytes_not_degenerate(bytes: &[u8]) -> bool {
    let all_zero = bytes.iter().all(|&b| b == 0);
    let all_ff = bytes.iter().all(|&b| b == 0xff);
    !(all_zero || all_ff)
}

pub fn valid_superh_word(word: u16) -> bool {
    non_trivial16(word) && ((word >> 12) != 0x0 || (word & 0x0f00) != 0)
}

pub fn valid_microblaze_word(word: u32) -> bool {
    let op = (word >> 26) & 0x3f;
    non_trivial32(word) && !matches!(op, 0x3f)
}

pub fn valid_nios2_word(word: u32) -> bool {
    let op = word & 0x3f;
    non_trivial32(word) && (!matches!(op, 0x3f) || ((word >> 6) & 0x03ff_ffff) != 0)
}

pub fn valid_alpha_word(word: u32) -> bool {
    let op = (word >> 26) & 0x3f;
    non_trivial32(word) && op != 0x3f
}

pub fn valid_lanai_word(word: u32) -> bool {
    let op = (word >> 26) & 0x3f;
    non_trivial32(word) && !matches!(op, 0x00 | 0x3f)
}

pub fn valid_openrisc_word(word: u32) -> bool {
    let op = (word >> 26) & 0x3f;
    non_trivial32(word) && op < 0x3e
}

pub fn valid_i860_word(word: u32) -> bool {
    let op = (word >> 26) & 0x3f;
    non_trivial32(word) && op != 0 && op != 0x3f
}

pub fn valid_loongarch_word(word: u32) -> bool {
    let op = word >> 26;
    non_trivial32(word) && !matches!(op, 0x00 | 0x3f)
}

pub fn valid_parisc_word(word: u32) -> bool {
    let op = word >> 26;
    non_trivial32(word) && !matches!(op, 0x00 | 0x3f)
}

pub fn valid_cellspu_word(word: u32) -> bool {
    let op = (word >> 25) & 0x7f;
    non_trivial32(word) && !matches!(op, 0x00 | 0x7f)
}

pub fn valid_tic6000_word(word: u32) -> bool {
    let op = (word >> 25) & 0x7f;
    non_trivial32(word) && !matches!(op, 0x00 | 0x7f)
}

pub fn valid_ia64_bundle(bytes: &[u8]) -> bool {
    bytes.len() >= 16 && bytes_not_degenerate(bytes) && (bytes[0] & 0x1f) <= 0x1f
}

fixed16_decoder!(SUPERH, IsaId::SuperH, Endianness::Little, valid_superh_word);
fixed32_decoder!(MICROBLAZE, IsaId::MicroBlaze, Endianness::Little, valid_microblaze_word);
fixed32_decoder!(NIOS2, IsaId::Nios2, Endianness::Little, valid_nios2_word);
fixed32_decoder!(ALPHA, IsaId::Alpha, Endianness::Little, valid_alpha_word);
fixed32_decoder!(LANAI, IsaId::Lanai, Endianness::Big, valid_lanai_word);
fixed32_decoder!(OPENRISC, IsaId::OpenRisc, Endianness::Big, valid_openrisc_word);
fixed32_decoder!(I860, IsaId::I860, Endianness::Little, valid_i860_word);
fixed32_decoder!(LOONGARCH, IsaId::LoongArch, Endianness::Little, valid_loongarch_word);
fixed32_decoder!(PARISC, IsaId::PaRisc, Endianness::Big, valid_parisc_word);
fixed32_decoder!(CELLSPU, IsaId::CellSpu, Endianness::Big, valid_cellspu_word);
fixed32_decoder!(TIC6000, IsaId::Tic6000, Endianness::Little, valid_tic6000_word);

pub static IA64: FixedBundleDecoder = FixedBundleDecoder {
    isa: IsaId::Ia64,
    width: 16,
    validator: valid_ia64_bundle,
    alignment: 16,
};
