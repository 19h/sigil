use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

const MAGIC: &[u8; 8] = b"SMKV0001";
const TRANSITIONS: usize = 256 * 256;
const SCALE: f32 = 256.0;

#[derive(Debug)]
pub struct MarkovModel {
    transitions: Box<[i16]>,
}

impl MarkovModel {
    pub fn train(samples: &[Vec<u8>]) -> Self {
        let alpha = 1u32;
        let mut counts = vec![alpha; TRANSITIONS];
        let mut row_totals = vec![256u32 * alpha; 256];

        for sample in samples {
            for pair in sample.windows(2) {
                let row = pair[0] as usize;
                let col = pair[1] as usize;
                counts[row * 256 + col] += 1;
                row_totals[row] += 1;
            }
        }

        let mut transitions = vec![0i16; TRANSITIONS];
        for row in 0..256 {
            let denom = row_totals[row] as f32;
            for col in 0..256 {
                let p = counts[row * 256 + col] as f32 / denom;
                let q = (p.log2() * SCALE)
                    .round()
                    .clamp(i16::MIN as f32, i16::MAX as f32);
                transitions[row * 256 + col] = q as i16;
            }
        }

        Self {
            transitions: transitions.into_boxed_slice(),
        }
    }

    pub fn score(&self, block: &[u8]) -> f32 {
        if block.len() < 2 {
            return 0.0;
        }
        let mut ll = 0i64;
        for pair in block.windows(2) {
            let idx = pair[0] as usize * 256 + pair[1] as usize;
            ll += self.transitions[idx] as i64;
        }
        ll as f32 / SCALE / (block.len() - 1) as f32
    }

    pub fn write_to_path(&self, path: &Path) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(MAGIC)?;
        let len = self.transitions.len() as u32;
        file.write_all(&len.to_le_bytes())?;
        for value in self.transitions.iter() {
            file.write_all(&value.to_le_bytes())?;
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
                "invalid markov model header",
            ));
        }
        let mut len_buf = [0u8; 4];
        file.read_exact(&mut len_buf)?;
        let len = u32::from_le_bytes(len_buf) as usize;
        if len != TRANSITIONS {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected markov transition table length",
            ));
        }
        let mut transitions = vec![0i16; len];
        for value in transitions.iter_mut() {
            let mut buf = [0u8; 2];
            file.read_exact(&mut buf)?;
            *value = i16::from_le_bytes(buf);
        }
        Ok(Self {
            transitions: transitions.into_boxed_slice(),
        })
    }
}
