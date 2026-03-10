
use std::collections::BTreeMap;

use crate::models::DictionaryModel;
use crate::taxonomy::IsaId;

pub fn train_dictionaries(
    corpus: &BTreeMap<IsaId, Vec<Vec<u8>>>,
    target_size: usize,
    compression_level: i32,
) -> BTreeMap<IsaId, DictionaryModel> {
    let mut out = BTreeMap::new();
    for (&isa, samples) in corpus {
        if samples.is_empty() {
            continue;
        }
        out.insert(
            isa,
            DictionaryModel::from_samples(samples, target_size, compression_level),
        );
    }
    out
}
