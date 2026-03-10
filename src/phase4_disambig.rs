
use crate::ild::{aarch64, arm32, decoder_for, hexagon, mips, ppc, riscv, sparc};
use crate::models::Models;
use crate::phase3_validation::ValidationScore;
use crate::taxonomy::{Endianness, IsaId, WidthClass};
use crate::util::{
    benford_distribution, clamp01, first_digit, histogram_to_distribution, kl_divergence, read_u16,
    read_u32, sign_extend,
};

#[derive(Debug, Clone, Copy)]
pub struct ImmediateProfile {
    pub benford_deviation: f32,
    pub small_imm_fraction: f32,
    pub power_of_2_fraction: f32,
    pub zero_fraction: f32,
    pub sample_count: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct DisambiguationScore {
    pub isa: IsaId,
    pub trigram_evidence: f32,
    pub immediate: ImmediateProfile,
    pub immediate_score: f32,
    pub bit_density_score: f32,
    pub score: f32,
}

pub fn disambiguate(
    models: &Models,
    block: &[u8],
    validated: &[ValidationScore],
) -> Vec<DisambiguationScore> {
    let mut candidates = validated.iter().take(2).copied().collect::<Vec<_>>();
    if candidates.len() < 2 {
        return candidates
            .into_iter()
            .map(|candidate| {
                let immediate = immediate_profile_for_isa(candidate.isa, block);
                let immediate_score = plausibility_score(immediate);
                let bit_density_score = targeted_bit_density_score(candidate.isa, block);
                DisambiguationScore {
                    isa: candidate.isa,
                    trigram_evidence: 0.0,
                    immediate,
                    immediate_score,
                    bit_density_score,
                    score: 0.50 * candidate.score + 0.20 * immediate_score + 0.30 * bit_density_score,
                }
            })
            .collect();
    }

    candidates.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    let isa_a = candidates[0].isa;
    let isa_b = candidates[1].isa;

    let trigram_pair = models.trigram_pair(isa_a, isa_b);
    let mut out = Vec::with_capacity(candidates.len());

    for candidate in candidates {
        let immediate = immediate_profile_for_isa(candidate.isa, block);
        let immediate_score = plausibility_score(immediate);
        let bit_density_score = targeted_bit_density_score(candidate.isa, block);
        let trigram_evidence = trigram_support(trigram_pair, candidate.isa, block);
        let score =
            0.40 * candidate.score + 0.35 * trigram_evidence + 0.10 * immediate_score + 0.15 * bit_density_score;
        out.push(DisambiguationScore {
            isa: candidate.isa,
            trigram_evidence,
            immediate,
            immediate_score,
            bit_density_score,
            score,
        });
    }

    out.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    out
}

fn trigram_support(
    pair: Option<&crate::models::DiscriminativeTrigramSet>,
    isa: IsaId,
    block: &[u8],
) -> f32 {
    let Some(pair) = pair else {
        return 0.5;
    };
    let signed = pair.normalized_pair_score(block);
    let score = if isa == pair.isa_a {
        0.5 + 0.5 * signed
    } else if isa == pair.isa_b {
        0.5 - 0.5 * signed
    } else {
        0.5
    };
    clamp01(score)
}

pub fn immediate_profile_for_isa(isa: IsaId, block: &[u8]) -> ImmediateProfile {
    let values = extract_immediates(isa, block);
    if values.is_empty() {
        return ImmediateProfile {
            benford_deviation: 1.0,
            small_imm_fraction: 0.0,
            power_of_2_fraction: 0.0,
            zero_fraction: 0.0,
            sample_count: 0,
        };
    }

    let mut leading_hist = [0u32; 9];
    let mut small = 0u32;
    let mut powers = 0u32;
    let mut zeros = 0u32;

    for &value in &values {
        let magnitude = value.unsigned_abs();
        if magnitude == 0 {
            zeros += 1;
        }
        if magnitude <= 127 {
            small += 1;
        }
        if magnitude.is_power_of_two() && magnitude != 0 {
            powers += 1;
        }
        if let Some(digit) = first_digit(magnitude) {
            if (1..=9).contains(&digit) {
                leading_hist[digit - 1] += 1;
            }
        }
    }

    let observed = histogram_to_distribution(&leading_hist);
    let benford = benford_distribution();
    let benford_deviation = kl_divergence(&observed, &benford);

    let total = values.len() as f32;
    ImmediateProfile {
        benford_deviation,
        small_imm_fraction: small as f32 / total,
        power_of_2_fraction: powers as f32 / total,
        zero_fraction: zeros as f32 / total,
        sample_count: values.len().min(u32::MAX as usize) as u32,
    }
}

fn plausibility_score(profile: ImmediateProfile) -> f32 {
    if profile.sample_count == 0 {
        return 0.5;
    }
    let benford_score = 1.0 - (profile.benford_deviation / 1.3).min(1.0);
    let small_score = if (0.10..=0.85).contains(&profile.small_imm_fraction) {
        1.0
    } else if profile.small_imm_fraction < 0.10 {
        profile.small_imm_fraction / 0.10
    } else {
        1.0 - ((profile.small_imm_fraction - 0.85) / 0.15).min(1.0)
    };
    let power_score = if profile.power_of_2_fraction <= 0.40 {
        1.0 - (profile.power_of_2_fraction - 0.10).abs() / 0.30
    } else {
        0.0
    }
    .max(0.0);
    let zero_score = if profile.zero_fraction <= 0.50 {
        1.0 - (profile.zero_fraction - 0.12).abs() / 0.38
    } else {
        0.0
    }
    .max(0.0);

    clamp01(0.35 * benford_score + 0.30 * small_score + 0.15 * power_score + 0.20 * zero_score)
}

pub fn targeted_bit_density_score(isa: IsaId, block: &[u8]) -> f32 {
    match isa {
        IsaId::Arm32Le => arm32_targeted_score(block, Endianness::Little),
        IsaId::Arm32Be => arm32_targeted_score(block, Endianness::Big),
        IsaId::AArch64Le => aarch64_targeted_score(block, Endianness::Little),
        IsaId::AArch64Be => aarch64_targeted_score(block, Endianness::Big),
        IsaId::Mips32Le | IsaId::Mips64Le => mips_targeted_score(block, Endianness::Little),
        IsaId::Mips32Be | IsaId::Mips64Be => mips_targeted_score(block, Endianness::Big),
        IsaId::RiscV32 | IsaId::RiscV64 => riscv_targeted_score(block),
        IsaId::Ppc32Be | IsaId::Ppc64Be => ppc_targeted_score(block),
        IsaId::Hexagon => hexagon_targeted_score(block),
        IsaId::Sparc32Be | IsaId::Sparc64Be => sparc_targeted_score(block),
        IsaId::X86 | IsaId::X86_64 => x86_targeted_score(block),
        IsaId::Thumb2Le => thumb2_targeted_score(block),
        IsaId::S390x => s390_targeted_score(block),
        IsaId::Unknown => 0.0,
        _ => generic_targeted_score(isa, block),
    }
}

fn arm32_targeted_score(block: &[u8], endianness: Endianness) -> f32 {
    let mut total = 0u32;
    let mut valid = 0u32;
    let mut cond_not_f = 0u32;
    let mut branch_like = 0u32;
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, endianness) else {
            continue;
        };
        total += 1;
        if arm32::is_valid_arm_word(word) {
            valid += 1;
        }
        if ((word >> 28) & 0x0f) != 0x0f {
            cond_not_f += 1;
        }
        if ((word >> 25) & 0x7) == 0b101 {
            branch_like += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    let valid_rate = valid as f32 / total as f32;
    let cond_rate = cond_not_f as f32 / total as f32;
    let branch_rate = branch_like as f32 / total as f32;
    clamp01(0.65 * valid_rate + 0.25 * cond_rate + 0.10 * (1.0 - (branch_rate - 0.10).abs()))
}

fn aarch64_targeted_score(block: &[u8], endianness: Endianness) -> f32 {
    let mut total = 0u32;
    let mut valid = 0u32;
    let mut cond_f_nibble = 0u32;
    let mut stp_ldp = 0u32;
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, endianness) else {
            continue;
        };
        total += 1;
        if aarch64::is_valid_aarch64_word(word) {
            valid += 1;
        }
        if ((word >> 28) & 0x0f) == 0x0f {
            cond_f_nibble += 1;
        }
        if (word & 0xffc003e0) == 0xa90003e0 || (word & 0xffc003e0) == 0xa94003e0 {
            stp_ldp += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    let valid_rate = valid as f32 / total as f32;
    let nibble_rate = cond_f_nibble as f32 / total as f32;
    let stp_rate = stp_ldp as f32 / total as f32;
    clamp01(0.70 * valid_rate + 0.15 * nibble_rate + 0.15 * (stp_rate / 0.20).min(1.0))
}

fn mips_targeted_score(block: &[u8], endianness: Endianness) -> f32 {
    let mut total = 0u32;
    let mut valid = 0u32;
    let mut low_opcode = 0u32;
    let mut branch_jump = 0u32;
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, endianness) else {
            continue;
        };
        total += 1;
        if mips::is_valid_mips_word(word) {
            valid += 1;
        }
        let major = word >> 26;
        if major <= 0x1f {
            low_opcode += 1;
        }
        if matches!(major, 0x01..=0x07) {
            branch_jump += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    let valid_rate = valid as f32 / total as f32;
    let opcode_rate = low_opcode as f32 / total as f32;
    let branch_rate = branch_jump as f32 / total as f32;
    clamp01(0.65 * valid_rate + 0.20 * opcode_rate + 0.15 * (1.0 - (branch_rate - 0.08).abs()))
}

fn ppc_targeted_score(block: &[u8]) -> f32 {
    let mut total = 0u32;
    let mut valid = 0u32;
    let mut stwu = 0u32;
    let mut mflr = 0u32;
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, Endianness::Big) else {
            continue;
        };
        total += 1;
        if ppc::is_valid_ppc_word(word) {
            valid += 1;
        }
        if (word & 0xffff0000) == 0x94210000 || (word & 0xffff0000) == 0xf8210000 {
            stwu += 1;
        }
        if word == 0x7c0802a6 {
            mflr += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    clamp01(
        0.65 * (valid as f32 / total as f32)
            + 0.20 * (stwu as f32 / total as f32 / 0.15).min(1.0)
            + 0.15 * (mflr as f32 / total as f32 / 0.08).min(1.0),
    )
}

fn riscv_targeted_score(block: &[u8]) -> f32 {
    let mut total_units = 0u32;
    let mut valid_units = 0u32;
    let mut compressed = 0u32;
    let mut jalr_ret = 0u32;
    let mut offset = 0usize;
    while offset + 2 <= block.len() {
        let Some(hw) = read_u16(&block[offset..], Endianness::Little) else {
            break;
        };
        total_units += 1;
        if (hw & 0x3) != 0x3 {
            if riscv::valid_compressed(hw) {
                valid_units += 1;
                compressed += 1;
            }
            offset += 2;
            continue;
        }
        if offset + 4 > block.len() {
            break;
        }
        let Some(word) = read_u32(&block[offset..], Endianness::Little) else {
            break;
        };
        if riscv::valid_word(word) {
            valid_units += 1;
            if word == 0x0000_8067 {
                jalr_ret += 1;
            }
        }
        offset += 4;
    }
    if total_units == 0 {
        return 0.0;
    }
    let valid_rate = valid_units as f32 / total_units as f32;
    let compressed_rate = compressed as f32 / total_units as f32;
    let ret_rate = jalr_ret as f32 / total_units as f32;
    clamp01(0.65 * valid_rate + 0.20 * compressed_rate + 0.15 * (ret_rate / 0.10).min(1.0))
}

fn hexagon_targeted_score(block: &[u8]) -> f32 {
    let mut total = 0u32;
    let mut valid = 0u32;
    let mut parse_non_two = 0u32;
    let mut packet_end = 0u32;
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, Endianness::Little) else {
            continue;
        };
        total += 1;
        if hexagon::is_valid_hexagon_word(word) {
            valid += 1;
        }
        let parse = (word >> 14) & 0x3;
        if parse != 0b10 {
            parse_non_two += 1;
        }
        if parse == 0b11 {
            packet_end += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    let valid_rate = valid as f32 / total as f32;
    let parse_rate = parse_non_two as f32 / total as f32;
    let packet_rate = packet_end as f32 / total as f32;
    clamp01(0.60 * valid_rate + 0.20 * parse_rate + 0.20 * (1.0 - (packet_rate - 0.25).abs() / 0.25))
}

fn sparc_targeted_score(block: &[u8]) -> f32 {
    let mut total = 0u32;
    let mut valid = 0u32;
    let mut save_like = 0u32;
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, Endianness::Big) else {
            continue;
        };
        total += 1;
        if sparc::is_valid_sparc_word(word) {
            valid += 1;
        }
        if (word & 0xffffc000) == 0x9de3_8000 {
            save_like += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    clamp01(0.75 * (valid as f32 / total as f32) + 0.25 * (save_like as f32 / total as f32 / 0.10).min(1.0))
}

fn x86_targeted_score(block: &[u8]) -> f32 {
    let mut total = 0u32;
    let mut rex_prefix = 0u32;
    let mut ret_count = 0u32;
    let mut call_like = 0u32;
    for &byte in block {
        total += 1;
        if (0x40..=0x4f).contains(&byte) {
            rex_prefix += 1;
        }
        if byte == 0xc3 || byte == 0xc2 {
            ret_count += 1;
        }
        if byte == 0xe8 || byte == 0xe9 || byte == 0xeb {
            call_like += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    let rex_rate = rex_prefix as f32 / total as f32;
    let ret_rate = ret_count as f32 / total as f32;
    let call_rate = call_like as f32 / total as f32;
    clamp01(0.40 * (ret_rate / 0.05).min(1.0) + 0.30 * (call_rate / 0.08).min(1.0) + 0.30 * (1.0 - (rex_rate - 0.05).abs() / 0.20))
}

fn thumb2_targeted_score(block: &[u8]) -> f32 {
    let mut total = 0u32;
    let mut push_pop = 0u32;
    let mut branch_link = 0u32;
    let mut offset = 0usize;
    while offset + 2 <= block.len() {
        let Some(hw) = read_u16(&block[offset..], Endianness::Little) else {
            break;
        };
        total += 1;
        let top5 = hw >> 11;
        if matches!(top5, 0b10110 | 0b10111) {
            push_pop += 1;
        }
        if matches!(top5, 0b11110 | 0b11111) && offset + 4 <= block.len() {
            branch_link += 1;
            offset += 4;
        } else {
            offset += 2;
        }
    }
    if total == 0 {
        return 0.0;
    }
    clamp01(0.60 * (push_pop as f32 / total as f32 / 0.15).min(1.0) + 0.40 * (branch_link as f32 / total as f32 / 0.20).min(1.0))
}

fn s390_targeted_score(block: &[u8]) -> f32 {
    let mut total = 0u32;
    let mut len2 = 0u32;
    let mut len4 = 0u32;
    let mut len6 = 0u32;
    for &byte in block {
        total += 1;
        match byte {
            0x00..=0x3f => len2 += 1,
            0x40..=0xbf => len4 += 1,
            0xc0..=0xff => len6 += 1,
        }
    }
    if total == 0 {
        return 0.0;
    }
    let len6_rate = len6 as f32 / total as f32;
    let len4_rate = len4 as f32 / total as f32;
    let len2_rate = len2 as f32 / total as f32;
    clamp01(0.30 * len2_rate + 0.35 * len4_rate + 0.35 * len6_rate)
}

fn generic_targeted_score(isa: IsaId, block: &[u8]) -> f32 {
    let validation = decoder_for(isa).validate_block(block);
    let width_score = match isa.width_class() {
        WidthClass::Fixed16 => aligned_word_nontriviality(block, 2),
        WidthClass::Fixed32 => aligned_word_nontriviality(block, 4),
        WidthClass::Mixed16_32 => 0.5 * aligned_word_nontriviality(block, 2) + 0.5 * aligned_word_nontriviality(block, 4),
        WidthClass::Variable => variable_prefix_diversity(block),
        WidthClass::Vliw => aligned_word_nontriviality(block, isa.instruction_width_bytes().unwrap_or(4) as usize),
        WidthClass::Unknown => 0.25,
    };
    let endian_score = match isa.endianness() {
        Endianness::Little => endian_zero_bias(block, true),
        Endianness::Big => endian_zero_bias(block, false),
        Endianness::Indeterminate => 0.5,
    };
    clamp01(0.70 * validation.validity_rate + 0.20 * width_score + 0.10 * endian_score)
}

fn aligned_word_nontriviality(block: &[u8], width: usize) -> f32 {
    if width == 0 || block.len() < width {
        return 0.0;
    }
    let mut total = 0usize;
    let mut good = 0usize;
    for chunk in block.chunks_exact(width) {
        total += 1;
        let all_zero = chunk.iter().all(|&b| b == 0);
        let all_ff = chunk.iter().all(|&b| b == 0xff);
        if !(all_zero || all_ff) {
            good += 1;
        }
    }
    if total == 0 {
        0.0
    } else {
        good as f32 / total as f32
    }
}

fn variable_prefix_diversity(block: &[u8]) -> f32 {
    if block.is_empty() {
        return 0.0;
    }
    let mut seen = [false; 16];
    let mut count = 0usize;
    for &byte in block.iter().step_by(2) {
        let idx = (byte >> 4) as usize;
        if !seen[idx] {
            seen[idx] = true;
            count += 1;
        }
    }
    (count as f32 / 8.0).min(1.0)
}

fn endian_zero_bias(block: &[u8], little: bool) -> f32 {
    if block.len() < 4 {
        return 0.5;
    }
    let mut first = 0usize;
    let mut last = 0usize;
    for chunk in block.chunks_exact(4) {
        if chunk[0] == 0 {
            first += 1;
        }
        if chunk[3] == 0 {
            last += 1;
        }
    }
    let ratio = if little {
        (last + 1) as f32 / (first + 1) as f32
    } else {
        (first + 1) as f32 / (last + 1) as f32
    };
    clamp01((ratio - 0.5).min(1.5) / 1.5)
}

fn extract_immediates(isa: IsaId, block: &[u8]) -> Vec<i64> {
    match isa {
        IsaId::Arm32Le => extract_arm32_immediates(block, Endianness::Little),
        IsaId::Arm32Be => extract_arm32_immediates(block, Endianness::Big),
        IsaId::Thumb2Le => extract_thumb2_immediates(block),
        IsaId::AArch64Le => extract_aarch64_immediates(block, Endianness::Little),
        IsaId::AArch64Be => extract_aarch64_immediates(block, Endianness::Big),
        IsaId::Mips32Le | IsaId::Mips64Le => extract_mips_immediates(block, Endianness::Little),
        IsaId::Mips32Be | IsaId::Mips64Be => extract_mips_immediates(block, Endianness::Big),
        IsaId::RiscV32 | IsaId::RiscV64 => extract_riscv_immediates(block),
        IsaId::Ppc32Be | IsaId::Ppc64Be => extract_ppc_immediates(block),
        IsaId::Hexagon => extract_hexagon_immediates(block),
        IsaId::Sparc32Be | IsaId::Sparc64Be => extract_sparc_immediates(block),
        IsaId::X86 | IsaId::X86_64 => extract_x86_immediates(block),
        IsaId::S390x => extract_s390_immediates(block),
        IsaId::Unknown => Vec::new(),
        _ => generic_extract_immediates(isa, block),
    }
}

fn generic_extract_immediates(isa: IsaId, block: &[u8]) -> Vec<i64> {
    let mut out = Vec::new();
    match isa.width_class() {
        WidthClass::Fixed16 => {
            for chunk in block.chunks_exact(2) {
                let Some(word) = read_u16(chunk, isa.endianness()) else {
                    continue;
                };
                out.push(sign_extend((word & 0x00ff) as u32, 8) as i64);
                out.push(sign_extend((word & 0x0fff) as u32, 12) as i64);
            }
        }
        WidthClass::Fixed32 | WidthClass::Mixed16_32 => {
            for chunk in block.chunks_exact(4) {
                let Some(word) = read_u32(chunk, isa.endianness()) else {
                    continue;
                };
                out.push(sign_extend(word & 0xffff, 16) as i64);
                out.push(((word >> 10) & 0x0fff) as i64);
            }
        }
        WidthClass::Vliw => {
            let stride = isa.instruction_width_bytes().unwrap_or(4) as usize;
            for chunk in block.chunks_exact(stride) {
                for word in chunk.chunks_exact(4) {
                    let Some(value) = read_u32(word, isa.endianness()) else {
                        continue;
                    };
                    out.push(sign_extend(value & 0xffff, 16) as i64);
                }
            }
        }
        WidthClass::Variable | WidthClass::Unknown => {
            let step = match isa {
                IsaId::Dalvik | IsaId::M68k | IsaId::S12z => 2,
                _ => 1,
            };
            let mut index = 0usize;
            while index < block.len() {
                let next = (index + step).min(block.len());
                if next < block.len() {
                    out.push((block[next] as i8) as i64);
                }
                if next + 1 < block.len() {
                    out.push(i16::from_le_bytes([block[next], block[next + 1]]) as i64);
                }
                index += step.max(1);
            }
        }
    }
    out
}

fn extract_arm32_immediates(block: &[u8], endianness: Endianness) -> Vec<i64> {
    let mut out = Vec::new();
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, endianness) else {
            continue;
        };
        let class = (word >> 25) & 0x7;
        if class == 0b001 {
            let imm8 = word & 0xff;
            let rot = ((word >> 8) & 0x0f) * 2;
            let imm = imm8.rotate_right(rot);
            out.push(imm as i32 as i64);
        } else if class == 0b010 || class == 0b011 {
            out.push((word & 0x0fff) as i64);
        } else if class == 0b101 {
            let imm24 = (word & 0x00ff_ffff) << 2;
            out.push(sign_extend(imm24, 26) as i64);
        }
    }
    out
}

fn extract_thumb2_immediates(block: &[u8]) -> Vec<i64> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    while offset + 2 <= block.len() {
        let Some(hw) = read_u16(&block[offset..], Endianness::Little) else {
            break;
        };
        let top5 = hw >> 11;
        if matches!(top5, 0b11101 | 0b11110 | 0b11111) && offset + 4 <= block.len() {
            let Some(hw2) = read_u16(&block[offset + 2..], Endianness::Little) else {
                break;
            };
            let imm11 = (hw2 & 0x07ff) as u32;
            let imm10 = (hw & 0x03ff) as u32;
            out.push(((imm10 << 11) | imm11) as i64);
            offset += 4;
        } else {
            let opcode = hw >> 11;
            if opcode == 0b00100 || opcode == 0b00101 {
                out.push((hw & 0x00ff) as i64);
            }
            offset += 2;
        }
    }
    out
}

