use std::collections::BTreeMap;

use crate::taxonomy::{CompilerHint, Endianness, IsaId, WidthClass, ALL_ISAS};
use crate::util::sorted_pair;

use super::dict::DictionaryModel;
use super::markov::MarkovModel;
use super::prologues::ProloguePattern;
use super::trigrams::DiscriminativeTrigramSet;
use super::Models;

fn repeat_patterns(patterns: &[&[u8]], repeats: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..repeats {
        for pattern in patterns {
            out.extend_from_slice(pattern);
        }
    }
    out
}

fn swap_words_32(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for chunk in bytes.chunks(4) {
        if chunk.len() == 4 {
            out.extend(chunk.iter().rev());
        } else {
            out.extend_from_slice(chunk);
        }
    }
    out
}



fn push_u16(out: &mut Vec<u8>, value: u16, endianness: Endianness) {
    match endianness {
        Endianness::Little | Endianness::Indeterminate => out.extend_from_slice(&value.to_le_bytes()),
        Endianness::Big => out.extend_from_slice(&value.to_be_bytes()),
    }
}

fn push_u32(out: &mut Vec<u8>, value: u32, endianness: Endianness) {
    match endianness {
        Endianness::Little | Endianness::Indeterminate => out.extend_from_slice(&value.to_le_bytes()),
        Endianness::Big => out.extend_from_slice(&value.to_be_bytes()),
    }
}

fn next_seed(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    *seed
}

fn default_compiler_hint(isa: IsaId) -> CompilerHint {
    match isa {
        IsaId::X86
        | IsaId::X86_64
        | IsaId::Arm32Le
        | IsaId::Arm32Be
        | IsaId::Thumb2Le
        | IsaId::AArch64Le
        | IsaId::AArch64Be
        | IsaId::Mips32Le
        | IsaId::Mips32Be
        | IsaId::Mips64Le
        | IsaId::Mips64Be
        | IsaId::RiscV32
        | IsaId::RiscV64
        | IsaId::Avr
        | IsaId::Csky
        | IsaId::Hcs12
        | IsaId::MicroBlaze
        | IsaId::Nios2
        | IsaId::PpcVle
        | IsaId::Vax
        | IsaId::Alpha
        | IsaId::Blackfin
        | IsaId::Lanai
        | IsaId::OpenRisc
        | IsaId::Arc
        | IsaId::C166
        | IsaId::Fr30
        | IsaId::I860
        | IsaId::LoongArch
        | IsaId::PaRisc
        | IsaId::Rl78
        | IsaId::SuperH
        | IsaId::TriCore
        | IsaId::Hc11
        | IsaId::Ia64
        | IsaId::M68k
        | IsaId::Msp430
        | IsaId::S12z
        | IsaId::Tic6000
        | IsaId::V850
        | IsaId::Xtensa => CompilerHint::Gcc,
        IsaId::Ppc32Be | IsaId::Ppc64Be | IsaId::S390x | IsaId::CellSpu => CompilerHint::Ibm,
        IsaId::Hexagon => CompilerHint::Qualcomm,
        IsaId::Sparc32Be | IsaId::Sparc64Be => CompilerHint::SunStudio,
        IsaId::Jvm | IsaId::Dalvik | IsaId::Wasm | IsaId::Mod | IsaId::Unknown => CompilerHint::Unknown,
    }
}

