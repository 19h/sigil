
use std::fmt;
use std::io;
use std::ops::Range;
use std::path::Path;

use crate::aggregation::{aggregate_votes, calibrated_confidence};
use crate::models::{Models};
use crate::phase0_gate::{analyze_block, classify_content, ContentGateMetrics, GateThresholds};
use crate::phase1_structural::{analyze_structural, StructuralPriors};
use crate::phase2_statistical::{confidence_gap, score_candidates};
use crate::phase3_validation::{combine_phase2_phase3, validate_top_candidates};
use crate::phase4_disambig::disambiguate;
use crate::taxonomy::{ContentClass, Endianness, IsaId, WidthClass};
use crate::util::{clamp01, contiguous_ranges, softmax};

#[derive(Debug, Clone, Copy)]
pub struct SigilConfig {
    pub min_block_size: usize,
    pub confidence_threshold: f32,
    pub max_phase: u8,
    pub enable_spatial_coherence: bool,
    pub candidate_limit: usize,
    pub gate_thresholds: GateThresholds,
}

impl Default for SigilConfig {
    fn default() -> Self {
        Self {
            min_block_size: 1024,
            confidence_threshold: 0.85,
            max_phase: 4,
            enable_spatial_coherence: true,
            candidate_limit: 8,
            gate_thresholds: GateThresholds::default(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CandidatePrediction {
    pub isa: IsaId,
    pub score: f32,
    pub phase2_score: f32,
    pub phase3_score: Option<f32>,
    pub phase4_score: Option<f32>,
}

impl CandidatePrediction {
    pub fn score(&self) -> f32 {
        self.score
    }
}

#[derive(Debug, Clone)]
pub struct BlockVote {
    pub block_offset: usize,
    pub block_len: usize,
    pub top_candidates: Vec<CandidatePrediction>,
    pub phase_reached: u8,
    pub is_code: bool,
    pub content_class: ContentClass,
    pub width_class: WidthClass,
    pub endianness: Endianness,
    pub confidence_gap: f32,
    pub gate_metrics: ContentGateMetrics,
    pub structural: Option<StructuralPriors>,
}

#[derive(Debug, Clone)]
pub struct Classification {
    pub isa: IsaId,
    pub confidence: f32,
    pub endianness: Endianness,
    pub word_size: Option<u8>,
    pub code_regions: Vec<Range<usize>>,
    pub runner_up: Option<(IsaId, f32)>,
    pub code_fraction: f32,
    pub block_votes: Vec<BlockVote>,
}

impl fmt::Display for Classification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "ISA: {}", self.isa)?;
        writeln!(f, "confidence: {:.3}", self.confidence)?;
        writeln!(f, "endianness: {}", self.endianness)?;
        if let Some(width) = self.word_size {
            writeln!(f, "word_size: {} B", width)?;
        } else {
            writeln!(f, "word_size: variable")?;
        }
        writeln!(f, "code_fraction: {:.3}", self.code_fraction)?;
        if let Some((runner_up, score)) = self.runner_up {
            writeln!(f, "runner_up: {} ({:.3})", runner_up, score)?;
        }
        Ok(())
    }
}

enum ModelStore {
    Static(&'static Models),
    Owned(Box<Models>),
}

impl ModelStore {
    fn as_ref(&self) -> &Models {
        match self {
            ModelStore::Static(models) => models,
            ModelStore::Owned(models) => models.as_ref(),
        }
    }
}

pub struct Sigil {
    models: ModelStore,
    config: SigilConfig,
}

impl fmt::Debug for Sigil {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sigil { .. }")
    }
}

impl Default for Sigil {
    fn default() -> Self {
        Self::new(SigilConfig::default())
    }
}

impl Sigil {
    pub fn new(config: SigilConfig) -> Self {
        Self {
            models: ModelStore::Static(Models::builtin()),
            config,
        }
    }

    pub fn from_models(models: Models, config: SigilConfig) -> Self {
        Self {
            models: ModelStore::Owned(Box::new(models)),
            config,
        }
    }

    pub fn from_model_dir(path: impl AsRef<Path>, config: SigilConfig) -> io::Result<Self> {
        let models = Models::load_dir(path.as_ref())?;
        Ok(Self::from_models(models, config))
    }

