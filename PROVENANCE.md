# Provenance

## Primary architecture references

- Intel 64 and IA-32 Architectures Software Developer’s Manual, Basic Architecture + Instruction Set Reference, Order Numbers 253665 / 253666 / 253667 / 326018 / 334569. Opcode maps and instruction formats used for x86/x86-64 ILD structure.
- Arm Architecture Reference Manual ARMv7-A and ARMv7-R Edition, DDI0406. Used for ARM condition field semantics and ARM instruction encoding families.
- Arm A64 Instruction Set Architecture, DDI0596 / DDI0602 HTML/PDF editions. Used for AArch64 fixed 32-bit encoding family structure.
- The RISC-V Instruction Set Manual, Volume I: Unprivileged Architecture, version lineage including v20240411. Used for opcode-map and compressed-instruction length rules.
- Qualcomm Hexagon V73 / V75 Programmer’s Reference Manuals, document family 80-N2040-5x. Used for 32-bit word encoding and packet/loop parse-bit placement.
- LLVM Hexagon backend source (`HexagonAsmBackend.cpp`). Used to cross-check parse-bit values `0x00004000` and `0x0000c000`.
- OpenPOWER Foundation, Power ISA Version 3.1C (2024-05-26). Used for Power/PowerPC opcode-family structure; current ILD targets the classic 32-bit word form conservatively.
- SPARC Architecture Manual, Version 9, document identifier SAV09R1459912. Used for SPARC format families.
- IBM z/Architecture Principles of Operation, SA22-7832 series. Used for s390x instruction-format class assumptions.
- Zstandard manual / `zstd.h`, API family around `ZSTD_createCDict`, `ZSTD_compress_usingCDict`, `ZSTD_compressBound`, `ZSTD_isError`. Runtime target library: system `libzstd.so.1.5.7`.

## External code provenance

- No third-party source code was copied into the repository.
- The implementation uses direct FFI declarations against the system `libzstd` C API.
- No vendored crate code is included.

## Algorithmic choices

1. **Phase 0 gating**  
   Single-pass byte histogram, Shannon entropy, chi-squared against uniformity, ASCII ratio, and zero-run maxima.  
   Time: `O(n)` per block. Space: `O(256)`.

2. **Phase 1 structural priors**  
   Equality-based autocorrelation for candidate periods, split-position entropy by modular byte position, and endian asymmetry heuristics.  
   Time: `O(k·n)` with fixed small `k = 6` periods. Space: `O(4·256)` for split histograms.

3. **Phase 2 statistical scoring**  
   - Bigram Markov log-likelihood using a dense `256 × 256` matrix per ISA.  
     Time: `O(n)` per candidate. Space: `O(65536)` entries per model.
   - libzstd dictionary compression ratio using pre-digested raw-content dictionaries.  
     Time: approximately `O(n)` per candidate with library-dependent constant factors.  
     Space: dictionary size + transient compression buffer.

4. **Phase 3 validation**  
   Per-ISA ILD scan with best-offset selection; prologue masked-pattern scan; fixed-width register-field entropy and mutual information.  
   Time: `O(n)` per candidate for each component. Space: constant for ILD; `O(r²)` for small register-joint histograms where `r ≤ 32`.

5. **Phase 4 disambiguation**  
   Pairwise discriminative trigram evidence, immediate-profile extraction, and ISA-specific bit-density heuristics.  
   Time: `O(n + f)` where `f` is the number of stored discriminative features for the candidate pair. Space: `O(f)`.

6. **Aggregation**  
   Weighted block voting optionally smoothed by Viterbi decoding over a small ISA state space.  
   Time: `O(B · S²)` for `B` blocks and `S` retained states. Space: `O(B · S)` if backpointers are retained.

## Serialization formats

- `.markov`  
  Magic header + dense little-endian `i16` transition table.
- `.dict`  
  Magic header + compression level + raw dictionary bytes.
- `.trigram`  
  Magic header + ISA pair identifiers + packed trigrams with `f32` weights.

## Known provenance-sensitive limits

- Built-in models are synthetic seed-derived and not representative of all toolchains.  
  This is an implementation packaging choice, not a claim of production-grade calibration.
- Power ISA prefixed forms and complete s390x decode tables are intentionally conservative in the current ILD.


## Expanded ISA coverage status

- The newly added ISA families are wired through taxonomy, candidate pruning, ILD dispatch, Phase 3 validation, and built-in model generation.
- For x86/x86-64, Arm/AArch64, RISC-V, PowerPC, SPARC, s390x, and Hexagon, the implementation cites specific architecture manuals above and the corresponding ILDs are grounded in those encoding families.
- For the long-tail families added in this update (avr, csky, hcs12, jvm, microblaze, nios2, ppcvle, vax, alpha, blackfin, dalvik, lanai, openrisc, wasm, arc, c166, fr30, i860, loongarch, parisc, rl78, superh, tricore, cellspu, hc11, ia64, m68k, msp430, s12z, tic6000, v850, xtensa), the current implementation uses lightweight discrimination-oriented ILDs and synthetic built-in statistical seeds. Their built-in models are packaging defaults rather than corpus-calibrated production models.
- `mod` remains an explicitly provisional taxonomy entry because the label is ambiguous without a specification identifier.

## Provenance discipline for the long-tail ISA set

- No third-party decoder source code was copied into the repository.
- The added decoder modules were implemented as original lightweight length/validity heuristics.
- When hardening a specific long-tail ISA for production, pin the exact architecture manual / ABI / toolchain reference in this file and retrain the corresponding statistical models from a labeled corpus.
