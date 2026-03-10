
use std::collections::BTreeMap;

use crate::models::DiscriminativeTrigramSet;
use crate::taxonomy::IsaId;
use crate::util::sorted_pair;

pub fn select_discriminative_trigrams(
    corpus: &BTreeMap<IsaId, Vec<Vec<u8>>>,
    top_n: usize,
) -> BTreeMap<(IsaId, IsaId), DiscriminativeTrigramSet> {
    let mut out = BTreeMap::new();
    let isas = corpus.keys().copied().collect::<Vec<_>>();
    for left in 0..isas.len() {
        for right in (left + 1)..isas.len() {
            let isa_a = isas[left];
            let isa_b = isas[right];
            let set = DiscriminativeTrigramSet::train(
                isa_a,
                &corpus[&isa_a],
                isa_b,
                &corpus[&isa_b],
                top_n,
            );
            out.insert(sorted_pair(isa_a, isa_b), set);
        }
    }
    out
}