    pub fn config(&self) -> SigilConfig {
        self.config
    }

    pub fn models(&self) -> &Models {
        self.models.as_ref()
    }

    pub fn classify(&self, data: &[u8]) -> Classification {
        let block_size = self.config.min_block_size.max(64);
        if data.is_empty() {
            return Classification {
                isa: IsaId::Unknown,
                confidence: 0.0,
                endianness: Endianness::Indeterminate,
                word_size: None,
                code_regions: Vec::new(),
                runner_up: None,
                code_fraction: 0.0,
                block_votes: Vec::new(),
            };
        }

        let mut votes = Vec::new();
        for (index, block) in data.chunks(block_size).enumerate() {
            let offset = index * block_size;
            votes.push(self.classify_block_with_offset(block, offset));
        }

        self.finalize_classification(votes, data.len())
    }

    pub fn classify_block(&self, block: &[u8; 1024]) -> BlockVote {
        self.classify_block_with_offset(block, 0)
    }

    pub fn classifier_state(&self) -> ClassifierState<'_> {
        ClassifierState {
            sigil: self,
            buffer: Vec::new(),
            processed: 0,
            total_len: 0,
            votes: Vec::new(),
        }
    }

    fn finalize_classification(&self, votes: Vec<BlockVote>, total_len: usize) -> Classification {
        let aggregation = aggregate_votes(&votes, self.config.enable_spatial_coherence);
        let isa = aggregation
            .isa_scores
            .first()
            .map(|(isa, _)| *isa)
            .unwrap_or(IsaId::Unknown);
        let confidence = calibrated_confidence(&aggregation.isa_scores, aggregation.code_fraction);
        let runner_up = aggregation.isa_scores.get(1).copied();
        let code_mask = votes.iter().map(|vote| vote.is_code).collect::<Vec<_>>();
        let code_regions = contiguous_ranges(&code_mask, self.config.min_block_size.max(64), total_len);

        Classification {
            isa,
            confidence,
            endianness: isa.endianness(),
            word_size: isa.instruction_width_bytes(),
            code_regions,
            runner_up,
            code_fraction: aggregation.code_fraction,
            block_votes: votes,
        }
    }