fn extract_aarch64_immediates(block: &[u8], endianness: Endianness) -> Vec<i64> {
    let mut out = Vec::new();
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, endianness) else {
            continue;
        };

        if (word & 0x1f000000) == 0x11000000 || (word & 0x1f000000) == 0x51000000 {
            let imm12 = ((word >> 10) & 0x0fff) as u32;
            let shift = if ((word >> 22) & 0x1) != 0 { 12 } else { 0 };
            out.push(((imm12 << shift) as i32) as i64);
            continue;
        }

        if (word & 0x7f800000) == 0x52800000 || (word & 0x7f800000) == 0x72800000 {
            let imm16 = ((word >> 5) & 0xffff) as i64;
            let shift = (((word >> 21) & 0x3) * 16) as u32;
            out.push((imm16 as u64).wrapping_shl(shift) as i64);
            continue;
        }

        if (word & 0xff000000) == 0x94000000 {
            let imm26 = (word & 0x03ff_ffff) << 2;
            out.push(sign_extend(imm26, 28) as i64);
        }
    }
    out
}

fn extract_mips_immediates(block: &[u8], endianness: Endianness) -> Vec<i64> {
    let mut out = Vec::new();
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, endianness) else {
            continue;
        };
        let major = word >> 26;
        match major {
            0x02 | 0x03 => {
                out.push(((word & 0x03ff_ffff) << 2) as i64);
            }
            0x04..=0x3f => {
                out.push(sign_extend(word & 0xffff, 16) as i64);
            }
            _ => {}
        }
    }
    out
}

