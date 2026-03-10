# Requested ISA Coverage

The following table records the requested ISA set, the corresponding taxonomy entries, and the decoder module used by SIGIL.
All listed entries are wired through taxonomy parsing, ILD dispatch, Phase 3 validation, and built-in statistical model generation.

| Requested label | Taxonomy coverage | ILD module(s) | Built-in model status | Notes |
|---|---|---|---|---|
| aarch64 | `aarch64_le`, `aarch64_be` | `src/ild/aarch64.rs` | present | generic label resolves to `aarch64_le` |
| avr | `avr` | `src/ild/extra_mixed.rs` | present | mixed-width lightweight ILD |
| csky | `csky` | `src/ild/extra_mixed.rs` | present | mixed-width lightweight ILD |
| hcs12 | `hcs12` | `src/ild/extra_variable.rs` | present | variable-width lightweight ILD |
| jvm | `jvm` | `src/ild/extra_variable.rs` | present | bytecode ILD |
| microblaze | `microblaze` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| nios2 | `nios2` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| ppcvle | `ppcvle` | `src/ild/extra_mixed.rs` | present | mixed-width VLE path |
| s390x | `s390x` | `src/ild/s390.rs` | present | discrimination-oriented ILD |
| vax | `vax` | `src/ild/extra_variable.rs` | present | variable-width lightweight ILD |
| alpha | `alpha` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| blackfin | `blackfin` | `src/ild/extra_mixed.rs` | present | mixed-width lightweight ILD |
| dalvik | `dalvik` | `src/ild/extra_variable.rs` | present | bytecode ILD |
| hexagon | `hexagon` | `src/ild/hexagon.rs` | present | packet-aware ILD |
| lanai | `lanai` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| mips | `mips32_le`, `mips32_be`, `mips64_le`, `mips64_be` | `src/ild/mips.rs` | present | generic label resolves to `mips32_le` |
| openrisc | `openrisc` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| riscv | `riscv32`, `riscv64` | `src/ild/riscv.rs` | present | generic label resolves to `riscv32` |
| sparc | `sparc32_be`, `sparc64_be` | `src/ild/sparc.rs` | present | generic label resolves to `sparc32_be` |
| wasm | `wasm` | `src/ild/extra_variable.rs` | present | bytecode ILD |
| arc | `arc` | `src/ild/extra_mixed.rs` | present | mixed-width lightweight ILD |
| c166 | `c166` | `src/ild/extra_variable.rs` | present | variable-width lightweight ILD |
| fr30 | `fr30` | `src/ild/extra_mixed.rs` | present | mixed-width lightweight ILD |
| i860 | `i860` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| loongarch | `loongarch` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| mod | `mod` | `src/ild/extra_variable.rs` | present | provisional taxonomy entry |
| parisc | `parisc` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| rl78 | `rl78` | `src/ild/extra_variable.rs` | present | variable-width lightweight ILD |
| superh | `superh` | `src/ild/extra_fixed.rs` | present | fixed-16 lightweight ILD |
| tricore | `tricore` | `src/ild/extra_mixed.rs` | present | mixed-width lightweight ILD |
| x86 | `x86`, `x86_64` | `src/ild/x86.rs` | present | generic label resolves to `x86` |
| arm | `arm32_le`, `arm32_be`, `thumb2_le` | `src/ild/arm32.rs`, `src/ild/thumb2.rs` | present | generic label resolves to `arm32_le` |
| cellspu | `cellspu` | `src/ild/extra_fixed.rs` | present | fixed-width lightweight ILD |
| hc11 | `hc11` | `src/ild/extra_variable.rs` | present | variable-width lightweight ILD |
| ia64 | `ia64` | `src/ild/extra_fixed.rs` | present | bundle-oriented lightweight ILD |
| m68k | `m68k` | `src/ild/extra_variable.rs` | present | variable-width lightweight ILD |
| msp430 | `msp430` | `src/ild/extra_mixed.rs` | present | mixed-width lightweight ILD |
| ppc | `ppc32_be`, `ppc64_be` | `src/ild/ppc.rs` | present | generic label resolves to `ppc32_be` |
| s12z | `s12z` | `src/ild/extra_variable.rs` | present | variable-width lightweight ILD |
| tic6000 | `tic6000` | `src/ild/extra_fixed.rs` | present | VLIW-oriented lightweight ILD |
| v850 | `v850` | `src/ild/extra_mixed.rs` | present | mixed-width lightweight ILD |
| xtensa | `xtensa` | `src/ild/extra_variable.rs` | present | variable-width lightweight ILD |

## Audit hooks

- Alias resolution checks are recorded in `tests/coverage.rs`.
- Built-in model coverage checks are recorded in `tests/coverage.rs`.
- Decoder registry coverage checks are recorded in `tests/coverage.rs`.
