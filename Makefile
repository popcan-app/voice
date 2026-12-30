.PHONY: check test speak vendor licences list-check list image trial source

check: vendor licences list-check speak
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
