
use std::collections::{BTreeMap, BTreeSet};

use crate::classify::{BlockVote, CandidatePrediction};
use crate::taxonomy::IsaId;
use crate::util::clamp01;

#[derive(Debug, Clone)]
pub struct AggregationResult {
    pub isa_scores: Vec<(IsaId, f32)>,
    pub path: Vec<IsaId>,
    pub code_fraction: f32,
}

pub fn aggregate_votes(votes: &[BlockVote], enable_spatial_coherence: bool) -> AggregationResult {
    let mut isa_scores = BTreeMap::<IsaId, f32>::new();
    let code_blocks = votes.iter().filter(|vote| vote.is_code).count();
    let code_fraction = if votes.is_empty() {
        0.0
    } else {
        code_blocks as f32 / votes.len() as f32
    };

    for vote in votes.iter().filter(|vote| vote.is_code) {
        let phase_weight = phase_weight(vote.phase_reached);
        let gap_weight = vote.confidence_gap.max(0.05);
        for (rank, candidate) in vote.top_candidates.iter().enumerate() {
            let rank_weight = match rank {
                0 => 1.0,
                1 => 0.35,
                2 => 0.15,
                _ => 0.05,
            };
            *isa_scores.entry(candidate.isa).or_insert(0.0) +=
                phase_weight * gap_weight * candidate.score * rank_weight;
        }
    }

    let path = if enable_spatial_coherence {
        viterbi_path(votes)
    } else {
        votes.iter()
            .map(|vote| vote.top_candidates.first().map(|c| c.isa).unwrap_or(IsaId::Unknown))
            .collect()
    };

    if !path.is_empty() {
        coherence_bonus(&path, votes, &mut isa_scores);
    }

    let mut ranked = isa_scores.into_iter().collect::<Vec<_>>();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    AggregationResult {
        isa_scores: ranked,
        path,
        code_fraction,
    }
}

fn phase_weight(phase_reached: u8) -> f32 {
    match phase_reached {
        0 => 0.0,
        1 => 0.30,
        2 => 0.80,
        3 => 1.00,
        4 => 0.90,
        _ => 0.70,
    }
}

fn candidate_probability(vote: &BlockVote, isa: IsaId) -> f32 {
    if !vote.is_code {
        return 0.0;
    }
    vote.top_candidates
        .iter()
        .find(|candidate| candidate.isa == isa)
        .map(CandidatePrediction::score)
        .unwrap_or(1.0e-6)
}

fn viterbi_path(votes: &[BlockVote]) -> Vec<IsaId> {
    if votes.is_empty() {
        return Vec::new();
    }

    let mut state_set = BTreeSet::<IsaId>::new();
    for vote in votes.iter().filter(|vote| vote.is_code) {
        for candidate in &vote.top_candidates {
            state_set.insert(candidate.isa);
        }
    }

    if state_set.is_empty() {
        return vec![IsaId::Unknown; votes.len()];
    }

    let states = state_set.into_iter().collect::<Vec<_>>();
    let n = states.len();
    let same_ln = 0.99f32.ln();
    let switch_ln = if n > 1 {
        (0.01f32 / (n as f32 - 1.0)).ln()
    } else {
        f32::NEG_INFINITY
    };

    let mut prev = vec![f32::NEG_INFINITY; n];
    let mut back = vec![vec![0usize; n]; votes.len()];

    for (s, state) in states.iter().enumerate() {
        prev[s] = emission_log_prob(&votes[0], *state, n);
    }

    for t in 1..votes.len() {
        let mut next = vec![f32::NEG_INFINITY; n];
        for (s, state) in states.iter().enumerate() {
            let emit = emission_log_prob(&votes[t], *state, n);
            let mut best_score = f32::NEG_INFINITY;
            let mut best_prev = 0usize;
            for p in 0..n {
                let transition = if p == s { same_ln } else { switch_ln };
                let candidate = prev[p] + transition + emit;
                if candidate > best_score {
                    best_score = candidate;
                    best_prev = p;
                }
            }
            next[s] = best_score;
            back[t][s] = best_prev;
        }
        prev = next;
    }

    let mut best_last = 0usize;
    for index in 1..n {
        if prev[index] > prev[best_last] {
            best_last = index;
        }
    }

    let mut path = vec![IsaId::Unknown; votes.len()];
    path[votes.len() - 1] = states[best_last];
    let mut current = best_last;
    for t in (1..votes.len()).rev() {
        current = back[t][current];
        path[t - 1] = states[current];
    }
    path
}

fn emission_log_prob(vote: &BlockVote, isa: IsaId, state_count: usize) -> f32 {
    if !vote.is_code {
        return (1.0f32 / state_count.max(1) as f32).ln();
    }
    candidate_probability(vote, isa).max(1.0e-6).ln()
}

fn coherence_bonus(path: &[IsaId], votes: &[BlockVote], isa_scores: &mut BTreeMap<IsaId, f32>) {
    for (index, isa) in path.iter().copied().enumerate() {
        if isa == IsaId::Unknown {
            continue;
        }
        if votes.get(index).map(|vote| vote.is_code).unwrap_or(false) {
            *isa_scores.entry(isa).or_insert(0.0) += 0.20;
        }
    }

    let mut run_start = 0usize;
    while run_start < path.len() {
        let isa = path[run_start];
        let mut run_end = run_start + 1;
        while run_end < path.len() && path[run_end] == isa {
            run_end += 1;
        }
        if isa != IsaId::Unknown {
            let run_len = (run_end - run_start) as f32;
            let bonus = 0.08 * run_len.sqrt();
            *isa_scores.entry(isa).or_insert(0.0) += bonus;
        }
        run_start = run_end;
    }
}

pub fn calibrated_confidence(isa_scores: &[(IsaId, f32)], code_fraction: f32) -> f32 {
    if isa_scores.is_empty() {
        return 0.0;
    }
    let top = isa_scores[0].1;
    let second = isa_scores.get(1).map(|(_, score)| *score).unwrap_or(0.0);
    let margin = if top > 0.0 { (top - second) / top.max(1.0e-6) } else { 0.0 };
    clamp01(0.55 * margin + 0.45 * code_fraction)
}
