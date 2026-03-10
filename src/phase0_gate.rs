use crate::simd::histogram::byte_histogram;
use crate::taxonomy::ContentClass;
use crate::util::{chi_squared_uniform, shannon_entropy_u32};

#[derive(Debug, Clone, Copy)]
pub struct ContentGateMetrics {
    pub entropy: f32,
    pub chi_sq_uniform: f32,
    pub zero_run_max: u16,
    pub ascii_fraction: f32,
    pub high_byte_fraction: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct GateThresholds {
    pub entropy_compressed: f32,
    pub entropy_sparse: f32,
    pub ascii_text_fraction: f32,
    pub zero_run_reject: u16,
    pub uniform_chi_sq_min: f32,
}

impl Default for GateThresholds {
    fn default() -> Self {
        Self {
            entropy_compressed: 7.40,
            entropy_sparse: 2.50,
            ascii_text_fraction: 0.85,
            zero_run_reject: 64,
            uniform_chi_sq_min: 170.0,
        }
    }
}

pub fn analyze_block(block: &[u8]) -> ContentGateMetrics {
    let mut hist = [0u32; 256];
    byte_histogram(block, &mut hist);

    let entropy = shannon_entropy_u32(&hist, block.len());
    let chi_sq_uniform = chi_squared_uniform(&hist, block.len());

    let ascii_count = block
        .iter()
        .filter(|&&b| (0x20..=0x7e).contains(&b) || b == b'\n' || b == b'\r' || b == b'\t')
        .count();
    let high_byte_count = block.iter().filter(|&&b| b >= 0x80).count();

    let mut max_zero_run = 0usize;
    let mut current_zero_run = 0usize;
    for &byte in block {
        if byte == 0 {
            current_zero_run += 1;
            max_zero_run = max_zero_run.max(current_zero_run);
        } else {
            current_zero_run = 0;
        }
    }

    ContentGateMetrics {
        entropy,
        chi_sq_uniform,
        zero_run_max: max_zero_run.min(u16::MAX as usize) as u16,
        ascii_fraction: ascii_count as f32 / block.len().max(1) as f32,
        high_byte_fraction: high_byte_count as f32 / block.len().max(1) as f32,
    }
}

pub fn classify_content(metrics: &ContentGateMetrics, thresholds: GateThresholds) -> ContentClass {
    if metrics.entropy > thresholds.entropy_compressed {
        return ContentClass::Compressed;
    }
    if metrics.entropy < thresholds.entropy_sparse || metrics.zero_run_max > thresholds.zero_run_reject {
        return ContentClass::Padding;
    }
    if metrics.ascii_fraction > thresholds.ascii_text_fraction && metrics.high_byte_fraction < 0.15 {
        return ContentClass::Text;
    }
    if metrics.chi_sq_uniform < thresholds.uniform_chi_sq_min {
        return ContentClass::Compressed;
    }
    if (4.8..=7.3).contains(&metrics.entropy) {
        ContentClass::Code
    } else {
        ContentClass::Data
    }
}
