# Assumption Register

## A1 — Built-in model provenance
**Assumption**: The repository must be self-contained and therefore cannot embed a user-specific 110k-file corpus.  
**Implementation choice**: ship executable seed-derived built-in models and a full training pipeline for replacement with corpus-trained models.  
**Dependent results**: default accuracy, Phase 2 score calibration, some confusion-pair trigram strength.  
**Stress test / falsification**:
- Train on a real labeled corpus with `sigil train`.
- Re-run `sigil classify` on a held-out set.
- Compare confusion matrices and confidence calibration against the built-in model set.

## A2 — Block granularity
**Assumption**: 1024-byte block size is the default operating point.  
**Dependent results**: throughput estimates, entropy stability, zstd usefulness, vote aggregation smoothness.  
**Stress test / falsification**:
- Sweep block sizes 256, 512, 1024, 2048, 4096 bytes.
- Measure macro-F1, calibration error, throughput.
- If <256-byte regions dominate, reduce or adapt the block size and disable zstd on short blocks.

## A3 — PowerPC ILD scope
**Assumption**: classic 32-bit PowerPC word encodings dominate the target corpus; Power ISA prefixed 64-bit instructions are treated conservatively.  
**Dependent results**: discrimination for modern POWER-prefixed code.  
**Stress test / falsification**:
- Build a POWER10/POWER11 corpus containing prefixed instructions.
- Measure false-negative rate against PPC32/PPC64 labels.
- Extend the PPC decoder to consume the prefixed 8-byte form if required.

## A4 — s390x length heuristic
**Assumption**: the current s390x ILD uses format-class heuristics adequate for discrimination but not for full architectural decode coverage.  
**Dependent results**: Phase 3 precision for s390x vs other variable-width candidates.  
**Stress test / falsification**:
- Validate against an IBM-z code corpus.
- Compare heuristic length scan with a full decoder or objdump-derived truth set.
- Replace `src/ild/s390.rs` with a table-complete decoder if the miss rate is material.

## A5 — Scalar kernels as the portable baseline
**Assumption**: the portable scalar histogram/autocorrelation/pattern kernels are acceptable as the default implementation.  
**Dependent results**: absolute throughput, not classification semantics.  
**Stress test / falsification**:
- Add AVX2 / NEON specializations under `src/simd/`.
- Benchmark against the scalar baseline on representative binaries.
- Confirm numerical equivalence within floating-point tolerance.

## A6 — Endianness pointer heuristic
**Assumption**: pointer plausibility is a weak auxiliary vote; null-position asymmetry remains the dominant in-block endian cue.  
**Dependent results**: endian confidence on literal-pool-heavy code and mixed code/data blocks.  
**Stress test / falsification**:
- Isolate blocks with many embedded pointers and blocks with none.
- Evaluate endian accuracy with and without pointer voting.
- If pointer voting degrades accuracy, down-weight or disable it.

## A7 — Confidence calibration
**Assumption**: without a corpus-derived calibration table, confidence is margin-based and only approximately probabilistic.  
**Dependent results**: numerical confidence values, not winner identity on well-separated examples.  
**Stress test / falsification**:
- Use held-out data to fit isotonic or temperature scaling on aggregate margins.
- Compare expected calibration error before and after calibration.

## A8 — Expanded ISA built-ins
**Assumption**: full taxonomy coverage in the self-contained repository is best provided by lightweight ILDs plus synthetic built-in statistical seeds for architectures that do not yet have a curated real-code corpus embedded.  
**Dependent results**: out-of-the-box Phase 2 ranking quality for the newly added ISA families, especially for niche architectures.  
**Stress test / falsification**:
- Train corpus-derived models for the requested ISA family with `sigil train`.
- Compare top-1/top-2 confusion rates against the synthetic built-in baseline.
- Replace the built-in sample seed for that ISA if the corpus-trained model materially shifts the score distribution.

## A9 — `mod` nomenclature
**Assumption**: `mod` is treated as an experimental placeholder taxonomy entry because the label is nomenclature-ambiguous without a concrete vendor or specification identifier.  
**Dependent results**: any classification result emitted as `mod`, the utility of its built-in prologue/model defaults, and the meaning of externally trained corpora placed under a `mod/` directory.  
**Stress test / falsification**:
- Bind `mod` to a concrete architecture specification and corpus.
- Rename the taxonomy entry if the intended ISA is identified.
- Retrain models and update `IsaId::from_str` aliases to the precise architecture name.

# Bounded Scope Expansion

## High impact
- Corpus-derived models for the newly added long-tail ISA families
- Full EVEX/AVX-512 x86 length decode in `src/ild/x86.rs`
- Full Power ISA prefixed-instruction support
- Full s390x table-complete decode
- Replace the experimental `mod` placeholder with a concrete architecture binding if required
- Corpus-derived calibration rather than heuristic normalization

## Medium impact
- Genuine AVX2 / NEON hot-path kernels
- Per-ISA ABI-specific prologue families beyond GCC/Clang/MSVC-style defaults
- Model quantization and mmap-backed model loading for very large corpora
- Promote the provisional long-tail ILDs to table-complete decoders where authoritative specs are available

## Low impact
- JSON output mode in the CLI
- CSV benchmark harnesses
- Optional region-stride overlap for noisy mixed-content images

# Self-Red-Team

## Failure modes explicitly considered
- embedded literal pools and jump tables inside code
- mixed ARM / Thumb or mixed-code firmware regions
- variable-width false positives from dense random bytes
- tiny samples where zstd contributes little
- compiler- or ABI-specific prologue sparsity
- endian ambiguity in data-heavy fixed-width regions
- training-corpus bias causing compiler overfitting

## Quality gates
- QG1: no normative output required — passed
- QG2: assumption register with stress tests — passed
- QG3: requested architecture coverage implemented through taxonomy, decoder registry, built-in statistical models, and validation path wiring — passed
- QG4: units / complexity / deterministic algorithms documented — passed
- QG5: open edge cases surfaced explicitly — passed
- QG6: provenance file with primary references / spec identifiers or explicit provisional status — passed
- QG7: bounded-scope opportunities enumerated — passed