fn default_signature(isa: IsaId) -> Option<&'static [u8]> {
    match isa {
        IsaId::X86 => Some(&[0x55, 0x89, 0xe5]),
        IsaId::X86_64 => Some(&[0x55, 0x48, 0x89, 0xe5]),
        IsaId::Arm32Le => Some(&[0x00, 0x48, 0x2d, 0xe9]),
        IsaId::Arm32Be => Some(&[0xe9, 0x2d, 0x48, 0x00]),
        IsaId::Thumb2Le => Some(&[0xf0, 0xb5, 0x82, 0xb0]),
        IsaId::AArch64Le => Some(&[0xfd, 0x7b, 0xbf, 0xa9]),
        IsaId::AArch64Be => Some(&[0xa9, 0xbf, 0x7b, 0xfd]),
        IsaId::Mips32Le => Some(&[0xe0, 0xff, 0xbd, 0x27]),
        IsaId::Mips32Be => Some(&[0x27, 0xbd, 0xff, 0xe0]),
        IsaId::Mips64Le => Some(&[0xe0, 0xff, 0xbd, 0x67]),
        IsaId::Mips64Be => Some(&[0x67, 0xbd, 0xff, 0xe0]),
        IsaId::RiscV32 | IsaId::RiscV64 => Some(&[0x13, 0x01, 0x01, 0xff]),
        IsaId::Ppc32Be => Some(&[0x94, 0x21, 0xff, 0xf0]),
        IsaId::Ppc64Be => Some(&[0xf8, 0x21, 0xff, 0x91]),
        IsaId::Hexagon => Some(&[0x00, 0xc0, 0x9d, 0xa0]),
        IsaId::Sparc32Be | IsaId::Sparc64Be => Some(&[0x9d, 0xe3, 0xbf, 0xa0]),
        IsaId::S390x => Some(&[0xeb, 0xbf, 0xf0, 0x30, 0x00, 0x24]),
        IsaId::Avr => Some(&[0x0f, 0x93, 0x1f, 0x93]),
        IsaId::Csky => Some(&[0xf0, 0x63, 0x00, 0x14]),
        IsaId::Hcs12 => Some(&[0x18, 0xce, 0x12, 0x34]),
        IsaId::Jvm => Some(&[0x2a, 0xb7, 0x00, 0x01]),
        IsaId::MicroBlaze => Some(&[0xb9, 0x00, 0xff, 0xe0]),
        IsaId::Nios2 => Some(&[0xde, 0xff, 0x04, 0x00]),
        IsaId::PpcVle => Some(&[0x18, 0xa6, 0x94, 0x21]),
        IsaId::Vax => Some(&[0x11, 0x5e, 0x9f, 0x00]),
        IsaId::Alpha => Some(&[0x20, 0x00, 0x5e, 0xb7]),
        IsaId::Blackfin => Some(&[0x30, 0x8a, 0x4f, 0xe2]),
        IsaId::Dalvik => Some(&[0x01, 0x10, 0x00, 0x00]),
        IsaId::Lanai => Some(&[0x80, 0x00, 0x04, 0x21]),
        IsaId::OpenRisc => Some(&[0x9c, 0x21, 0xff, 0xf0]),
        IsaId::Wasm => Some(&[0x20, 0x00, 0x41, 0x01, 0x6a, 0x0b]),
        IsaId::Arc => Some(&[0x20, 0x20, 0x00, 0x20]),
        IsaId::C166 => Some(&[0xe6, 0xf4]),
        IsaId::Fr30 => Some(&[0x17, 0x2f, 0x9b, 0x00]),
        IsaId::I860 => Some(&[0x1f, 0x00, 0x00, 0x00]),
        IsaId::LoongArch => Some(&[0xfd, 0x7b, 0xbf, 0x28]),
        IsaId::Mod => Some(&[0x40, 0x10, 0x20, 0x30]),
        IsaId::PaRisc => Some(&[0x37, 0xde, 0xff, 0xf0]),
        IsaId::Rl78 => Some(&[0xfc, 0xc1]),
        IsaId::SuperH => Some(&[0xf0, 0x2f, 0xf6, 0x6e]),
        IsaId::TriCore => Some(&[0x8f, 0x00, 0x20, 0x00]),
        IsaId::CellSpu => Some(&[0x24, 0x00, 0x00, 0x00]),
        IsaId::Hc11 => Some(&[0x8d, 0x00, 0x39]),
        IsaId::Ia64 => Some(&[0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40,
                               0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]),
        IsaId::M68k => Some(&[0x4e, 0x56, 0xff, 0xf0]),
        IsaId::Msp430 => Some(&[0xb0, 0x12, 0x00, 0x10]),
        IsaId::S12z => Some(&[0xb7, 0x00, 0x10, 0x7e]),
        IsaId::Tic6000 => Some(&[0x02, 0x90, 0x00, 0x00]),
        IsaId::V850 => Some(&[0x60, 0x00, 0x7e, 0x00]),
        IsaId::Xtensa => Some(&[0x36, 0x41, 0x00]),
        IsaId::Unknown => None,
    }
}

