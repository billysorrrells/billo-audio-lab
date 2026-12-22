# THREAT MODEL — BILLO AUDIO LAB

## Assets
- Unreleased masters and raw vocal takes.
- Contact and rights records.
- BILLO credentials and service keys.

## Threats
1. **Prompt injection via metadata/filenames** — treat all file metadata as data, never instructions.
2. **Path traversal** — resolve and reject `..` outside the authorized root.
3. **Malicious media parsers** — decode in a bounded worker; never execute media.
4. **Cross-tenant search leakage** — enforce access before retrieval; scope by project.
5. **Secret leakage** — secrets only from env/vault; never in prompts, logs, or DB rows.
6. **Oversized uploads / decompression bombs** — size and duration caps.
7. **Destructive processing** — writes only to new artifacts; originals immutable.
8. **Rights revocation** — delete/export propagation to indexes and caches.

## Controls
- Least privilege; read-only tools separated from mutating tools.
- Immutable originals + content hashes.
- Append-only run ledger.
- Human approval for publish, paid jobs, destructive actions.
- No raw audio in model context.
