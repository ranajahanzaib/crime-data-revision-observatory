.PHONY: help setup dev demo bootstrap sync reconcile test lint format benchmark build up down clean

SHELL := /bin/bash

help: ## Show available commands
	@echo "Crime Data Revision Observatory - Management Commands"
	@echo "======================================================="
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-18s\033[0m %s\n", $$1, $$2}'

setup: ## Install dependencies for Rust and Web frontend
	@echo "==> Setting up environment..."
	cargo check --workspace
	cd apps/web && pnpm install

dev: ## Start backend API and Next.js frontend in development mode
	@echo "==> Starting development servers..."
	@echo "Starting API on http://localhost:8080 and Next.js on http://localhost:3000"
	(trap 'kill 0' SIGINT; cargo run -p observatory-cli -- serve & (cd apps/web && pnpm dev))

demo: ## Seed synthetic demonstration data with realistic historical revisions
	@echo "==> Seeding synthetic demonstration ledger..."
	cargo run -p observatory-cli -- demo seed --count 1000

bootstrap: ## Run initial dataset bootstrap from City of Chicago open data
	@echo "==> Ingesting baseline dataset..."
	cargo run -p observatory-cli -- bootstrap

sync: ## Run incremental synchronization check
	@echo "==> Running incremental synchronization..."
	cargo run -p observatory-cli -- sync

reconcile: ## Run identity and content reconciliation check
	@echo "==> Running reconciliation audit..."
	cargo run -p observatory-cli -- reconcile --scope full

test: ## Run Rust unit, integration tests, and Vitest suite
	@echo "==> Running Rust test suite..."
	cargo test --workspace
	@echo "==> Running Frontend Vitest suite..."
	cd apps/web && pnpm test

lint: ## Run clippy and ESLint checks
	@echo "==> Running Clippy..."
	cargo clippy --workspace -- -D warnings
	@echo "==> Running ESLint..."
	cd apps/web && pnpm lint

format: ## Check code formatting
	cargo fmt --all -- --check

benchmark: ## Run performance benchmark suite
	@echo "==> Running Performance Benchmarks..."
	cargo bench -p observatory-cli

build: ## Build release binaries and production web bundle
	@echo "==> Building production release..."
	cargo build --release -p observatory-cli
	cd apps/web && pnpm build

up: ## Start Docker Compose production stack
	docker compose up -d

down: ## Stop Docker Compose stack
	docker compose down

clean: ## Clean build artifacts and temporary files
	cargo clean
	rm -rf apps/web/.next apps/web/out