fn extract_riscv_immediates(block: &[u8]) -> Vec<i64> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    while offset + 2 <= block.len() {
        let Some(hw) = read_u16(&block[offset..], Endianness::Little) else {
            break;
        };
        if (hw & 0x3) != 0x3 {
            let quadrant = hw & 0x3;
            let funct3 = (hw >> 13) & 0x7;
            if quadrant == 0x1 && matches!(funct3, 0b000 | 0b001 | 0b010 | 0b011) {
                let imm = (((hw >> 2) & 0x1f) | (((hw >> 12) & 0x1) << 5)) as u32;
                out.push(sign_extend(imm, 6) as i64);
            }
            offset += 2;
            continue;
        }
        if offset + 4 > block.len() {
            break;
        }
        let Some(word) = read_u32(&block[offset..], Endianness::Little) else {
            break;
        };
        let opcode = word & 0x7f;
        match opcode {
            0x03 | 0x0f | 0x13 | 0x1b | 0x67 | 0x73 => out.push(sign_extend(word >> 20, 12) as i64),
            0x23 => {
                let imm = ((word >> 7) & 0x1f) | (((word >> 25) & 0x7f) << 5);
                out.push(sign_extend(imm, 12) as i64);
            }
            0x17 | 0x37 => out.push((word & 0xffff_f000) as i64),
            0x63 => {
                let imm = (((word >> 8) & 0x0f) << 1)
                    | (((word >> 25) & 0x3f) << 5)
                    | (((word >> 7) & 0x1) << 11)
                    | (((word >> 31) & 0x1) << 12);
                out.push(sign_extend(imm, 13) as i64);
            }
            0x6f => {
                let imm = (((word >> 21) & 0x03ff) << 1)
                    | (((word >> 20) & 0x1) << 11)
                    | (((word >> 12) & 0xff) << 12)
                    | (((word >> 31) & 0x1) << 20);
                out.push(sign_extend(imm, 21) as i64);
            }
            _ => {}
        }
        offset += 4;
    }
    out
}

