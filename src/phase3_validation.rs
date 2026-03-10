use crate::ild::{decoder_for, ValidationResult};
use crate::models::prologues::count_matches;
use crate::models::Models;
use crate::phase2_statistical::CandidateScore;
use crate::taxonomy::{Endianness, IsaId};
use crate::util::{extract_bits_u32, mutual_information_from_pairs, read_u32, shannon_entropy_u32};

#[derive(Debug, Clone, Copy)]
pub struct RegisterValidation {
    pub avg_entropy: f32,
    pub mutual_information: f32,
    pub score: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ValidationScore {
    pub isa: IsaId,
    pub ild: ValidationResult,
    pub prologue_hits: u32,
    pub register: Option<RegisterValidation>,
    pub score: f32,
    pub confirmed: bool,
}

#[derive(Debug, Clone, Copy)]
struct BitFieldSpec {
    bit_offset: u8,
    bit_width: u8,
}

#[derive(Debug, Clone, Copy)]
struct RegisterFieldSpec {
    endianness: Endianness,
    fields: [Option<BitFieldSpec>; 3],
}

pub fn validate_top_candidates(
    models: &Models,
    block: &[u8],
    ranked: &[CandidateScore],
) -> Vec<ValidationScore> {
    let mut out = Vec::new();
    for candidate in ranked.iter().take(2) {
        let decoder = decoder_for(candidate.isa);
        let ild = decoder.validate_block(block);
        let prologue_hits = count_matches(block, candidate.isa, models.prologues()) as u32;
        let register = register_validation(block, candidate.isa);
        let register_score = register.map(|r| r.score).unwrap_or(0.5);
        let prologue_score = (prologue_hits as f32 / 2.0).min(1.0);
        let score = 0.65 * ild.validity_rate + 0.20 * prologue_score + 0.15 * register_score;
        let confirmed = ild.validity_rate > 0.92 || (ild.validity_rate > 0.85 && prologue_hits > 0);
        out.push(ValidationScore {
            isa: candidate.isa,
            ild,
            prologue_hits,
            register,
            score,
            confirmed,
        });
    }
    out.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    out
}

pub fn combine_phase2_phase3(phase2: &[CandidateScore], phase3: &[ValidationScore]) -> Vec<(IsaId, f32)> {
    let mut combined = Vec::new();
    for candidate in phase2.iter().take(3) {
        let validation = phase3.iter().find(|v| v.isa == candidate.isa);
        let score = if let Some(validation) = validation {
            if validation.ild.validity_rate < 0.75 {
                0.20 * candidate.fused_score
            } else {
                0.40 * candidate.fused_score + 0.60 * validation.score
            }
        } else {
            candidate.fused_score
        };
        combined.push((candidate.isa, score));
    }
    combined.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    combined
}

fn register_validation(block: &[u8], isa: IsaId) -> Option<RegisterValidation> {
    let spec = register_field_spec(isa)?;
    let mut field_values = [Vec::<u8>::new(), Vec::<u8>::new(), Vec::<u8>::new()];
    let max_bit_width = spec
        .fields
        .iter()
        .flatten()
        .map(|field| field.bit_width)
        .max()
        .unwrap_or(5)
        .min(7);
    let cardinality = 1usize << max_bit_width;

    for chunk in block.chunks_exact(4) {
        let word = read_u32(chunk, spec.endianness)?;
        for (index, field) in spec.fields.iter().enumerate() {
            if let Some(field) = field {
                let value = extract_bits_u32(word, field.bit_offset, field.bit_width) as u8;
                field_values[index].push(value);
            }
        }
    }

    let mut entropies = Vec::new();
    for values in &field_values {
        if values.is_empty() {
            continue;
        }
        let mut hist = vec![0u32; cardinality];
        for &value in values {
            let idx = value as usize;
            if idx < hist.len() {
                hist[idx] += 1;
            }
        }
        entropies.push(shannon_entropy_u32(&hist, values.len()));
    }

    if entropies.is_empty() {
        return None;
    }

    let avg_entropy = entropies.iter().sum::<f32>() / entropies.len() as f32;
    let mutual_information = if !field_values[0].is_empty() && !field_values[1].is_empty() {
        mutual_information_from_pairs(&field_values[0], &field_values[1], cardinality)
    } else {
        0.0
    };

    let entropy_score = if (1.5..=4.5).contains(&avg_entropy) {
        1.0
    } else if avg_entropy < 1.5 {
        (avg_entropy / 1.5).max(0.0)
    } else {
        (1.0 - ((avg_entropy - 4.5) / 2.0)).max(0.0)
    };
    let mi_score = (mutual_information / 1.2).clamp(0.0, 1.0);
    let score = 0.7 * entropy_score + 0.3 * mi_score;

    Some(RegisterValidation {
        avg_entropy,
        mutual_information,
        score,
    })
}

fn register_field_spec(isa: IsaId) -> Option<RegisterFieldSpec> {
    use Endianness::{Big, Little};
    match isa {
        IsaId::Arm32Le => Some(RegisterFieldSpec {
            endianness: Little,
            fields: [
                Some(BitFieldSpec { bit_offset: 12, bit_width: 4 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 4 }),
                Some(BitFieldSpec { bit_offset: 0, bit_width: 4 }),
            ],
        }),
        IsaId::Arm32Be => Some(RegisterFieldSpec {
            endianness: Big,
            fields: [
                Some(BitFieldSpec { bit_offset: 12, bit_width: 4 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 4 }),
                Some(BitFieldSpec { bit_offset: 0, bit_width: 4 }),
            ],
        }),
        IsaId::AArch64Le => Some(RegisterFieldSpec {
            endianness: Little,
            fields: [
                Some(BitFieldSpec { bit_offset: 0, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 5, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 5 }),
            ],
        }),
        IsaId::AArch64Be => Some(RegisterFieldSpec {
            endianness: Big,
            fields: [
                Some(BitFieldSpec { bit_offset: 0, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 5, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 5 }),
            ],
        }),
        IsaId::Mips32Le | IsaId::Mips64Le => Some(RegisterFieldSpec {
            endianness: Little,
            fields: [
                Some(BitFieldSpec { bit_offset: 11, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 21, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 5 }),
            ],
        }),
        IsaId::Mips32Be | IsaId::Mips64Be => Some(RegisterFieldSpec {
            endianness: Big,
            fields: [
                Some(BitFieldSpec { bit_offset: 11, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 21, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 5 }),
            ],
        }),
        IsaId::RiscV32 | IsaId::RiscV64 | IsaId::LoongArch => Some(RegisterFieldSpec {
            endianness: Little,
            fields: [
                Some(BitFieldSpec { bit_offset: 0, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 5, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 10, bit_width: 5 }),
            ],
        }),
        IsaId::Ppc32Be | IsaId::Ppc64Be | IsaId::PpcVle => Some(RegisterFieldSpec {
            endianness: Big,
            fields: [
                Some(BitFieldSpec { bit_offset: 21, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 11, bit_width: 5 }),
            ],
        }),
        IsaId::Hexagon => Some(RegisterFieldSpec {
            endianness: Little,
            fields: [
                Some(BitFieldSpec { bit_offset: 0, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 8, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 21, bit_width: 5 }),
            ],
        }),
        IsaId::Sparc32Be | IsaId::Sparc64Be => Some(RegisterFieldSpec {
            endianness: Big,
            fields: [
                Some(BitFieldSpec { bit_offset: 25, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 14, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 0, bit_width: 5 }),
            ],
        }),
        IsaId::MicroBlaze | IsaId::OpenRisc | IsaId::Nios2 | IsaId::I860 | IsaId::Alpha => Some(RegisterFieldSpec {
            endianness: Little,
            fields: [
                Some(BitFieldSpec { bit_offset: 21, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 11, bit_width: 5 }),
            ],
        }),
        IsaId::PaRisc | IsaId::Lanai => Some(RegisterFieldSpec {
            endianness: Big,
            fields: [
                Some(BitFieldSpec { bit_offset: 21, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 16, bit_width: 5 }),
                Some(BitFieldSpec { bit_offset: 0, bit_width: 5 }),
            ],
        }),
        IsaId::SuperH | IsaId::Msp430 => Some(RegisterFieldSpec {
            endianness: Little,
            fields: [
                Some(BitFieldSpec { bit_offset: 8, bit_width: 4 }),
                Some(BitFieldSpec { bit_offset: 4, bit_width: 4 }),
                Some(BitFieldSpec { bit_offset: 0, bit_width: 4 }),
            ],
        }),
        _ => None,
    }
}
