
use std::collections::BTreeMap;

use crate::models::MarkovModel;
use crate::taxonomy::IsaId;

pub fn train_markov_models(corpus: &BTreeMap<IsaId, Vec<Vec<u8>>>) -> BTreeMap<IsaId, MarkovModel> {
    let mut out = BTreeMap::new();
    for (&isa, samples) in corpus {
        if samples.is_empty() {
            continue;
        }
        out.insert(isa, MarkovModel::train(samples));
    }
    out
}
