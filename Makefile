.PHONY: check test vendor static image

check: vendor
	cargo fmt --check
	cargo clippy --all-targets --locked
	$(MAKE) test

test:
	cargo test --locked

vendor:
	sh scripts/check-vendor.sh

static:
	docker run --rm -v "$(CURDIR)":/src -w /src rust:1.95-alpine sh -c "sh scripts/static.sh amd64 dist/amd64 && sh scripts/static.sh arm64 dist/arm64"

image:
	docker build -t voice .
