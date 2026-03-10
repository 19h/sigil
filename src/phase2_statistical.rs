use crate::models::Models;
use crate::phase1_structural::{structural_compatibility, StructuralPriors};
use crate::taxonomy::{Endianness, IsaId, WidthClass};
use crate::util::normalize_range;

#[derive(Debug, Clone, Copy)]
pub struct CandidateScore {
    pub isa: IsaId,
    pub markov_ll: f32,
    pub zstd_ratio: f32,
    pub fused_score: f32,
    pub rank: u8,
}

pub fn score_candidates(
    models: &Models,
    block: &[u8],
    priors: &StructuralPriors,
    candidate_limit: usize,
) -> Vec<CandidateScore> {
    let mut candidates = priors
        .candidate_set
        .iter()
        .filter(|isa| models.has_isa(*isa))
        .collect::<Vec<_>>();

    if candidates.is_empty() {
        let supported = models.supported_isas();
        candidates = supported.iter().collect();
    }

    let use_zstd = block.len() >= 256;
    let mut scored = Vec::with_capacity(candidates.len());
    for isa in candidates {
        let markov_ll = models.markov(isa).map(|m| m.score(block)).unwrap_or(-64.0);
        let zstd_ratio = if use_zstd {
            models
                .dictionary(isa)
                .map(|d| d.score_ratio(block))
                .unwrap_or(1.0)
        } else {
            1.0
        };
        scored.push(CandidateScore {
            isa,
            markov_ll,
            zstd_ratio,
            fused_score: 0.0,
            rank: 0,
        });
    }

    let markov_min = scored
        .iter()
        .map(|c| c.markov_ll)
        .fold(f32::INFINITY, |a, b| a.min(b));
    let markov_max = scored
        .iter()
        .map(|c| c.markov_ll)
        .fold(f32::NEG_INFINITY, |a, b| a.max(b));
    let zstd_min = scored
        .iter()
        .map(|c| c.zstd_ratio)
        .fold(f32::INFINITY, |a, b| a.min(b));
    let zstd_max = scored
        .iter()
        .map(|c| c.zstd_ratio)
        .fold(f32::NEG_INFINITY, |a, b| a.max(b));

    for candidate in &mut scored {
        let structural = structural_prior_score(priors, candidate.isa);
        let m_norm = normalize_range(candidate.markov_ll, markov_min, markov_max);
        let z_norm = if use_zstd {
            1.0 - normalize_range(candidate.zstd_ratio, zstd_min, zstd_max)
        } else {
            0.5
        };
        let statistical = if use_zstd {
            0.45 * m_norm + 0.55 * z_norm
        } else {
            m_norm
        };
        candidate.fused_score = 0.90 * statistical + 0.10 * structural;
    }

    scored.sort_by(|a, b| {
        b.fused_score
            .partial_cmp(&a.fused_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                let sa = structural_prior_score(priors, a.isa);
                let sb = structural_prior_score(priors, b.isa);
                sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    if scored.len() > candidate_limit.max(1) {
        scored.truncate(candidate_limit.max(1));
    }

    for (index, candidate) in scored.iter_mut().enumerate() {
        candidate.rank = index as u8;
    }
    scored
}

pub fn confidence_gap(scores: &[CandidateScore]) -> f32 {
    if scores.len() < 2 {
        return scores.first().map(|s| s.fused_score).unwrap_or(0.0);
    }
    scores[0].fused_score - scores[1].fused_score
}

fn structural_prior_score(priors: &StructuralPriors, isa: IsaId) -> f32 {
    structural_compatibility(priors, isa.width_class(), isa.endianness())
        + match isa.width_class() {
            WidthClass::Variable if priors.width_class == WidthClass::Variable => 0.1,
            WidthClass::Vliw if priors.width_class == WidthClass::Vliw => 0.1,
            WidthClass::Mixed16_32 if priors.width_class == WidthClass::Mixed16_32 => 0.1,
            WidthClass::Fixed16 if priors.width_class == WidthClass::Fixed16 => 0.1,
            WidthClass::Fixed32 if priors.width_class == WidthClass::Fixed32 => 0.1,
            _ => 0.0,
        }
        + match (priors.endianness, isa.endianness()) {
            (Endianness::Indeterminate, _) => 0.0,
            (a, b) if a == b => 0.05,
            (_, Endianness::Indeterminate) => 0.02,
            _ => 0.0,
        }
}