fn extract_ppc_immediates(block: &[u8]) -> Vec<i64> {
    let mut out = Vec::new();
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, Endianness::Big) else {
            continue;
        };
        let major = word >> 26;
        if matches!(major, 14 | 15 | 24..=29 | 32..=35 | 40 | 42 | 43) {
            out.push(sign_extend(word & 0xffff, 16) as i64);
        } else if major == 18 {
            let li = (word & 0x03ff_fffc) as u32;
            out.push(sign_extend(li, 26) as i64);
        }
    }
    out
}

fn extract_hexagon_immediates(block: &[u8]) -> Vec<i64> {
    let mut out = Vec::new();
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, Endianness::Little) else {
            continue;
        };
        let low = (word & 0xff) as i64;
        let mid = ((word >> 16) & 0x3f) as i64;
        out.push(low);
        out.push(mid);
    }
    out
}

fn extract_sparc_immediates(block: &[u8]) -> Vec<i64> {
    let mut out = Vec::new();
    for chunk in block.chunks_exact(4) {
        let Some(word) = read_u32(chunk, Endianness::Big) else {
            continue;
        };
        match word >> 30 {
            0 => out.push((word & 0x003f_ffff) as i64),
            1 => out.push(sign_extend((word & 0x3fff_ffff) << 2, 32) as i64),
            2 | 3 => {
                if ((word >> 13) & 0x1) != 0 {
                    out.push(sign_extend(word & 0x1fff, 13) as i64);
                }
            }
            _ => {}
        }
    }
    out
}