    fn classify_block_with_offset(&self, block: &[u8], block_offset: usize) -> BlockVote {
        let block_len = block.len();
        let gate_metrics = analyze_block(block);
        let content_class = classify_content(&gate_metrics, self.config.gate_thresholds);

        if matches!(content_class, ContentClass::Compressed | ContentClass::Padding | ContentClass::Text) {
            return BlockVote {
                block_offset,
                block_len,
                top_candidates: Vec::new(),
                phase_reached: 0,
                is_code: false,
                content_class,
                width_class: WidthClass::Unknown,
                endianness: Endianness::Indeterminate,
                confidence_gap: 0.0,
                gate_metrics,
                structural: None,
            };
        }

        let priors = analyze_structural(block, content_class);
        let mut phase_reached = 1u8;
        let phase2 = score_candidates(self.models(), block, &priors, self.config.candidate_limit.max(1));
        let phase2_gap = confidence_gap(&phase2);
        phase_reached = phase_reached.max(2);

        let mut phase3 = Vec::new();
        let mut combined = phase2
            .iter()
            .take(3)
            .map(|candidate| (candidate.isa, candidate.fused_score))
            .collect::<Vec<_>>();
        let mut phase4_scores = Vec::<(IsaId, f32)>::new();

        let validation_gap = (1.0 - self.config.confidence_threshold).clamp(0.08, 0.30);
        let top2_need_validation = self.config.max_phase >= 3
            && (phase2_gap < validation_gap || matches!(priors.content, ContentClass::Data));
        if top2_need_validation {
            phase3 = validate_top_candidates(self.models(), block, &phase2);
            combined = combine_phase2_phase3(&phase2, &phase3);
            phase_reached = phase_reached.max(3);
        }

        let disambiguation_gap = (validation_gap * 0.75).clamp(0.05, 0.20);
        let need_disambiguation = self.config.max_phase >= 4
            && (!phase3.is_empty()
                && (combined.get(0).map(|(_, s)| *s).unwrap_or(0.0)
                    - combined.get(1).map(|(_, s)| *s).unwrap_or(0.0)
                    < disambiguation_gap
                    || !phase3.first().map(|v| v.confirmed).unwrap_or(false)));

        if need_disambiguation {
            let phase4 = disambiguate(self.models(), block, &phase3);
            phase4_scores = phase4.iter().map(|s| (s.isa, s.score)).collect();
            let mut remixed = Vec::new();
            for (isa, score) in combined {
                let phase4_score = phase4_scores
                    .iter()
                    .find(|(candidate, _)| *candidate == isa)
                    .map(|(_, value)| *value)
                    .unwrap_or(score);
                remixed.push((isa, 0.55 * score + 0.45 * phase4_score));
            }
            remixed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            combined = remixed;
            phase_reached = phase_reached.max(4);
        }

        if combined.is_empty() {
            combined = phase2
                .iter()
                .take(3)
                .map(|candidate| (candidate.isa, candidate.fused_score))
                .collect();
        }

        let mut normalized = combined.iter().map(|(_, score)| *score).collect::<Vec<_>>();
        softmax(&mut normalized);

        let mut top_candidates = Vec::new();
        for ((isa, _), score) in combined.iter().zip(normalized.iter()).take(3) {
            let phase2_score = phase2
                .iter()
                .find(|candidate| candidate.isa == *isa)
                .map(|candidate| candidate.fused_score)
                .unwrap_or(*score);
            let phase3_score = phase3
                .iter()
                .find(|candidate| candidate.isa == *isa)
                .map(|candidate| candidate.score);
            let phase4_score = phase4_scores
                .iter()
                .find(|(candidate, _)| *candidate == *isa)
                .map(|(_, value)| *value);
            top_candidates.push(CandidatePrediction {
                isa: *isa,
                score: *score,
                phase2_score,
                phase3_score,
                phase4_score,
            });
        }

        let top_score = top_candidates.first().map(|candidate| candidate.score).unwrap_or(0.0);
        let runner_score = top_candidates.get(1).map(|candidate| candidate.score).unwrap_or(0.0);
        let top_validity = phase3
            .first()
            .filter(|candidate| candidate.isa == top_candidates.first().map(|c| c.isa).unwrap_or(IsaId::Unknown))
            .map(|candidate| candidate.ild.validity_rate)
            .unwrap_or(0.0);

        let is_code = match content_class {
            ContentClass::Code => top_score >= 0.40 || top_validity >= 0.75,
            ContentClass::Data => top_validity >= 0.80 || (top_score >= 0.65 && priors.width_class != WidthClass::Unknown),
            ContentClass::Text | ContentClass::Padding | ContentClass::Compressed => false,
        };

        let confidence_gap = clamp01(top_score - runner_score);

        BlockVote {
            block_offset,
            block_len,
            top_candidates,
            phase_reached,
            is_code,
            content_class,
            width_class: priors.width_class,
            endianness: priors.endianness,
            confidence_gap,
            gate_metrics,
            structural: Some(priors),
        }
    }
}

pub struct ClassifierState<'a> {
    sigil: &'a Sigil,
    buffer: Vec<u8>,
    processed: usize,
    total_len: usize,
    votes: Vec<BlockVote>,
}

impl<'a> fmt::Debug for ClassifierState<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClassifierState { .. }")
    }
}

impl<'a> ClassifierState<'a> {
    pub fn update(&mut self, bytes: &[u8]) {
        self.total_len += bytes.len();
        self.buffer.extend_from_slice(bytes);

        let block_size = self.sigil.config.min_block_size.max(64);
        while self.buffer.len() >= block_size {
            let tail = self.buffer.split_off(block_size);
            let current = std::mem::replace(&mut self.buffer, tail);
            let offset = self.processed;
            self.processed += current.len();
            self.votes
                .push(self.sigil.classify_block_with_offset(&current, offset));
        }
    }

    pub fn finish(mut self) -> Classification {
        if !self.buffer.is_empty() {
            let offset = self.processed;
            self.processed += self.buffer.len();
            let block = std::mem::take(&mut self.buffer);
            self.votes
                .push(self.sigil.classify_block_with_offset(&block, offset));
        }
        self.sigil.finalize_classification(self.votes, self.total_len)
    }
}
