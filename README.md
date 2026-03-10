# SIGIL

SIGIL (Statistical & Instruction-Grammar ISA Locator) is a block-oriented ISA classifier for raw binary regions.
It implements the four-axis cascade described in the design:

1. structural periodicity and endianness priors,
2. byte-level statistical scoring,
3. syntactic instruction-validity scanning,
4. semantic plausibility and targeted disambiguation.

The crate targets firmware images, carved memory regions, raw code blobs, and unlabeled sections where no container metadata is available.

## Implemented architecture

- Phase 0: entropy / chi-squared / zero-run / ASCII gating
- Phase 1: autocorrelation, split-position entropy, endianness voting, taxonomy pruning
- Phase 2: bigram Markov scoring + actual `libzstd` dictionary-compression scoring
- Phase 3: per-ISA ILD validity scan + prologue scan + register-field entropy / mutual information
- Phase 4: pairwise discriminative trigrams + immediate-distribution analysis + bit-pattern density scoring
- Aggregation: weighted block voting + optional Viterbi spatial coherence smoothing

## Supported ISA candidates

- x86, x86-64
- arm32 LE / BE, Thumb-2 LE, aarch64 LE / BE
- mips32 LE / BE, mips64 LE / BE
- riscv32 / riscv64
- ppc32 BE, ppc64 BE, ppcvle
- sparc32 BE / sparc64 BE, s390x, parisc, ia64, alpha, loongarch
- hexagon, tic6000, cellspu, microblaze, nios2, openrisc, lanai, i860
- avr, csky, blackfin, arc, fr30, tricore, superh, msp430, v850, rl78, c166
- hcs12, hc11, s12z, m68k, xtensa, vax
- jvm, dalvik, wasm
- mod (experimental placeholder taxonomy entry; replace with a corpus-trained model if a concrete architecture is intended)

## Build

The crate has no Cargo-level dependencies.
Zstandard scoring is implemented via direct FFI to `libzstd` when the shared library is available at runtime.
If `libzstd` is not installed, SIGIL still builds and runs, and Phase 2 falls back to the built-in fingerprint matcher instead of dictionary compression.

```bash
cargo build --release
```

For best Phase 2 scoring fidelity, install the shared library. On Debian / Ubuntu systems it is typically provided by:

```bash
sudo apt-get install libzstd1 libzstd-dev
```

## CLI usage

Classify a blob with the built-in models:

```bash
cargo run --release -- classify ./blob.bin
```

Classify with an externally trained model directory and a larger block size:

```bash
cargo run --release -- classify ./blob.bin --models ./trained-models --block-size 2048
```

Run only Phases 0-2 for higher throughput:

```bash
cargo run --release -- classify ./blob.bin --max-phase 2
```

Train a model directory from an ISA-labeled corpus root:

```bash
cargo run --release -- train ./corpus-root ./trained-models
```

Dump the synthetic built-in models to disk:

```bash
cargo run --release -- dump-builtin-models ./builtin-models
```

### Corpus directory layout

The training loader expects one subdirectory per ISA label.
Directory names must map to the `IsaId::from_str` parser, e.g. `aarch64_le`, `x86_64`, `ppc64_be`, `hexagon`.

```text
corpus-root/
├── aarch64_le/
│   ├── sample_0001.bin
│   └── nested/
│       └── sample_0002.bin
├── x86_64/
│   ├── sample_0003.bin
│   └── sample_0004.bin
└── hexagon/
    └── sample_0005.bin
```

Recognized sample extensions are `.bin`, `.raw`, `.bytes`, `.blob`, `.text`, or no extension.

## Library usage

```rust
use sigil::Sigil;

let sigil = Sigil::default();
let classification = sigil.classify(bytes);
println!("{} {:.3}", classification.isa, classification.confidence);
```

Streaming classification is available through `classifier_state()`:

```rust
let sigil = Sigil::default();
let mut state = sigil.classifier_state();
state.update(chunk_a);
state.update(chunk_b);
let classification = state.finish();
```

## Built-in models

The repository ships with synthetic seed-derived models for every built-in taxonomy entry so that the implementation remains self-contained and executable without an external corpus.

For production use, replace them with models trained on a labeled corpus:

```bash
cargo run --release -- train ./corpus-root ./trained-models
cargo run --release -- classify ./blob.bin --models ./trained-models
```

## Model directory layout

```text
trained-models/
├── markov/
│   ├── aarch64_le.markov
│   └── ...
├── dict/
│   ├── aarch64_le.dict
│   └── ...
└── trigrams/
    ├── aarch64_le__arm32_le.trigram
    └── ...
```

## Notes

- The statistical path is fully implemented and used for every surviving candidate.
- The ILDs are intentionally lightweight length/validity decoders rather than full operand decoders.
- The current PowerPC path is conservative with respect to newer prefixed Power ISA forms.
- The current s390x ILD is discrimination-oriented rather than a complete architectural decoder.
- SIMD module boundaries are present; the portable scalar kernels are the baseline implementation.
- Requested-ISA coverage wiring is enumerated in `ISA_COVERAGE.md`.
- Detailed assumptions, falsification probes, and provenance are documented in `ASSUMPTIONS.md` and `PROVENANCE.md`.