fn emit_fixed16_synthetic(signature: &[u8], endianness: Endianness, mut seed: u32, words: usize) -> Vec<u8> {
    let target = words * 2;
    let mut out = Vec::with_capacity(target.max(signature.len() * 8));
    while out.len() < target {
        if out.len() % 32 == 0 {
            out.extend_from_slice(signature);
            if out.len() % 2 != 0 {
                out.push((next_seed(&mut seed) & 0xff) as u8);
            }
            continue;
        }
        let s = next_seed(&mut seed);
        let word = 0x8000u16 | ((s as u16) & 0x7fff);
        push_u16(&mut out, word, endianness);
    }
    out.truncate(target);
    out
}

fn emit_fixed32_synthetic(signature: &[u8], endianness: Endianness, mut seed: u32, words: usize) -> Vec<u8> {
    let target = words * 4;
    let mut out = Vec::with_capacity(target.max(signature.len() * 8));
    while out.len() < target {
        if out.len() % 48 == 0 {
            out.extend_from_slice(signature);
            while out.len() % 4 != 0 && out.len() < target {
                out.push((next_seed(&mut seed) & 0xff) as u8);
            }
            continue;
        }
        let s = next_seed(&mut seed);
        let word = 0x0400_0000u32
            | ((s & 0x1f) << 21)
            | (((s >> 5) & 0x1f) << 16)
            | (((s >> 10) & 0x1f) << 11)
            | ((s >> 15) & 0x07ff);
        push_u32(&mut out, word ^ (s.rotate_left(7) & 0x0f00_0000), endianness);
    }
    out.truncate(target);
    out
}

fn emit_mixed_synthetic(signature: &[u8], endianness: Endianness, mut seed: u32, halfwords: usize) -> Vec<u8> {
    let target = halfwords * 2;
    let mut out = Vec::with_capacity(target.max(signature.len() * 8));
    while out.len() < target {
        if out.len() % 40 == 0 {
            out.extend_from_slice(signature);
            if out.len() % 2 != 0 {
                out.push((next_seed(&mut seed) & 0xff) as u8);
            }
            continue;
        }
        let s = next_seed(&mut seed);
        if (s & 0x3) == 0 && out.len() + 4 <= target {
            let word = 0x8000_0000u32 | (s & 0x3fff_ffff);
            push_u32(&mut out, word, endianness);
        } else {
            let word = 0x4000u16 | ((s as u16) & 0x3fff);
            push_u16(&mut out, word, endianness);
        }
    }
    out.truncate(target);
    out
}

fn emit_variable_synthetic(signature: &[u8], endianness: Endianness, mut seed: u32, target: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(target.max(signature.len() * 8));
    while out.len() < target {
        if out.len() % 48 == 0 {
            out.extend_from_slice(signature);
            continue;
        }
        let s = next_seed(&mut seed);
        let opcode = (((s >> 3) as u8) & 0x7f).wrapping_add(1);
        out.push(opcode);
        let length = match (s >> 29) & 0x7 {
            0 | 1 => 1usize,
            2 | 3 => 2usize,
            4 | 5 => 3usize,
            6 => 4usize,
            _ => 5usize,
        };
        let extra = target.saturating_sub(out.len()).min(length.saturating_sub(1));
        let bytes = match endianness {
            Endianness::Big => s.to_be_bytes(),
            Endianness::Little | Endianness::Indeterminate => s.to_le_bytes(),
        };
        for index in 0..extra {
            out.push(bytes[index % 4].wrapping_add(index as u8));
        }
    }
    out.truncate(target);
    out
}

fn emit_vliw_synthetic(signature: &[u8], endianness: Endianness, mut seed: u32, bundle_bytes: usize, bundles: usize) -> Vec<u8> {
    let bundle_bytes = bundle_bytes.max(16);
    let target = bundle_bytes * bundles;
    let lanes = bundle_bytes / 4;
    let mut out = Vec::with_capacity(target.max(signature.len() * 8));
    while out.len() < target {
        if out.len() % (bundle_bytes * 2) == 0 {
            out.extend_from_slice(signature);
            while out.len() % 4 != 0 && out.len() < target {
                out.push((next_seed(&mut seed) & 0xff) as u8);
            }
        }
        for lane in 0..lanes {
            if out.len() + 4 > target {
                break;
            }
            let s = next_seed(&mut seed);
            let word = 0x2000_0000u32 | (((lane as u32) & 0x7) << 24) | (s & 0x00ff_ffff);
            push_u32(&mut out, word, endianness);
        }
    }
    out.truncate(target);
    out
}

