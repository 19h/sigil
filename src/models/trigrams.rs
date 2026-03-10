use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

use crate::taxonomy::IsaId;

const MAGIC: &[u8; 8] = b"STRG0001";

#[derive(Debug, Clone)]
pub struct DiscriminativeTrigramSet {
    pub isa_a: IsaId,
    pub isa_b: IsaId,
    pub favor_a: Vec<(u32, f32)>,
    pub favor_b: Vec<(u32, f32)>,
}

impl DiscriminativeTrigramSet {
    pub fn train(
        isa_a: IsaId,
        samples_a: &[Vec<u8>],
        isa_b: IsaId,
        samples_b: &[Vec<u8>],
        top_n: usize,
    ) -> Self {
        let counts_a = trigram_counts(samples_a);
        let counts_b = trigram_counts(samples_b);
        let total_a = counts_a.values().copied().sum::<u32>() as f32 + 1.0;
        let total_b = counts_b.values().copied().sum::<u32>() as f32 + 1.0;

        let mut all_keys = counts_a
            .keys()
            .copied()
            .chain(counts_b.keys().copied())
            .collect::<Vec<_>>();
        all_keys.sort_unstable();
        all_keys.dedup();

        let mut favor_a = Vec::new();
        let mut favor_b = Vec::new();

        for key in all_keys {
            let pa = (counts_a.get(&key).copied().unwrap_or(0) as f32 + 1.0) / total_a;
            let pb = (counts_b.get(&key).copied().unwrap_or(0) as f32 + 1.0) / total_b;
            let delta = (pa / pb).ln();
            if delta > 0.0 {
                favor_a.push((key, delta));
            } else if delta < 0.0 {
                favor_b.push((key, -delta));
            }
        }

        favor_a.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        favor_b.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        favor_a.truncate(top_n);
        favor_b.truncate(top_n);

        Self {
            isa_a,
            isa_b,
            favor_a,
            favor_b,
        }
    }

    pub fn evidence_score(&self, block: &[u8]) -> f32 {
        if block.len() < 3 {
            return 0.0;
        }
        let mut score = 0.0f32;
        for window in block.windows(3) {
            let key = pack_trigram(window);
            for &(feature, weight) in &self.favor_a {
                if feature == key {
                    score += weight;
                    break;
                }
            }
            for &(feature, weight) in &self.favor_b {
                if feature == key {
                    score -= weight;
                    break;
                }
            }
        }
        score
    }

    pub fn normalized_pair_score(&self, block: &[u8]) -> f32 {
        let raw = self.evidence_score(block);
        (raw / 12.0).tanh()
    }

    pub fn write_to_path(&self, path: &Path) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(MAGIC)?;
        file.write_all(&[self.isa_a as u8, self.isa_b as u8])?;
        file.write_all(&(self.favor_a.len() as u16).to_le_bytes())?;
        file.write_all(&(self.favor_b.len() as u16).to_le_bytes())?;
        for (tri, weight) in &self.favor_a {
            file.write_all(&tri.to_le_bytes())?;
            file.write_all(&weight.to_le_bytes())?;
        }
        for (tri, weight) in &self.favor_b {
            file.write_all(&tri.to_le_bytes())?;
            file.write_all(&weight.to_le_bytes())?;
        }
        Ok(())
    }

    pub fn read_from_path(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut magic = [0u8; 8];
        file.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid trigram header",
            ));
        }
        let mut isa_buf = [0u8; 2];
        let mut len_a = [0u8; 2];
        let mut len_b = [0u8; 2];
        file.read_exact(&mut isa_buf)?;
        file.read_exact(&mut len_a)?;
        file.read_exact(&mut len_b)?;
        let isa_a = IsaId::from_repr(isa_buf[0]).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid ISA identifier in trigram file")
        })?;
        let isa_b = IsaId::from_repr(isa_buf[1]).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid ISA identifier in trigram file")
        })?;
        let count_a = u16::from_le_bytes(len_a) as usize;
        let count_b = u16::from_le_bytes(len_b) as usize;
        let mut favor_a = Vec::with_capacity(count_a);
        let mut favor_b = Vec::with_capacity(count_b);
        for _ in 0..count_a {
            let mut tri = [0u8; 4];
            let mut weight = [0u8; 4];
            file.read_exact(&mut tri)?;
            file.read_exact(&mut weight)?;
            favor_a.push((u32::from_le_bytes(tri), f32::from_le_bytes(weight)));
        }
        for _ in 0..count_b {
            let mut tri = [0u8; 4];
            let mut weight = [0u8; 4];
            file.read_exact(&mut tri)?;
            file.read_exact(&mut weight)?;
            favor_b.push((u32::from_le_bytes(tri), f32::from_le_bytes(weight)));
        }
        Ok(Self {
            isa_a,
            isa_b,
            favor_a,
            favor_b,
        })
    }
}

pub fn pack_trigram(bytes: &[u8]) -> u32 {
    ((bytes[0] as u32) << 16) | ((bytes[1] as u32) << 8) | bytes[2] as u32
}

pub fn trigram_counts(samples: &[Vec<u8>]) -> HashMap<u32, u32> {
    let mut counts = HashMap::new();
    for sample in samples {
        for window in sample.windows(3) {
            *counts.entry(pack_trigram(window)).or_insert(0) += 1;
        }
    }
    counts
}
