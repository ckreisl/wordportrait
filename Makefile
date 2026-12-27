CARGO ?= cargo
ARGS  ?= --help

.DEFAULT_GOAL := help
.PHONY: help build test lint fmt check hooks run gui bench doc install clean

help: ## Show this list
	@awk -F ':.*## ' '/^[a-z]+:.*## / { printf "  %-9s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

build: ## Build the optimised programs
	$(CARGO) build --release

test: ## Run all tests
	$(CARGO) test --workspace

lint: ## Check formatting, structure and common mistakes
	scripts/check-structure.sh
	$(CARGO) fmt --all --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt: ## Format the code
	$(CARGO) fmt --all

check: lint test ## Run everything that must pass before a commit

hooks: ## Run the checks before every commit
	git config core.hooksPath .githooks

run: ## Run the program, e.g. make run ARGS="photo.jpg --text Genius"
	$(CARGO) run --release --bin wordportrait -- $(ARGS)

gui: ## Start the desktop application, e.g. make gui PHOTO=photo.jpg
	$(CARGO) run --release --bin wordportrait-gui -- $(PHOTO)

bench: ## Run the benchmarks
	$(CARGO) bench --package wordportrait-core --bench components --bench render

doc: ## Build and open the API documentation
	$(CARGO) doc --workspace --no-deps --open

install: ## Install both programs into ~/.cargo/bin
	$(CARGO) install --path crates/cli
	$(CARGO) install --path crates/gui

clean: ## Remove build output
	$(CARGO) clean