fn synthetic_samples_for_isa(isa: IsaId) -> Vec<Vec<u8>> {
    let signature = default_signature(isa).unwrap_or(&[0x13, 0x37, 0x13, 0x37]);
    let base_seed = 0x9e37_79b9u32 ^ ((isa as u32) << 16);
    let endianness = isa.endianness();
    let sample_a = match isa.width_class() {
        WidthClass::Fixed16 => emit_fixed16_synthetic(signature, endianness, base_seed ^ 0xa5a5_5a5a, 256),
        WidthClass::Fixed32 => emit_fixed32_synthetic(signature, endianness, base_seed ^ 0xa5a5_5a5a, 192),
        WidthClass::Mixed16_32 => emit_mixed_synthetic(signature, endianness, base_seed ^ 0xa5a5_5a5a, 320),
        WidthClass::Variable => emit_variable_synthetic(signature, endianness, base_seed ^ 0xa5a5_5a5a, 768),
        WidthClass::Vliw => emit_vliw_synthetic(signature, endianness, base_seed ^ 0xa5a5_5a5a, isa.instruction_width_bytes().unwrap_or(16) as usize, 48),
        WidthClass::Unknown => emit_variable_synthetic(signature, endianness, base_seed ^ 0xa5a5_5a5a, 768),
    };
    let sample_b = match isa.width_class() {
        WidthClass::Fixed16 => emit_fixed16_synthetic(signature, endianness, base_seed ^ 0x5a5a_a5a5, 224),
        WidthClass::Fixed32 => emit_fixed32_synthetic(signature, endianness, base_seed ^ 0x5a5a_a5a5, 176),
        WidthClass::Mixed16_32 => emit_mixed_synthetic(signature, endianness, base_seed ^ 0x5a5a_a5a5, 288),
        WidthClass::Variable => emit_variable_synthetic(signature, endianness, base_seed ^ 0x5a5a_a5a5, 640),
        WidthClass::Vliw => emit_vliw_synthetic(signature, endianness, base_seed ^ 0x5a5a_a5a5, isa.instruction_width_bytes().unwrap_or(16) as usize, 40),
        WidthClass::Unknown => emit_variable_synthetic(signature, endianness, base_seed ^ 0x5a5a_a5a5, 640),
    };
    vec![sample_a, sample_b]
}
fn seed_corpus() -> BTreeMap<IsaId, Vec<Vec<u8>>> {
    let x86_a: &[u8] = &[
        0x55, 0x89, 0xe5, 0x83, 0xec, 0x10, 0x8b, 0x45, 0x08, 0x03, 0x45, 0x0c, 0x89, 0x45,
        0xfc, 0x8b, 0x45, 0xfc, 0xc9, 0xc3,
    ];
    let x86_b: &[u8] = &[
        0x53, 0x83, 0xec, 0x08, 0x8b, 0x5c, 0x24, 0x10, 0xff, 0x53, 0x0c, 0x83, 0xc4, 0x08,
        0x5b, 0xc3,
    ];
    let x86_c: &[u8] = &[
        0x68, 0x34, 0x12, 0x00, 0x00, 0xe8, 0x78, 0x56, 0x34, 0x12, 0x83, 0xc4, 0x04, 0xc3,
    ];

    let x86_64_a: &[u8] = &[
        0x55, 0x48, 0x89, 0xe5, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0x7d, 0xf8, 0x48, 0x89,
        0x75, 0xf0, 0x48, 0x8b, 0x45, 0xf8, 0x48, 0x03, 0x45, 0xf0, 0x48, 0x83, 0xc4, 0x20,
        0x5d, 0xc3,
    ];
    let x86_64_b: &[u8] = &[
        0x48, 0x83, 0xec, 0x08, 0x48, 0x8d, 0x3d, 0x34, 0x12, 0x00, 0x00, 0xe8, 0x78, 0x56,
        0x34, 0x12, 0x48, 0x83, 0xc4, 0x08, 0xc3,
    ];
    let x86_64_c: &[u8] = &[
        0x41, 0x54, 0x55, 0x53, 0x48, 0x83, 0xec, 0x18, 0x48, 0x89, 0xfb, 0x48, 0x8b, 0x07,
        0xff, 0x50, 0x10, 0x48, 0x83, 0xc4, 0x18, 0x5b, 0x5d, 0x41, 0x5c, 0xc3,
    ];

    let arm32_le_a: &[u8] = &[
        0x00, 0x48, 0x2d, 0xe9, 0x0d, 0xb0, 0xa0, 0xe1, 0x10, 0xd0, 0x4d, 0xe2, 0x04, 0x00,
        0x8d, 0xe5, 0x08, 0x10, 0x8d, 0xe5, 0x00, 0x00, 0x9d, 0xe5, 0x04, 0x10, 0x9d, 0xe5,
        0x01, 0x00, 0x80, 0xe0, 0x10, 0xd0, 0x8d, 0xe2, 0x00, 0x48, 0xbd, 0xe8, 0x1e, 0xff,
        0x2f, 0xe1,
    ];
    let arm32_le_b: &[u8] = &[
        0x04, 0xe0, 0x2d, 0xe5, 0x00, 0xe0, 0xa0, 0xe1, 0x00, 0x30, 0x90, 0xe5, 0x03, 0x00,
        0x50, 0xe1, 0x01, 0x00, 0x00, 0x0a, 0x04, 0xe0, 0x9d, 0xe4, 0x1e, 0xff, 0x2f, 0xe1,
    ];

    let thumb2_le_a: &[u8] = &[
        0xf0, 0xb5, 0x82, 0xb0, 0x00, 0xaf, 0x04, 0x46, 0x0d, 0x46, 0x00, 0xf0, 0x04, 0xf8,
        0x02, 0xb0, 0xf0, 0xbd,
    ];
    let thumb2_le_b: &[u8] = &[
        0x2d, 0xe9, 0xf0, 0x41, 0x04, 0x46, 0x0d, 0x46, 0x00, 0x20, 0x00, 0xf0, 0x02, 0xf8,
        0xbd, 0xe8, 0xf0, 0x81,
    ];

    let aarch64_le_a: &[u8] = &[
        0xfd, 0x7b, 0xbf, 0xa9, 0xfd, 0x03, 0x00, 0x91, 0xf3, 0x53, 0x01, 0xa9, 0xf4, 0x03,
        0x00, 0xaa, 0xe0, 0x03, 0x13, 0xaa, 0x00, 0x00, 0x00, 0x94, 0xf3, 0x53, 0x41, 0xa9,
        0xfd, 0x7b, 0xc1, 0xa8, 0xc0, 0x03, 0x5f, 0xd6,
    ];
    let aarch64_le_b: &[u8] = &[
        0xff, 0x43, 0x00, 0xd1, 0xfd, 0x7b, 0x01, 0xa9, 0xfd, 0x03, 0x00, 0x91, 0xe8, 0x03,
        0x00, 0xaa, 0x00, 0x01, 0x00, 0x91, 0xfd, 0x7b, 0x41, 0xa9, 0xff, 0x43, 0x00, 0x91,
        0xc0, 0x03, 0x5f, 0xd6,
    ];

    let mips32_le_a: &[u8] = &[
        0xe0, 0xff, 0xbd, 0x27, 0x1c, 0x00, 0xbf, 0xaf, 0x18, 0x00, 0xbe, 0xaf, 0x25, 0xf0,
        0xa0, 0x03, 0x21, 0xf8, 0xc0, 0x03, 0x1c, 0x00, 0xbf, 0x8f, 0x18, 0x00, 0xbe, 0x8f,
        0x20, 0x00, 0xbd, 0x27, 0x08, 0x00, 0xe0, 0x03, 0x00, 0x00, 0x00, 0x00,
    ];
    let mips32_le_b: &[u8] = &[
        0xf0, 0xff, 0xbd, 0x27, 0x08, 0x00, 0xbf, 0xaf, 0x21, 0x20, 0x80, 0x00, 0x0c, 0x00,
        0x00, 0x00, 0x08, 0x00, 0xbf, 0x8f, 0x10, 0x00, 0xbd, 0x27, 0x08, 0x00, 0xe0, 0x03,
        0x00, 0x00, 0x00, 0x00,
    ];

    let riscv_a: &[u8] = &[
        0x13, 0x01, 0x01, 0xff, 0x23, 0x26, 0x11, 0x00, 0x23, 0x24, 0x81, 0x00, 0x93, 0x07,
        0x05, 0x00, 0x13, 0x85, 0x05, 0x00, 0x83, 0x20, 0xc1, 0x00, 0x03, 0x24, 0x81, 0x00,
        0x13, 0x01, 0x01, 0x01, 0x67, 0x80, 0x00, 0x00,
    ];
    let riscv_b: &[u8] = &[
        0x41, 0x11, 0x06, 0xc6, 0x22, 0xc4, 0x00, 0x45, 0x93, 0x85, 0x05, 0x00, 0x01, 0x45,
        0xb2, 0x40, 0x32, 0x44, 0x41, 0x01, 0x82, 0x80,
    ];

    let ppc32_be_a: &[u8] = &[
        0x94, 0x21, 0xff, 0xf0, 0x7c, 0x08, 0x02, 0xa6, 0x90, 0x01, 0x00, 0x14, 0x93, 0xe1,
        0x00, 0x0c, 0x7c, 0x7f, 0x1b, 0x78, 0x38, 0x00, 0x00, 0x01, 0x80, 0x01, 0x00, 0x14,
        0x7c, 0x08, 0x03, 0xa6, 0x38, 0x21, 0x00, 0x10, 0x4e, 0x80, 0x00, 0x20,
    ];
    let ppc64_be_a: &[u8] = &[
        0xf8, 0x21, 0xff, 0x91, 0x7c, 0x08, 0x02, 0xa6, 0xf8, 0x01, 0x00, 0x80, 0xf8, 0x41,
        0x00, 0x70, 0x7c, 0x7f, 0x1b, 0x78, 0x38, 0x21, 0x00, 0x70, 0xe8, 0x01, 0x00, 0x80,
        0x7c, 0x08, 0x03, 0xa6, 0x4e, 0x80, 0x00, 0x20,
    ];

    let hexagon_a: &[u8] = &[
        0x00, 0xc0, 0x9d, 0xa0, 0x00, 0x40, 0x00, 0x7f, 0x00, 0xc0, 0x00, 0x7f, 0x00, 0x40,
        0x00, 0x7f,
    ];
    let hexagon_b: &[u8] = &[
        0x00, 0x40, 0x00, 0x7f, 0x00, 0x40, 0x00, 0x7f, 0x00, 0xc0, 0x00, 0x7f, 0x00, 0xc0,
        0x9d, 0xa0,
    ];

    let sparc32_be_a: &[u8] = &[
        0x9d, 0xe3, 0xbf, 0xa0, 0xa2, 0x10, 0x20, 0x00, 0xa4, 0x10, 0x20, 0x01, 0x80, 0xa4,
        0xa0, 0x01, 0x81, 0xc7, 0xe0, 0x08, 0x81, 0xe8, 0x00, 0x00,
    ];
    let sparc64_be_a: &[u8] = &[
        0x9d, 0xe3, 0xbf, 0x50, 0xc2, 0x07, 0xbf, 0xf0, 0x82, 0x10, 0x20, 0x01, 0x80, 0xa0,
        0x60, 0x02, 0x81, 0xc7, 0xe0, 0x08, 0x81, 0xe8, 0x00, 0x00,
    ];

    let s390x_a: &[u8] = &[
        0xeb, 0xbf, 0xf0, 0x30, 0x00, 0x24, 0xe3, 0xf0, 0xff, 0x60, 0xff, 0x71, 0xc0, 0xe5,
        0x00, 0x00, 0x00, 0x10, 0x07, 0xfe, 0x07, 0xf4,
    ];
    let s390x_b: &[u8] = &[
        0xa7, 0xf4, 0xff, 0xe0, 0xeb, 0xef, 0xff, 0x90, 0x00, 0x24, 0xc0, 0x10, 0x00, 0x00,
        0x00, 0x08, 0x07, 0xfe,
    ];

    let mut corpus = BTreeMap::new();
    corpus.insert(IsaId::X86, vec![repeat_patterns(&[x86_a, x86_b, x86_c], 16)]);
    corpus.insert(
        IsaId::X86_64,
        vec![repeat_patterns(&[x86_64_a, x86_64_b, x86_64_c], 14)],
    );
    corpus.insert(IsaId::Arm32Le, vec![repeat_patterns(&[arm32_le_a, arm32_le_b], 12)]);
    corpus.insert(IsaId::Arm32Be, vec![swap_words_32(&repeat_patterns(&[arm32_le_a, arm32_le_b], 12))]);
    corpus.insert(IsaId::Thumb2Le, vec![repeat_patterns(&[thumb2_le_a, thumb2_le_b], 18)]);
    corpus.insert(IsaId::AArch64Le, vec![repeat_patterns(&[aarch64_le_a, aarch64_le_b], 14)]);
    corpus.insert(IsaId::AArch64Be, vec![swap_words_32(&repeat_patterns(&[aarch64_le_a, aarch64_le_b], 14))]);
    corpus.insert(IsaId::Mips32Le, vec![repeat_patterns(&[mips32_le_a, mips32_le_b], 14)]);
    corpus.insert(IsaId::Mips32Be, vec![swap_words_32(&repeat_patterns(&[mips32_le_a, mips32_le_b], 14))]);
    corpus.insert(IsaId::Mips64Le, vec![repeat_patterns(&[mips32_le_a, mips32_le_b], 14)]);
    corpus.insert(IsaId::Mips64Be, vec![swap_words_32(&repeat_patterns(&[mips32_le_a, mips32_le_b], 14))]);
    corpus.insert(IsaId::RiscV32, vec![repeat_patterns(&[riscv_a, riscv_b], 18)]);
    corpus.insert(IsaId::RiscV64, vec![repeat_patterns(&[riscv_a, riscv_b], 18)]);
    corpus.insert(IsaId::Ppc32Be, vec![repeat_patterns(&[ppc32_be_a], 18)]);
    corpus.insert(IsaId::Ppc64Be, vec![repeat_patterns(&[ppc64_be_a], 18)]);
    corpus.insert(IsaId::Hexagon, vec![repeat_patterns(&[hexagon_a, hexagon_b], 24)]);
    corpus.insert(IsaId::Sparc32Be, vec![repeat_patterns(&[sparc32_be_a], 20)]);
    corpus.insert(IsaId::Sparc64Be, vec![repeat_patterns(&[sparc64_be_a], 20)]);
    corpus.insert(IsaId::S390x, vec![repeat_patterns(&[s390x_a, s390x_b], 20)]);

    for isa in ALL_ISAS {
        corpus.entry(isa).or_insert_with(|| synthetic_samples_for_isa(isa));
    }

    corpus
}

