use crate::simd::pattern_match::masked_match_at;
use crate::taxonomy::{CompilerHint, IsaId};

#[derive(Debug, Clone)]
pub struct ProloguePattern {
    pub pattern: Box<[u8]>,
    pub mask: Box<[u8]>,
    pub isa: IsaId,
    pub compiler_hint: CompilerHint,
    pub weight: f32,
}

impl ProloguePattern {
    pub fn new(
        pattern: &[u8],
        mask: &[u8],
        isa: IsaId,
        compiler_hint: CompilerHint,
        weight: f32,
    ) -> Self {
        Self {
            pattern: pattern.to_vec().into_boxed_slice(),
            mask: mask.to_vec().into_boxed_slice(),
            isa,
            compiler_hint,
            weight,
        }
    }

    pub fn matches_at(&self, block: &[u8], offset: usize) -> bool {
        masked_match_at(block, &self.pattern, &self.mask, offset)
    }
}

pub fn count_matches(block: &[u8], isa: IsaId, patterns: &[ProloguePattern]) -> usize {
    let mut total = 0usize;
    for pattern in patterns.iter().filter(|p| p.isa == isa) {
        if pattern.pattern.len() > block.len() {
            continue;
        }
        for offset in 0..=(block.len() - pattern.pattern.len()) {
            if pattern.matches_at(block, offset) {
                total += 1;
            }
        }
    }
    total
}
