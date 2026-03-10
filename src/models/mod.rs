pub mod builtin;
pub mod dict;
pub mod markov;
pub mod prologues;
pub mod trigrams;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::OnceLock;

use crate::taxonomy::{IsaBitSet, IsaId, ALL_ISAS};
use crate::util::sorted_pair;

pub use dict::{train_raw_dictionary, DictionaryModel};
pub use markov::MarkovModel;
pub use prologues::ProloguePattern;
pub use trigrams::DiscriminativeTrigramSet;

#[derive(Debug)]
pub struct Models {
    markov: BTreeMap<IsaId, MarkovModel>,
    dictionaries: BTreeMap<IsaId, DictionaryModel>,
    prologues: Vec<ProloguePattern>,
    trigram_pairs: BTreeMap<(IsaId, IsaId), DiscriminativeTrigramSet>,
}

impl Models {
    pub fn builtin() -> &'static Self {
        static MODELS: OnceLock<Models> = OnceLock::new();
        MODELS.get_or_init(builtin::build_builtin_models)
    }

    pub fn has_isa(&self, isa: IsaId) -> bool {
        self.markov.contains_key(&isa) && self.dictionaries.contains_key(&isa)
    }

    pub fn supported_isas(&self) -> IsaBitSet {
        let mut set = IsaBitSet::empty();
        for isa in self.markov.keys().copied() {
            if self.dictionaries.contains_key(&isa) {
                set.insert(isa);
            }
        }
        set
    }

    pub fn markov(&self, isa: IsaId) -> Option<&MarkovModel> {
        self.markov.get(&isa)
    }

    pub fn dictionary(&self, isa: IsaId) -> Option<&DictionaryModel> {
        self.dictionaries.get(&isa)
    }

    pub fn prologues(&self) -> &[ProloguePattern] {
        &self.prologues
    }

    pub fn trigram_pair(&self, isa_a: IsaId, isa_b: IsaId) -> Option<&DiscriminativeTrigramSet> {
        let key = sorted_pair(isa_a, isa_b);
        self.trigram_pairs.get(&key)
    }

    pub fn from_corpus(corpus: &BTreeMap<IsaId, Vec<Vec<u8>>>) -> Self {
        let mut markov = BTreeMap::new();
        let mut dictionaries = BTreeMap::new();

        for (&isa, samples) in corpus {
            if samples.is_empty() {
                continue;
            }
            markov.insert(isa, MarkovModel::train(samples));
            dictionaries.insert(isa, DictionaryModel::from_samples(samples, 32 * 1024, 1));
        }

        let mut trigram_pairs = BTreeMap::new();
        let isas = corpus.keys().copied().collect::<Vec<_>>();
        for left in 0..isas.len() {
            for right in (left + 1)..isas.len() {
                let isa_a = isas[left];
                let isa_b = isas[right];
                let pair = DiscriminativeTrigramSet::train(
                    isa_a,
                    &corpus[&isa_a],
                    isa_b,
                    &corpus[&isa_b],
                    32,
                );
                trigram_pairs.insert(sorted_pair(isa_a, isa_b), pair);
            }
        }

        Self {
            markov,
            dictionaries,
            prologues: builtin::builtin_prologues(),
            trigram_pairs,
        }
    }

    pub fn save_dir(&self, root: &Path) -> io::Result<()> {
        fs::create_dir_all(root.join("markov"))?;
        fs::create_dir_all(root.join("dict"))?;
        fs::create_dir_all(root.join("trigrams"))?;

        for isa in ALL_ISAS {
            if let Some(model) = self.markov(isa) {
                model.write_to_path(&root.join("markov").join(format!("{}.markov", isa.as_str())))?;
            }
            if let Some(dict) = self.dictionary(isa) {
                dict.write_to_path(&root.join("dict").join(format!("{}.dict", isa.as_str())))?;
            }
        }

        for ((isa_a, isa_b), set) in &self.trigram_pairs {
            let name = format!("{}__{}.trigram", isa_a.as_str(), isa_b.as_str());
            set.write_to_path(&root.join("trigrams").join(name))?;
        }

        Ok(())
    }

    pub fn load_dir(root: &Path) -> io::Result<Self> {
        let mut markov = BTreeMap::new();
        let mut dictionaries = BTreeMap::new();
        let mut trigram_pairs = BTreeMap::new();

        for isa in ALL_ISAS {
            let markov_path = root.join("markov").join(format!("{}.markov", isa.as_str()));
            if markov_path.exists() {
                markov.insert(isa, MarkovModel::read_from_path(&markov_path)?);
            }
            let dict_path = root.join("dict").join(format!("{}.dict", isa.as_str()));
            if dict_path.exists() {
                dictionaries.insert(isa, DictionaryModel::read_from_path(&dict_path)?);
            }
        }

        let trigram_root = root.join("trigrams");
        if trigram_root.exists() {
            for entry in fs::read_dir(&trigram_root)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("trigram") {
                    continue;
                }
                let set = DiscriminativeTrigramSet::read_from_path(&path)?;
                trigram_pairs.insert(sorted_pair(set.isa_a, set.isa_b), set);
            }
        }

        if markov.is_empty() || dictionaries.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "model directory does not contain markov and dictionary models",
            ));
        }

        Ok(Self {
            markov,
            dictionaries,
            prologues: builtin::builtin_prologues(),
            trigram_pairs,
        })
    }
}
