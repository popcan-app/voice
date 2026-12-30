FORMULA_DIR ?= ../formula

.PHONY: check test speak vendor licences list-check list image trial source formula

check: vendor licences list-check formula speak
	cargo fmt --check
	cargo clippy --all-targets --locked -- -D warnings
	$(MAKE) test

test:
	cargo test --locked
	TINYASR_KERNEL=i8mm cargo test --locked --test serve
	TINYASR_KERNEL=neon cargo test --locked --test serve

speak:
	cd speak && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked

vendor:
	sh scripts/check-vendor.sh

licences:
	python3 -I scripts/third-party.py --check

list-check:
	python3 -I scripts/languages.py --check

list:
	python3 -I scripts/languages.py

image:
	docker build -t voice .

trial:
	python3 -I scripts/trial.py "$(RUN)" "$(MODELS)"

source:
	sh scripts/source.sh dist

formula:
	@if command -v formula >/dev/null 2>&1; then formula check "$(CURDIR)"; \
	elif [ -f "$(FORMULA_DIR)/cmd/formula/main.go" ]; then mise exec -C "$(FORMULA_DIR)" -- go run ./cmd/formula check "$(CURDIR)"; \
	else echo "formula: not installed and no checkout at $(FORMULA_DIR); clone popcan-app/formula there or set FORMULA_DIR" >&2; exit 1; fi
