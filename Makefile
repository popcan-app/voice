IMAGE := rust:1.95-alpine@sha256:606fd313a0f49743ee2a7bd49a0914bab7deedb12791f3a846a34a4711db7ed2

.PHONY: check test vendor licences static image

check: vendor licences
	cargo fmt --check
	cargo clippy --all-targets --locked
	$(MAKE) test

test:
	cargo test --locked
	TINYASR_KERNEL=i8mm cargo test --locked --test serve
	TINYASR_KERNEL=neon cargo test --locked --test serve

vendor:
	sh scripts/check-vendor.sh

licences:
	python3 -I scripts/third-party.py --check

static:
	docker run --rm -v "$(CURDIR)":/src -w /src $(IMAGE) sh -c "sh scripts/static.sh amd64 dist/amd64 && sh scripts/static.sh arm64 dist/arm64"

image:
	docker build -t voice .
