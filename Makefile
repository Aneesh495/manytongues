.PHONY: bootstrap doctor build test lint corpus vocab train eval compare demo serve acceptance verify docs release clean-cache

SHELL := /bin/zsh
export PYTHONPATH := $(CURDIR)/python
PYTHON := .venv/bin/python
CARGO := cargo
RUST_BIN := target/release/manytongues
PROFILE ?= release
RUN_ID ?= dev-$(shell date +%Y%m%dT%H%M%S)
EVIDENCE ?= evidence/runs/latest

bootstrap:
	uv venv .venv --python python3.12
	uv pip install --python $(PYTHON) -e ".[dev]"
	cd web && npm install

doctor:
	$(PYTHON) -m manytongues_ml.cli doctor

build:
	$(CARGO) build --release --workspace
	cd web && npm run build

test:
	$(CARGO) test --workspace
	$(PYTHON) -m pytest python/tests
	cd web && npm test
	$(PYTHON) scripts/prose_lint.py

lint:
	$(CARGO) clippy --workspace --all-targets
	$(PYTHON) scripts/prose_lint.py

corpus:
	$(PYTHON) -m manytongues_ml.cli ingest-opus --profile $(PROFILE) --out-dir data/processed

vocab: build
	$(RUST_BIN) vocab train --corpus data/processed/train.jsonl --vocab-size 16384 --out models/manytongues.mtvoc

train:
	$(PYTHON) -m manytongues_ml.cli train --profile $(PROFILE) --vocab models/manytongues.mtvoc --data-dir data/processed --out-dir models

eval: build
	$(RUST_BIN) eval --model models/manytongues_seed17.mtw --vocab models/manytongues.mtvoc --test data/processed/test.jsonl --out evidence/eval_report.json

compare: build
	$(PYTHON) -m manytongues_ml.cli compare --data-dir data/processed --models-dir models --out evidence/comparison.json

demo: build
	$(PYTHON) scripts/run_demo.py

serve: build
	$(RUST_BIN) serve --model models/manytongues_seed17.mtw --vocab models/manytongues.mtvoc --web-dir web/dist --port 8791

acceptance: build
	$(PYTHON) -m manytongues_ml.cli acceptance --run-id $(RUN_ID) --profile $(PROFILE)

verify: build
	$(PYTHON) -m manytongues_ml.verifier --evidence $(EVIDENCE) --binary $(RUST_BIN) --run-negative-controls

docs:
	$(PYTHON) scripts/render_diagrams.py
	$(PYTHON) scripts/prose_lint.py

release: docs test
	$(PYTHON) scripts/package_release.py --out-dir dist

clean-cache:
	rm -rf data/cache evidence/tmp tmp
