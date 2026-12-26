# SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
# SPDX-License-Identifier: Apache-2.0

.PHONY: help
help: ## Display this help
	@awk 'BEGIN {FS = ":.*##"; printf "\nUsage:\n  make \033[36m<target>\033[0m\n"} /^[a-zA-Z_-]+:.*?##/ { printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2 } /^##@/ { printf "\n\033[1m%s\033[0m\n", substr($$0, 5) } ' $(MAKEFILE_LIST)

##@ Development

.PHONY: check
check: ## Run cargo check
	cargo check --all-features --all-targets

.PHONY: build
build: ## Build the project
	cargo build

.PHONY: build-release
build-release: ## Build the project in release mode
	cargo build --release

.PHONY: run
run: ## Run the local server (http://127.0.0.1:3000)
	cargo run

.PHONY: watch
watch: ## Watch for changes and rebuild
	cargo watch -x check -x test -x run

##@ Testing

.PHONY: test
test: ## Run tests
	cargo test --all-features

.PHONY: test-verbose
test-verbose: ## Run tests with verbose output
	cargo test --all-features -- --nocapture

.PHONY: test-coverage
test-coverage: ## Run tests with coverage (requires cargo-tarpaulin)
	cargo tarpaulin --all-features --out Html --output-dir coverage

##@ Quality

.PHONY: fmt
fmt: ## Format code
	cargo fmt --all

.PHONY: fmt-check
fmt-check: ## Check code formatting
	cargo fmt --all -- --check

.PHONY: clippy
clippy: ## Run clippy linter
	cargo clippy --all-features --all-targets -- -D warnings

.PHONY: audit
audit: ## Run security audit
	cargo audit

.PHONY: outdated
outdated: ## Check for outdated dependencies
	cargo outdated

.PHONY: lint
lint: fmt-check clippy audit ## Run all linters

##@ Documentation

.PHONY: doc
doc: ## Generate documentation
	cargo doc --no-deps --all-features

.PHONY: doc-open
doc-open: ## Generate and open documentation
	cargo doc --no-deps --all-features --open

##@ Maintenance

.PHONY: clean
clean: ## Clean build artifacts
	cargo clean

.PHONY: update
update: ## Update dependencies
	cargo update

.PHONY: install-tools
install-tools: ## Install development tools
	rustup component add rustfmt clippy
	cargo install cargo-audit cargo-outdated cargo-watch cargo-tarpaulin

##@ Assets

.PHONY: icons
icons: ## Draw the iOS icon from its SVG (requires rsvg-convert and ImageMagick)
	rsvg-convert -w 180 -h 180 assets/logo/apple-touch-icon.svg \
		| magick png:- -background '#090A0C' -alpha remove -alpha off -strip PNG24:assets/logo/apple-touch-icon.png

##@ Git

.PHONY: pre-commit
pre-commit: lint test ## Run pre-commit checks
	@echo "All pre-commit checks passed!"

.PHONY: hooks
hooks: ## Run the prek hooks on all files
	prek run -a

##@ Cloudflare

.PHONY: worker-dev
worker-dev: ## Run the Cloudflare Worker locally (http://localhost:8787)
	@npx --yes wrangler@4 dev

.PHONY: worker-check
worker-check: ## Build the Worker without deploying it
	@npx --yes wrangler@4 deploy --dry-run

.PHONY: deploy
deploy: ## Deploy the Worker to Cloudflare
	@npx --yes wrangler@4 deploy
