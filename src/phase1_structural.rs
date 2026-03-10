use crate::simd::autocorr::byte_autocorrelation;
use crate::taxonomy::{candidates_from_priors, ContentClass, Endianness, IsaBitSet, WidthClass};
use crate::util::{geometric_mean, read_u32, shannon_entropy_u32, variance};

#[derive(Debug, Clone, Copy)]
pub struct PeriodicityProfile {
    pub acf: [f32; 6],
    pub peak_period: u8,
    pub peak_strength: f32,
    pub spectral_flatness: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct SplitEntropy {
    pub h_by_position: [f32; 4],
    pub variance: f32,
    pub min_position: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct EndiannessVote {
    pub null_asymmetry: f32,
    pub pointer_vote_le: u32,
    pub pointer_vote_be: u32,
    pub verdict: Endianness,
    pub confidence: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct StructuralPriors {
    pub content: ContentClass,
    pub width_class: WidthClass,
    pub endianness: Endianness,
    pub candidate_set: IsaBitSet,
    pub periodicity: PeriodicityProfile,
    pub split16: SplitEntropy,
    pub split32: SplitEntropy,
    pub endian_vote: EndiannessVote,
}

const PERIODS: [usize; 6] = [2, 3, 4, 6, 8, 16];

pub fn analyze_structural(block: &[u8], content: ContentClass) -> StructuralPriors {
    let periodicity = analyze_periodicity(block);
    let split16 = split_position_entropy(block, 2);
    let split32 = split_position_entropy(block, 4);
    let width_class = classify_width(&periodicity, &split16, &split32);
    let endian_vote = detect_endianness(block, width_class);
    let endianness = endian_vote.verdict;
    let candidate_set = candidates_from_priors(width_class, endianness);

    StructuralPriors {
        content,
        width_class,
        endianness,
        candidate_set,
        periodicity,
        split16,
        split32,
        endian_vote,
    }
}

pub fn analyze_periodicity(block: &[u8]) -> PeriodicityProfile {
    let mut acf = [0.0f32; 6];
    for (index, period) in PERIODS.iter().enumerate() {
        acf[index] = byte_autocorrelation(block, *period);
    }
    let mut peak_index = 0usize;
    for index in 1..acf.len() {
        if acf[index] > acf[peak_index] {
            peak_index = index;
        }
    }
    let mean = acf.iter().copied().sum::<f32>() / acf.len() as f32;
    let peak_strength = if mean > 0.0 {
        acf[peak_index] / mean
    } else {
        0.0
    };
    let spectral_flatness = geometric_mean(&acf) / (mean + 1.0e-9);
    PeriodicityProfile {
        acf,
        peak_period: PERIODS[peak_index] as u8,
        peak_strength,
        spectral_flatness,
    }
}

pub fn split_position_entropy(block: &[u8], width: usize) -> SplitEntropy {
    let mut per_position = [[0u32; 256]; 4];
    let mut counts = [0usize; 4];

    if width == 0 {
        return SplitEntropy {
            h_by_position: [0.0; 4],
            variance: 0.0,
            min_position: 0,
        };
    }

    for (index, &byte) in block.iter().enumerate() {
        let pos = index % width;
        per_position[pos][byte as usize] += 1;
        counts[pos] += 1;
    }

    let mut h_by_position = [0.0f32; 4];
    for pos in 0..width.min(4) {
        h_by_position[pos] = shannon_entropy_u32(&per_position[pos], counts[pos]);
    }

    let usable = &h_by_position[..width.min(4)];
    let var = variance(usable);
    let mut min_position = 0usize;
    for pos in 1..usable.len() {
        if usable[pos] < usable[min_position] {
            min_position = pos;
        }
    }

    SplitEntropy {
        h_by_position,
        variance: var,
        min_position: min_position as u8,
    }
}

pub fn classify_width(
    periodicity: &PeriodicityProfile,
    split16: &SplitEntropy,
    split32: &SplitEntropy,
) -> WidthClass {
    let peak_period = periodicity.peak_period;
    let peak_strength = periodicity.peak_strength;
    let acf = periodicity.acf;

    if peak_strength > 3.0 && peak_period == 4 && split32.variance > split16.variance * 0.8 {
        return WidthClass::Fixed32;
    }
    if peak_strength > 3.0 && peak_period == 2 {
        return WidthClass::Fixed16;
    }
    if peak_strength > 2.0
        && peak_period == 2
        && acf[2] > 0.0
        && (acf[2] / (acf[0] + 1.0e-9)) > 0.65
    {
        return WidthClass::Mixed16_32;
    }
    if peak_period == 16 && peak_strength > 1.8 {
        return WidthClass::Vliw;
    }
    if peak_period == 4 && acf[4] > 0.0 && (acf[4] / (acf[2] + 1.0e-9)) > 0.9 {
        return WidthClass::Vliw;
    }
    if peak_strength < 1.5 {
        return WidthClass::Variable;
    }
    WidthClass::Unknown
}

fn plausible_pointer32(value: u32) -> bool {
    (0x0000_1000..=0x7fff_ffff).contains(&value) && (value & 0x1) == 0
}

pub fn detect_endianness(block: &[u8], width_class: WidthClass) -> EndiannessVote {
    let word = match width_class {
        WidthClass::Fixed16 => 2usize,
        WidthClass::Fixed32 | WidthClass::Mixed16_32 | WidthClass::Vliw | WidthClass::Unknown => {
            4usize
        }
        WidthClass::Variable => 4usize,
    };

    let mut zero_counts = [0u32; 4];
    for (index, &byte) in block.iter().enumerate() {
        if byte == 0 {
            zero_counts[index % word.min(4)] += 1;
        }
    }
    let last_pos = word.min(4).saturating_sub(1);
    let null_asymmetry = (zero_counts[0] + 1) as f32 / (zero_counts[last_pos] + 1) as f32;

    let mut pointer_vote_le = 0u32;
    let mut pointer_vote_be = 0u32;
    for chunk in block.chunks_exact(4) {
        if let Some(le) = read_u32(chunk, Endianness::Little) {
            if plausible_pointer32(le) {
                pointer_vote_le += 1;
            }
        }
        if let Some(be) = read_u32(chunk, Endianness::Big) {
            if plausible_pointer32(be) {
                pointer_vote_be += 1;
            }
        }
    }

    let verdict = if null_asymmetry < 0.77 || pointer_vote_le > pointer_vote_be * 2 {
        Endianness::Little
    } else if null_asymmetry > 1.30 || pointer_vote_be > pointer_vote_le * 2 {
        Endianness::Big
    } else {
        Endianness::Indeterminate
    };

    let confidence = if verdict == Endianness::Indeterminate {
        0.0
    } else {
        let asym = if null_asymmetry > 1.0 {
            null_asymmetry - 1.0
        } else {
            1.0 - null_asymmetry
        };
        let pointer_majority = pointer_vote_le.max(pointer_vote_be);
        let pointer_gap = (pointer_majority - pointer_vote_le.min(pointer_vote_be)) as f32
            / pointer_majority.max(1) as f32;
        (asym.min(2.0) / 2.0).max(pointer_gap)
    };

    EndiannessVote {
        null_asymmetry,
        pointer_vote_le,
        pointer_vote_be,
        verdict,
        confidence,
    }
}

pub fn structural_compatibility(
    priors: &StructuralPriors,
    isa_width: WidthClass,
    isa_endianness: Endianness,
) -> f32 {
    let mut score = 0.0f32;

    if priors.width_class == WidthClass::Unknown
        || priors.width_class == isa_width
        || (priors.width_class == WidthClass::Mixed16_32
            && matches!(isa_width, WidthClass::Mixed16_32 | WidthClass::Fixed32))
    {
        score += 0.6;
    }

    if priors.endianness == Endianness::Indeterminate || priors.endianness == isa_endianness {
        score += 0.3;
    }

    if priors.width_class == WidthClass::Vliw && isa_width == WidthClass::Vliw {
        score += 0.1;
    }

    score
}
