pub mod aarch64;
pub mod arm32;
pub mod extra_fixed;
pub mod extra_mixed;
pub mod extra_variable;
pub mod hexagon;
pub mod mips;
pub mod ppc;
pub mod riscv;
pub mod s390;
pub mod sparc;
pub mod thumb2;
pub mod x86;

use crate::taxonomy::IsaId;
use crate::util::variance;

#[derive(Debug, Clone, Copy)]
pub struct ValidationResult {
    pub valid_insn_count: u32,
    pub invalid_insn_count: u32,
    pub validity_rate: f32,
    pub avg_insn_length: f32,
    pub length_variance: f32,
    pub convergence_offset: u16,
}

impl ValidationResult {
    pub fn score(self) -> f32 {
        self.validity_rate
    }
}

pub trait InstructionLengthDecoder: Send + Sync {
    fn isa(&self) -> IsaId;
    fn decode_length(&self, bytes: &[u8]) -> u8;
    fn fixed_alignment(&self) -> Option<usize> {
        None
    }
    fn max_alignment_probe(&self) -> usize {
        self.fixed_alignment().unwrap_or(4)
    }
    fn validate_block(&self, block: &[u8]) -> ValidationResult {
        scan_block_with_decoder(self, block)
    }
}

pub fn decoder_for(isa: IsaId) -> &'static dyn InstructionLengthDecoder {
    match isa {
        IsaId::X86 => &x86::X86_32,
        IsaId::X86_64 => &x86::X86_64,
        IsaId::Arm32Le => &arm32::ARM32_LE,
        IsaId::Arm32Be => &arm32::ARM32_BE,
        IsaId::Thumb2Le => &thumb2::THUMB2_LE,
        IsaId::AArch64Le => &aarch64::AARCH64_LE,
        IsaId::AArch64Be => &aarch64::AARCH64_BE,
        IsaId::Mips32Le => &mips::MIPS32_LE,
        IsaId::Mips32Be => &mips::MIPS32_BE,
        IsaId::Mips64Le => &mips::MIPS64_LE,
        IsaId::Mips64Be => &mips::MIPS64_BE,
        IsaId::RiscV32 => &riscv::RISCV32,
        IsaId::RiscV64 => &riscv::RISCV64,
        IsaId::Ppc32Be => &ppc::PPC32_BE,
        IsaId::Ppc64Be => &ppc::PPC64_BE,
        IsaId::Hexagon => &hexagon::HEXAGON,
        IsaId::Sparc32Be => &sparc::SPARC32_BE,
        IsaId::Sparc64Be => &sparc::SPARC64_BE,
        IsaId::S390x => &s390::S390X,
        IsaId::Avr => &extra_mixed::AVR,
        IsaId::Csky => &extra_mixed::CSKY,
        IsaId::Hcs12 => &extra_variable::HCS12,
        IsaId::Jvm => &extra_variable::JVM,
        IsaId::MicroBlaze => &extra_fixed::MICROBLAZE,
        IsaId::Nios2 => &extra_fixed::NIOS2,
        IsaId::PpcVle => &extra_mixed::PPCVLE,
        IsaId::Vax => &extra_variable::VAX,
        IsaId::Alpha => &extra_fixed::ALPHA,
        IsaId::Blackfin => &extra_mixed::BLACKFIN,
        IsaId::Dalvik => &extra_variable::DALVIK,
        IsaId::Lanai => &extra_fixed::LANAI,
        IsaId::OpenRisc => &extra_fixed::OPENRISC,
        IsaId::Wasm => &extra_variable::WASM,
        IsaId::Arc => &extra_mixed::ARC,
        IsaId::C166 => &extra_variable::C166,
        IsaId::Fr30 => &extra_mixed::FR30,
        IsaId::I860 => &extra_fixed::I860,
        IsaId::LoongArch => &extra_fixed::LOONGARCH,
        IsaId::Mod => &extra_variable::MOD,
        IsaId::PaRisc => &extra_fixed::PARISC,
        IsaId::Rl78 => &extra_variable::RL78,
        IsaId::SuperH => &extra_fixed::SUPERH,
        IsaId::TriCore => &extra_mixed::TRICORE,
        IsaId::CellSpu => &extra_fixed::CELLSPU,
        IsaId::Hc11 => &extra_variable::HC11,
        IsaId::Ia64 => &extra_fixed::IA64,
        IsaId::M68k => &extra_variable::M68K,
        IsaId::Msp430 => &extra_mixed::MSP430,
        IsaId::S12z => &extra_variable::S12Z,
        IsaId::Tic6000 => &extra_fixed::TIC6000,
        IsaId::V850 => &extra_mixed::V850,
        IsaId::Xtensa => &extra_variable::XTENSA,
        IsaId::Unknown => &x86::X86_32,
    }
}

pub fn scan_block_with_decoder<D: InstructionLengthDecoder + ?Sized>(
    decoder: &D,
    block: &[u8],
) -> ValidationResult {
    if block.is_empty() {
        return ValidationResult {
            valid_insn_count: 0,
            invalid_insn_count: 0,
            validity_rate: 0.0,
            avg_insn_length: 0.0,
            length_variance: 0.0,
            convergence_offset: 0,
        };
    }

    let alignment = decoder.max_alignment_probe().max(1).min(16);
    let mut best = ValidationResult {
        valid_insn_count: 0,
        invalid_insn_count: u32::MAX,
        validity_rate: 0.0,
        avg_insn_length: 0.0,
        length_variance: 0.0,
        convergence_offset: 0,
    };

    for offset in 0..alignment {
        let mut cursor = offset;
        let mut valid = 0u32;
        let mut invalid = 0u32;
        let mut lengths = Vec::new();
        while cursor < block.len() {
            let len = decoder.decode_length(&block[cursor..]) as usize;
            if len == 0 || cursor + len > block.len() {
                invalid += 1;
                cursor += decoder.fixed_alignment().unwrap_or(1).max(1);
                continue;
            }
            valid += 1;
            lengths.push(len as f32);
            cursor += len;
        }
        let total = valid + invalid;
        let validity_rate = if total == 0 {
            0.0
        } else {
            valid as f32 / total as f32
        };
        let avg_insn_length = if lengths.is_empty() {
            0.0
        } else {
            lengths.iter().sum::<f32>() / lengths.len() as f32
        };
        let length_variance = variance(&lengths);
        let result = ValidationResult {
            valid_insn_count: valid,
            invalid_insn_count: invalid,
            validity_rate,
            avg_insn_length,
            length_variance,
            convergence_offset: offset as u16,
        };
        if result.validity_rate > best.validity_rate
            || ((result.validity_rate - best.validity_rate).abs() < f32::EPSILON
                && result.valid_insn_count > best.valid_insn_count)
        {
            best = result;
        }
    }

    best
}
