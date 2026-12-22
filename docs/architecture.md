# ARCHITECTURE

```
WAV/audio ──► crates/audio-analysis (Rust, deterministic)
                    │  peak/RMS/DC/crest/clipping/silence
                    │  FFT spectrum, centroid
                    │  lufs_approx (NOT conformant)
                    ▼
             JSON (schemas/audio_analysis.schema.json)
                    │
      ┌─────────────┼──────────────┐
      ▼             ▼              ▼
  BILLO audio_lab  eval/        browser analyzer
  (assets,         gold_cases   (Web Audio, canvas)
   measurements,
   concepts)
```

## Boundaries
- Deterministic code for numbers; the model never invents measurements.
- Originals immutable; renders are new artifacts with hashes.
- `lufs_approx` is a teaching meter, not a delivery spec.
- Browser analyzer is a UI slice; the Rust CLI is the reference.

## Next milestones
1. BS.1770 conformance + true peak.
2. AudioWorklet + WASM build of the Rust core.
3. Licensed corpus + retrieval.
4. Independent eval harness.
