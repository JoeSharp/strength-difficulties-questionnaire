# Copilot instructions for the SDQ monorepo

## Repository shape

- `sdq-analysis-api-rust/` is the Axum/Tokio analysis API. Its Cargo workspace groups domain types and service ports under `domain/`, inbound/outbound adapters under `adapters/`, and application wiring in `app/`.
- `sdq-analysis-ui/` is the React + TypeScript + Vite UI for bulk spreadsheet analysis.
- `sdq-submission-api-go/` is a Go workspace for the submission API, split across `app`, `domain`, `adapters/db`, and `adapters/rest_api`.
- `sdq-submission-ui/` is the React + TypeScript + Vite submission UI.
- `sdq-database-flyway/` owns the shared PostgreSQL schema and reference-data migrations.
- `local/` contains the Docker Compose stacks; `justfile` is the entry point for common local workflows.

The analysis vertical ingests historical spreadsheets and queries their data. The submission vertical supports direct data capture. Both use the shared PostgreSQL schema.

## Build, test, and run commands

Use the repository's `justfile` for common orchestration. It loads settings from the root `.env`; use `nvm use` to select the Node version from `.nvmrc`.

```bash
# Start/stop the full Docker Compose stack
just run
just stop

# Build all UIs, services, and application images
just build

# Build an individual backend
just build-rust
just build-go
```

Rust analysis API:

```bash
# Run all Rust workspace tests
cargo test --manifest-path sdq-analysis-api-rust/Cargo.toml --workspace

# Run the app tests through the repository task
just test-analysis-api

# Run one database-backed integration test
cargo test --manifest-path sdq-analysis-api-rust/Cargo.toml \
  -p sdq-analysis-api-rust --test test_client_service \
  test_file_7_sdq_progress_through_rest_api

# Check formatting
cargo fmt --manifest-path sdq-analysis-api-rust/Cargo.toml --all -- --check
```

The Rust integration tests require a migrated test database and `SDQ_TEST_DATABASE_URL`. `just run-tests` starts test dependencies and runs app tests. `just docker-run-test-deps` recreates the test database and removes its Docker volume first.

Go submission API:

```bash
# Build the Go API
just build-go

# Run tests in modules that currently contain tests
(cd sdq-submission-api-go/app && go test ./...)
(cd sdq-submission-api-go/adapters/rest_api && go test ./...)

# Run one REST API test
(cd sdq-submission-api-go/adapters/rest_api && go test ./... -run '^TestCreateClient$')
```

For either UI, use its module-local scripts:

```bash
npm run dev --prefix sdq-analysis-ui
npm run build --prefix sdq-analysis-ui
npm run lint --prefix sdq-analysis-ui

npm run dev --prefix sdq-submission-ui
npm run build --prefix sdq-submission-ui
npm run lint --prefix sdq-submission-ui
```

`just run-dev-rust` builds the analysis UI and runs the Rust API locally. `just run-submission-api` and `just run-submission-ui` support local submission development.

## Architecture and operational conventions

- `app` is the Rust composition root. `domain/model` owns domain types, `domain/service` defines ports, and `adapters/api`, `adapters/db`, and `adapters/xslx` implement inbound/outbound adapters. Keep dependencies pointing inward: domain code must not depend on adapters.
- Rust startup loads ordered SDQ statements and categories from PostgreSQL into `StatementService`, then shares that cache with the API and Excel parser. SDQ workbook rows are interpreted positionally against this database order; do not identify statements by matching workbook text.
- Excel upload parsing extracts client, GBO, and SDQ data; the upload service persists the parsed result. Use `example-spreadsheets/` for parser and integration fixtures.
- Schema and reference-data changes belong in `sdq-database-flyway`. The Rust and Go services rely on those migrations for the shared database.
- Docker Compose profiles `api-rust` and `api-go` select which backend runs. The Rust API serves the built analysis UI from `ANALYSIS_UI_RESOURCES_DIR`; the Go app serves the submission UI from `SUBMISSION_UI_RESOURCES_DIR`. Edit UI source, not generated `dist/` output.
- The Go backend is a multi-module workspace; run Go commands from the module being tested or built so workspace module boundaries are respected.
- SDQ records include sensitive child, demographic, and outcome data. Keep real workbooks and database contents within the project's local environment; do not send them to external services.
