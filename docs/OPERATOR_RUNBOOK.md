# Operator Runbook

This runbook documents standard execution, recovery, verification, and release commands for ManyTongues.

## Environment Health and Storage Bounds

```bash
make doctor
```

Verify that total attributed local workspace storage stays under the `5,000,000,000` byte cap (`storage_within_5gb_budget: true`) and confirm `.mtvoc` and `.mtw` SHA-256 digests match.

## Running the Offline Translation Server and Web UI

```bash
make build
./target/release/manytongues serve \
  --model models/manytongues_seed17.mtw \
  --vocab models/manytongues.mtvoc \
  --tm-corpus data/processed/train.jsonl \
  --matrix evidence/runs/latest/capability_matrix.json \
  --web-dir web/dist \
  --port 8791
```

Open `http://127.0.0.1:8791` to access the Workbench, Glossary & Jargon manager, Batch Queue, Language Matrix, Script & Bidi Lab, and Diagnostics tabs.

## Failure and Recovery Procedures

1. **Corrupted `.mtw` or `.mtvoc` Artifact**
   - Symptom: `ARTIFACT_CHECKSUM_MISMATCH` on startup or `manytongues doctor`.
   - Recovery: Re-run `manytongues vocab train` or re-export the `.mtw` checkpoint from `python/manytongues_ml/cli.py`. Do not bypass SHA-256 checks.
2. **Batch Job Interrupted Mid-Document**
   - Symptom: Job remains in `running` or `paused` state in `data/manytongues.db` after server restart.
   - Recovery: Query `GET /api/v1/batch/{job_id}` or enter the job UUID in the Web UI Batch Queue tab and click **Resume**.
3. **Unsupported Language Pair or Unseen Script**
   - Symptom: API returns HTTP `422` (`UNSUPPORTED_LANGUAGE_PAIR`) or caps confidence at `<= 0.45` (`unvalidated_preview`).
   - Recovery: Select a validated launch direction from the Language Matrix tab or register and train a new language descriptor in `LanguageRegistry`.
4. **Split Leakage Guard Triggered**
   - Symptom: `CORPUS_LEAKAGE_DETECTED` during `corpus partition` or `corpus check-leakage`.
   - Recovery: Re-run `manytongues corpus partition` so `held_out_hashes` purges any shared source/target string from `train.jsonl`.