fn extract_x86_immediates(block: &[u8]) -> Vec<i64> {
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < block.len() {
        let byte = block[index];
        match byte {
            0x6a if index + 1 < block.len() => {
                out.push((block[index + 1] as i8) as i64);
                index += 2;
            }
            0x68 | 0xe8 | 0xe9 if index + 4 < block.len() => {
                let value = i32::from_le_bytes([
                    block[index + 1],
                    block[index + 2],
                    block[index + 3],
                    block[index + 4],
                ]);
                out.push(value as i64);
                index += 5;
            }
            0xeb if index + 1 < block.len() => {
                out.push((block[index + 1] as i8) as i64);
                index += 2;
            }
            0xb8..=0xbf if index + 4 < block.len() => {
                let value = i32::from_le_bytes([
                    block[index + 1],
                    block[index + 2],
                    block[index + 3],
                    block[index + 4],
                ]);
                out.push(value as i64);
                index += 5;
            }
            0x83 if index + 2 < block.len() => {
                out.push((block[index + 2] as i8) as i64);
                index += 3;
            }
            0xc7 if index + 5 < block.len() => {
                let value = i32::from_le_bytes([
                    block[index + 2],
                    block[index + 3],
                    block[index + 4],
                    block[index + 5],
                ]);
                out.push(value as i64);
                index += 6;
            }
            _ => index += 1,
        }
    }
    out
}

fn extract_s390_immediates(block: &[u8]) -> Vec<i64> {
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < block.len() {
        let opcode = block[index];
        match opcode {
            0x00..=0x3f if index + 1 < block.len() => {
                out.push(block[index + 1] as i64);
                index += 2;
            }
            0x40..=0xbf if index + 3 < block.len() => {
                out.push(u16::from_be_bytes([block[index + 2], block[index + 3]]) as i64);
                index += 4;
            }
            0xc0..=0xff if index + 5 < block.len() => {
                out.push(u32::from_be_bytes([0, block[index + 3], block[index + 4], block[index + 5]]) as i64);
                index += 6;
            }
            _ => break,
        }
    }
    out
}
