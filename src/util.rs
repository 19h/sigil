use std::collections::HashMap;
use std::ops::Range;

use crate::taxonomy::Endianness;

pub fn shannon_entropy_u32(hist: &[u32], total: usize) -> f32 {
    if total == 0 {
        return 0.0;
    }
    let total_f = total as f32;
    let mut h = 0.0f32;
    for &count in hist {
        if count == 0 {
            continue;
        }
        let p = count as f32 / total_f;
        h -= p * p.log2();
    }
    h
}

pub fn chi_squared_uniform(hist: &[u32], total: usize) -> f32 {
    if total == 0 || hist.is_empty() {
        return 0.0;
    }
    let expected = total as f32 / hist.len() as f32;
    if expected == 0.0 {
        return 0.0;
    }
    hist.iter()
        .map(|&count| {
            let diff = count as f32 - expected;
            (diff * diff) / expected
        })
        .sum()
}

pub fn variance(values: &[f32]) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let mean = values.iter().sum::<f32>() / values.len() as f32;
    values
        .iter()
        .map(|v| {
            let d = *v - mean;
            d * d
        })
        .sum::<f32>()
        / values.len() as f32
}

pub fn geometric_mean(values: &[f32]) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let eps = 1.0e-9f32;
    let sum_logs = values.iter().map(|v| (v + eps).ln()).sum::<f32>();
    (sum_logs / values.len() as f32).exp()
}

pub fn read_u16(bytes: &[u8], endianness: Endianness) -> Option<u16> {
    if bytes.len() < 2 {
        return None;
    }
    Some(match endianness {
        Endianness::Little | Endianness::Indeterminate => u16::from_le_bytes([bytes[0], bytes[1]]),
        Endianness::Big => u16::from_be_bytes([bytes[0], bytes[1]]),
    })
}

pub fn read_u32(bytes: &[u8], endianness: Endianness) -> Option<u32> {
    if bytes.len() < 4 {
        return None;
    }
    Some(match endianness {
        Endianness::Little | Endianness::Indeterminate => {
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
        }
        Endianness::Big => u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
    })
}

pub fn read_u64(bytes: &[u8], endianness: Endianness) -> Option<u64> {
    if bytes.len() < 8 {
        return None;
    }
    Some(match endianness {
        Endianness::Little | Endianness::Indeterminate => u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]),
        Endianness::Big => u64::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]),
    })
}

pub fn extract_bits_u32(word: u32, bit_offset: u8, bit_width: u8) -> u32 {
    if bit_width == 0 {
        return 0;
    }
    let mask = if bit_width == 32 {
        u32::MAX
    } else {
        (1u32 << bit_width) - 1
    };
    (word >> bit_offset) & mask
}

pub fn sign_extend(value: u32, bit_width: u8) -> i32 {
    if bit_width == 0 || bit_width >= 32 {
        return value as i32;
    }
    let shift = 32 - bit_width;
    ((value << shift) as i32) >> shift
}

pub fn clamp01(x: f32) -> f32 {
    x.max(0.0).min(1.0)
}

pub fn normalize_range(value: f32, min: f32, max: f32) -> f32 {
    if (max - min).abs() <= f32::EPSILON {
        0.5
    } else {
        clamp01((value - min) / (max - min))
    }
}

pub fn softmax(scores: &mut [f32]) {
    if scores.is_empty() {
        return;
    }
    let max = scores
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, |a, b| a.max(b));
    let mut sum = 0.0f32;
    for score in scores.iter_mut() {
        *score = (*score - max).exp();
        sum += *score;
    }
    if sum > 0.0 {
        for score in scores.iter_mut() {
            *score /= sum;
        }
    }
}

pub fn contiguous_ranges(mask: &[bool], block_size: usize, total_len: usize) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut current_start: Option<usize> = None;
    for (index, &value) in mask.iter().enumerate() {
        if value && current_start.is_none() {
            current_start = Some(index * block_size);
        } else if !value {
            if let Some(start) = current_start.take() {
                let end = (index * block_size).min(total_len);
                ranges.push(start..end);
            }
        }
    }
    if let Some(start) = current_start {
        ranges.push(start..total_len);
    }
    ranges
}

pub fn sorted_pair<T: Ord + Copy>(a: T, b: T) -> (T, T) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

pub fn first_digit(mut x: u64) -> Option<usize> {
    if x == 0 {
        return None;
    }
    while x >= 10 {
        x /= 10;
    }
    Some(x as usize)
}

pub fn kl_divergence(p: &[f32], q: &[f32]) -> f32 {
    let eps = 1.0e-9f32;
    p.iter()
        .zip(q.iter())
        .map(|(pi, qi)| {
            let p = (pi + eps).max(eps);
            let q = (qi + eps).max(eps);
            p * (p / q).ln()
        })
        .sum()
}

pub fn mutual_information_from_pairs(values_a: &[u8], values_b: &[u8], cardinality: usize) -> f32 {
    if values_a.is_empty() || values_b.is_empty() || values_a.len() != values_b.len() {
        return 0.0;
    }
    let mut hist_a = vec![0u32; cardinality];
    let mut hist_b = vec![0u32; cardinality];
    let mut joint = vec![0u32; cardinality * cardinality];
    for (&a, &b) in values_a.iter().zip(values_b.iter()) {
        let ai = a as usize;
        let bi = b as usize;
        if ai >= cardinality || bi >= cardinality {
            continue;
        }
        hist_a[ai] += 1;
        hist_b[bi] += 1;
        joint[ai * cardinality + bi] += 1;
    }
    let total = values_a.len() as f32;
    if total == 0.0 {
        return 0.0;
    }
    let mut mi = 0.0f32;
    for a in 0..cardinality {
        for b in 0..cardinality {
            let joint_count = joint[a * cardinality + b];
            if joint_count == 0 {
                continue;
            }
            let pxy = joint_count as f32 / total;
            let px = hist_a[a] as f32 / total;
            let py = hist_b[b] as f32 / total;
            mi += pxy * (pxy / (px * py)).log2();
        }
    }
    mi
}

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn benford_distribution() -> [f32; 9] {
    let mut out = [0.0f32; 9];
    for d in 1..=9 {
        out[d - 1] = (1.0f32 + 1.0f32 / d as f32).log10();
    }
    out
}

pub fn histogram_to_distribution(hist: &[u32]) -> Vec<f32> {
    let total = hist.iter().sum::<u32>() as f32;
    if total == 0.0 {
        return vec![0.0; hist.len()];
    }
    hist.iter().map(|&c| c as f32 / total).collect()
}

pub fn most_frequent<T>(iter: impl Iterator<Item = T>) -> Option<T>
where
    T: Eq + std::hash::Hash + Copy,
{
    let mut counts: HashMap<T, usize> = HashMap::new();
    for item in iter {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts.into_iter().max_by_key(|(_, c)| *c).map(|(v, _)| v)
}
