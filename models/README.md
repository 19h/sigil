# Model assets

This directory is intentionally lightweight in the repository snapshot.
The executable library ships with synthetic built-in models assembled at runtime from seed corpora in `src/models/builtin.rs`.

To emit a persistent trained model directory from an ISA-labeled corpus root:

```bash
cargo run --release -- train ./corpus-root ./trained-models
```

To serialize the built-in synthetic models:

```bash
cargo run --release -- dump-builtin-models ./builtin-models
```

Persisted model layout:

```text
trained-models/
├── markov/
├── dict/
└── trigrams/
```