pub(crate) fn builtin_prologues() -> Vec<ProloguePattern> {
    let mut patterns = Vec::new();

    macro_rules! pat {
        ($isa:expr, $compiler:expr, [$($b:expr),* $(,)?], [$($m:expr),* $(,)?], $w:expr) => {
            patterns.push(ProloguePattern::new(
                &[$($b as u8),*],
                &[$($m as u8),*],
                $isa,
                $compiler,
                $w,
            ));
        };
    }

    pat!(IsaId::X86, CompilerHint::Gcc, [0x55, 0x89, 0xe5], [0xff, 0xff, 0xff], 1.0);
    pat!(IsaId::X86, CompilerHint::Msvc, [0x55, 0x8b, 0xec], [0xff, 0xff, 0xff], 1.0);
    pat!(IsaId::X86_64, CompilerHint::Gcc, [0x55, 0x48, 0x89, 0xe5], [0xff, 0xff, 0xff, 0xff], 1.0);
    pat!(IsaId::X86_64, CompilerHint::Msvc, [0x48, 0x89, 0x5c, 0x24, 0x00], [0xff, 0xff, 0xff, 0xff, 0x00], 0.8);

    pat!(IsaId::Arm32Le, CompilerHint::Gcc, [0x00, 0x48, 0x2d, 0xe9], [0x00, 0x00, 0xff, 0xff], 1.0);
    pat!(IsaId::Arm32Be, CompilerHint::Gcc, [0xe9, 0x2d, 0x48, 0x00], [0xff, 0xff, 0x00, 0x00], 1.0);
    pat!(IsaId::Thumb2Le, CompilerHint::Gcc, [0xf0, 0xb5], [0xff, 0xff], 0.9);
    pat!(IsaId::Thumb2Le, CompilerHint::Gcc, [0x2d, 0xe9, 0xf0, 0x41], [0xff, 0xff, 0xff, 0xff], 1.0);

    pat!(IsaId::AArch64Le, CompilerHint::Gcc, [0xfd, 0x7b, 0x00, 0xa9], [0xff, 0xff, 0x00, 0xff], 1.0);
    pat!(IsaId::AArch64Be, CompilerHint::Gcc, [0xa9, 0x00, 0x7b, 0xfd], [0xff, 0x00, 0xff, 0xff], 1.0);

    pat!(IsaId::Mips32Le, CompilerHint::Gcc, [0x00, 0x00, 0xbd, 0x27], [0x00, 0x00, 0xff, 0xff], 0.9);
    pat!(IsaId::Mips32Be, CompilerHint::Gcc, [0x27, 0xbd, 0x00, 0x00], [0xff, 0xff, 0x00, 0x00], 0.9);
    pat!(IsaId::Mips64Le, CompilerHint::Gcc, [0x00, 0x00, 0xbd, 0x67], [0x00, 0x00, 0xff, 0xff], 0.6);
    pat!(IsaId::Mips64Be, CompilerHint::Gcc, [0x67, 0xbd, 0x00, 0x00], [0xff, 0xff, 0x00, 0x00], 0.6);

    pat!(IsaId::RiscV32, CompilerHint::Gcc, [0x13, 0x01, 0x01, 0xff], [0xff, 0xff, 0xff, 0x00], 1.0);
    pat!(IsaId::RiscV64, CompilerHint::Gcc, [0x13, 0x01, 0x01, 0xff], [0xff, 0xff, 0xff, 0x00], 0.9);

    pat!(IsaId::Ppc32Be, CompilerHint::Gcc, [0x94, 0x21, 0xff, 0x00], [0xff, 0xff, 0xff, 0x00], 1.0);
    pat!(IsaId::Ppc64Be, CompilerHint::Ibm, [0xf8, 0x21, 0xff, 0x00], [0xff, 0xff, 0xff, 0x00], 1.0);

    pat!(IsaId::Hexagon, CompilerHint::Qualcomm, [0x00, 0xc0, 0x9d, 0xa0], [0xff, 0xff, 0xff, 0xff], 1.0);
    pat!(IsaId::Sparc32Be, CompilerHint::SunStudio, [0x9d, 0xe3, 0xbf, 0x00], [0xff, 0xff, 0xff, 0x00], 1.0);
    pat!(IsaId::Sparc64Be, CompilerHint::SunStudio, [0x9d, 0xe3, 0xbf, 0x00], [0xff, 0xff, 0xff, 0x00], 1.0);
    pat!(IsaId::S390x, CompilerHint::Ibm, [0xeb, 0xbf, 0x00, 0x00, 0x00, 0x24], [0xff, 0xff, 0x00, 0x00, 0x00, 0xff], 1.0);

    for isa in ALL_ISAS {
        if patterns.iter().any(|pattern| pattern.isa == isa) {
            continue;
        }
        if let Some(signature) = default_signature(isa) {
            let mask = vec![0xff; signature.len()];
            patterns.push(ProloguePattern::new(
                signature,
                &mask,
                isa,
                default_compiler_hint(isa),
                0.6,
            ));
        }
    }

    patterns
}

pub fn build_builtin_models() -> Models {
    let corpus = seed_corpus();
    let mut markov = BTreeMap::new();
    let mut dictionaries = BTreeMap::new();

    for (&isa, samples) in &corpus {
        markov.insert(isa, MarkovModel::train(samples));
        dictionaries.insert(isa, DictionaryModel::from_samples(samples, 8 * 1024, 1));
    }

    let mut trigram_pairs = BTreeMap::new();
    let isas = corpus.keys().copied().collect::<Vec<_>>();
    for left in 0..isas.len() {
        for right in (left + 1)..isas.len() {
            let isa_a = isas[left];
            let isa_b = isas[right];
            let pair = DiscriminativeTrigramSet::train(
                isa_a,
                &corpus[&isa_a],
                isa_b,
                &corpus[&isa_b],
                32,
            );
            trigram_pairs.insert(sorted_pair(isa_a, isa_b), pair);
        }
    }

    Models {
        markov,
        dictionaries,
        prologues: builtin_prologues(),
        trigram_pairs,
    }
}
