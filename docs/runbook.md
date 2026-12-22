# RUNBOOK

## Build and test
```bash
cd ~/billo-audio-lab
cargo test
cargo run --release --bin analyze -- reports/fixtures/sine1k.wav
```

## Analyze a file
```bash
cargo run --release --bin analyze -- /path/to/file.wav
```

## Validate JSON
```bash
# requires a JSON Schema validator; output must satisfy schemas/audio_analysis.schema.json
```

## Deploy browser analyzer
```bash
cd ~/bse-designs/billo-soul
cp -R ~/billo-audio-lab/apps/audio-lab ./audio-lab
npx netlify-cli deploy --prod --dir=. --site=billo-tune
```

## Rollback
- Code: `git checkout` the previous commit (repo local; initialize if needed).
- DB: `drop schema audio_lab cascade;` only with explicit owner approval.
