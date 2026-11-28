# AGENTS.md

## Repository Overview

This repository (`pocs`) is a personal, polyglot collection of short-lived proof-of-concept experiments, study exercises, and code snippets across Rust, Go, Python, TypeScript, Scala 3, and AWS/shell templates.

- **Independent subprojects:** Each top-level `YYYY-MM-DD-<topic>` directory is self-contained. There is no root build, test, lint, or CI pipeline, and no code is shared across dated directories.
- **Exploratory / WIP by design:** Many folders are brief sketches, half-finished studies, or empty placeholders (`2023-07-18-wasm/`, `2023-08-03-crdt/`, `2024-01-27-tgi/`). Treat them as historical snapshots rather than production codebases.

## Working Guidelines

- **Keep changes strictly scoped:** Only edit the specific POC directory relevant to the user's request. Do not refactor, modernize, upgrade dependencies in, or delete unrelated POCs unless explicitly asked.
- **Stay minimal:** Match the lightweight nature of a snippets repo—avoid adding heavy frameworks, abstractions, or repo-wide tooling unless requested.
- **Respect historical versions:** Existing POCs intentionally pin older toolchains/SDKs (e.g., Go 1.16/1.19, Rust 2018/2021, `aws-sdk-go` v1, `hyper` 0.14). Keep edits compatible with the subproject's existing manifest unless asked to upgrade.
- **Exclude build/IDE artifacts when searching:** Ignore `target/`, `node_modules/`, `.metals/`, `.scala-build/`, `.bsp/`, and `.ipynb_checkpoints/`.

## Creating a New POC

- Name the directory `YYYY-MM-DD-<kebab-case-topic>` at the repo root (using the current date).
- Make it self-contained with its own manifest (`Cargo.toml`, `go.mod`, `pyproject.toml`, `package.json`, `build.sbt`, etc.) if it needs dependencies or build steps.
- Add a brief `README.md` inside the folder explaining the goal and the exact command(s) to run or test it.
- Keep `.gitignore` hygiene in mind: the root `.gitignore` ignores common IDE/build noise (`target/`, `.vscode/`, `.bsp/`, `.metals/`, `.scala-build/`, `.ipynb_checkpoints/`, `.DS_Store`, `.env`). Add a local `.gitignore` inside the new directory if its toolchain produces other untracked artifacts such as `node_modules/`, `.venv/`, or compiled binaries.

## Running & Testing by Language

Always `cd` into the target POC directory before running commands.

### Rust
- Most Rust POCs are standalone Cargo packages: run `cargo build`, `cargo run`, or `cargo test` inside the crate directory.
- **Multi-crate exception:** `2023-06-14-saga-2pc/` has no workspace root `Cargo.toml`; its sibling crates (`example/`, `saga/`, `twopc/`) are built/tested individually (`example/` depends on `../saga` and `../twopc`).
- `2022-12-18-network-switch/` uses `pcap` and requires `libpcap` and packet-capture privileges to run.

### Go
- **`go.work` gotcha:** The root `go.work` currently only includes `./2022-12-20-dynamodb`. When running `go run`, `go build`, or `go test` in any other Go directory, pass `GOWORK=off` (e.g., `GOWORK=off go test ./...`) so Go does not fail looking for the module in `go.work`. Do not modify `go.work` unless requested.
- Several older Go folders (`2020-08-15-concurrency-in-go-and-rust/1-go/`, `2021-09-24-tcp-time-wait/`, `2022-11-29-monads/`, `2023-01-23-atomicity-doubly-linked-list/`) do not have a `go.mod`; check imports before running module-mode commands.
- `2022-09-28-grpc-server/` includes a `Makefile` (`make proto` to regenerate protobuf stubs via `protoc`).
- `2022-12-20-dynamodb/` includes a `Makefile` (`make run`), which targets AWS services—see safety notes below.

### Python
- Standalone stdlib scripts run directly with `python3 <file>.py` (e.g., `2023-03-27-array-reverse/main.py` runs its `unittest` suite directly).
- Poetry-managed POCs (e.g., `2024-10-17-simpy-tutorial/`) use `poetry install` and `poetry run python main.py`.

### TypeScript / Node
- `2023-06-20-recursive-types/` uses TypeScript + `fp-ts`. Note that its `package.json` `run`/`test` scripts are placeholders (`src/run.ts` does not exist); execute individual files or run `npx tsc --noEmit` directly as needed.

### Scala 3
- `2023-06-27-scala/coffee-shop/` is a standard `sbt` project (Scala 3.3.0, MUnit): run `sbt compile`, `sbt run`, or `sbt test` inside `coffee-shop/`.

## Safety & Hygiene

- **Secrets and local env files:** Directories such as `2023-04-10-aws-workshop/` contain local `.env` and `token` files. Do not read, echo, copy, or commit credentials, tokens, or secrets.
- **External / cloud side effects:** `2022-12-20-dynamodb/` and `2023-04-10-aws-workshop/` reference AWS profiles, tables, CloudFront distributions, and endpoints. Never run commands that hit live AWS or external services without explicit user confirmation.
- **Untracked local noise:** Do not commit `.DS_Store`, `.metals/`, `.scala-build/`, `.bsp/`, `.ipynb_checkpoints/`, `node_modules/`, or build outputs.
