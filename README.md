# praxis

`praxis` is the `seanchatmangpt` Rust **house style** as a kit, and a running CLI that dogfoods it.
The root package (`Cargo.toml` `[package]`, still named `my-conforming-project`, v26.7.2) describes
itself as "A standardized, structurally conforming boilerplate project"; `src/lib.rs` includes this
README as its crate docs. The repository defines how every Rust repo in the account is scaffolded,
linted, built, and released (templates, `apply.sh`, the `chatman-common` house crate, the
`praxis-retrofit` tool), and in the same workspace carries the law-object admission pipeline,
PDDL8 planner, BLAKE3 receipt ledger, and MCP servers of the Chatman Engine program
(`CLAUDE.md`, `docs/CHATMAN_EQUATION.md`). The survey behind the house rulings covered 18 repos
and is kept under `survey/` (`survey/00-SYNTHESIS.md`).

## What is included

| Path | What it is (at HEAD) |
|------|----------------------|
| `template/` | Canonical single-crate source scaffold: `src/` (lib, `cli.rs`, `chain.rs`, `discovery.rs`, `repl.rs`, `telemetry.rs`, `validation.rs`, `verbs/example.rs`, `verbs/verifier.rs`, `bin/dod.rs`, `bin/mcp_server.rs`), compile-fail/pass tests, `rustfmt.toml`, `deny.toml`, `justfile`, `cliff.toml`, `cicd.toml`, `anti-llm.toml`, `.editorconfig`, `hooks/pre-commit`, `scripts/`, `.github/workflows/anti-regression-gate.yml`. |
| `templates/Cargo.toml.tera`, `templates/Cargo.workspace.toml.tera` | Tera manifests for the single-crate and workspace variants. Only `templates/Cargo.toml.tera` carries a `[lints]` block (`[lints.rust]`, `[lints.clippy]`); `templates/Cargo.workspace.toml.tera` is three lines (`[workspace]`, `resolver = "2"`, `members = ["crates/*"]`) with no lint block. |
| `template-wasm/`, `template-mcp/`, `template-integration/` | WASM library, MCP server, and integration-test scaffolds, each with its own `Cargo.toml` and `CLAUDE.md`; `template-wasm/` pins `1.82.0` in `rust-toolchain.toml`. |
| `crates/chatman-common/` | Shared house crate: `Error`/`Result`, tracing/otel telemetry, CLI helpers, BLAKE3 provenance and rolling chain, signed receipts, git runtime, testkit. Feature-gated (`default = []`): nine features `serde`, `telemetry`, `otel`, `cli`, `provenance`, `testkit`, `living-docs`, `signed-receipts`, `git-runtime`, plus the `full` umbrella. |
| `Cargo.workspace.toml` | Three-line workspace manifest for multi-crate repos (`resolver = "2"`, `members = ["crates/*"]`). At HEAD it carries no `[workspace.lints]` block and no shared `[workspace.dependencies]` table; no manifest under the repo root or `templates/` does (the only `[workspace.lints.*]` blocks in the tree are in `backup_template/`, `my-conforming-project/` and `playground/`). |
| `apply.sh` | Backfills hygiene files into an existing repo (`--dry-run`, `--check`, `--force`, `--wasm`, `--integration`, `--mcp`, `--no-audit`). Never overwrites `Cargo.toml`; it is written to print the `[lints]` / `[workspace.lints]` / `[profile.release]` patches for manual application, but at HEAD both `template/Cargo.toml` and `template/Cargo.workspace.toml` are absent, so it prints "Reference template not found ... skipping Cargo.toml diff" instead. Then runs an anti-pattern audit (ANTI-1/2/3/5, WASM-1/2/3). |
| `crates/praxis-retrofit/` | Rust binary that applies the same standards across many repos in parallel (five phases: lints, workspace dependencies, justfile, `typos.toml`, documentation — `SECURITY.md`, `ARCHITECTURE.md`); installed and run by `.github/workflows/praxis-validate.yml`. |
| `CHECKLIST.md`, `repos.toml` | Per-repo refactor checklist for the 18 surveyed repos (automatic `[A]` vs human-judgment `[H]` items) and the fleet registry (`[repos.<name>]` tables). |
| `survey/` | The raw 10-agent fleet reports plus `00-SYNTHESIS.md` and `01-SECOND-WAVE.md`, the evidence behind each ruling. |
| `BROADEN-ACCESS.md` | How a session gets write access beyond the original `affidavit` repo. |

## CLI: nouns and verbs

The root crate is a `clap-noun-verb` CLI (binary `my-conforming-project`), plus the standalone
`dod` (fmt+clippy+test gate), `ocel_process_validate`, `case_study_judge`, `revenue_demo`
(`proposer`), `mcp_server` and `mcp_lawobject_server` (`mcp`) binaries declared in `Cargo.toml`.
Every noun below is `cargo run --bin my-conforming-project -- <noun> <verb>`. Nouns are the
modules in `src/verbs/mod.rs`; a bare noun falls back to the default verb listed by
`inject_default_verbs` in `src/main.rs` (`receipt` -> `validate`, `config` -> `show`,
`doctor` -> `check`).

| Noun | Verbs | Feature | What it does |
|------|-------|---------|--------------|
| `law` | `judge`, `admit`, `receipt`, `show`, `promote`, `verify-signature` | `verify-signature` needs `law-signed` | Raw -> Validated -> Admitted -> Receipted law-object lifecycle (`crates/praxis-core`). |
| `plan` | `route`, `solve`, `analyze`, `execute`, `lawobject`, `run` | `lawobject` and `run` need `ggen` | PDDL8 planning over `bcinr-pddl`; `run` is the full goal-ontology -> PDDL8 -> solve -> POWL -> receipted execution slice (`src/plan_run.rs`). |
| `mfg` | `pddl`, `facts`, `validate` | `ggen` | Manufacture PDDL8 domain/problem text from a `pddl:` Turtle ontology, SPARQL over it, or round-trip it (`src/mfg.rs`). |
| `receipt` | `issue`, `validate` (default), `show`, `replay`, `export-ocel` | | Append-only BLAKE3-chained receipt ledger: schema/tamper/linkage/monotonicity checks, POWL replay, OCEL 2.0 export. |
| `config` | `show` (default), `witness`, `validate` | | Layered `PraxisConfig` (defaults -> `~/.praxis/config.toml` -> `./praxis.toml` -> `PRAXIS_CONFIG__*` env) and its BLAKE3 witness. |
| `verifier` | `verify` | | Certify pipeline (`decode -> check_format -> chain_integrity -> continuity -> verify_commitments -> evaluate_profile`) over a receipts JSONL file. |
| `frontier` | `matrix`, `summary`, `counts` | | Capability-frontier DfCM matrix: every `capability_source` x `praxis_socket` cell evaluated, admitted/executed or refused-with-salvage. |
| `dod` | `matrix` | | The same frontier matrix written to `target/frontier-report.json` (entry point for `scripts/walkthrough.sh`). |
| `doctor` | `check` (default) | | Health check: build status, config witness, frontier pass rate/coverage, tools on `PATH`, ledger, compiled features. `--format json` for machines. |
| `ecosystem` | `contract`, `projects`, `verify` | | Verifies the embedded `packs/chatman-ecosystem-pack/ontology.ttl` profile has the required identity, stage, authority, receipt and replay boundaries (`src/ecosystem.rs`). |
| `synth` | `run`, `solve` | | Prototype synthesis stack in `crates/praxis-synthesis` (Datalog saturation, constraint-driven sequencing, content-addressed DAG execution). |
| `propose` | `revenue`, `goal`, `mrr`, `mission`, `church` | `proposer` | PR-14 proposer layer (`crates/praxis-proposer`): proposals are observations `O`, never authority `O*` (AR-9). |
| `mission` | `run`, `ceiling` | `proposer` | Pack-generalized observe -> propose -> plan -> admit -> receipt pipe for `--pack revenue` or `--pack church`. |
| `testbed` | `run`, `list`, `report` | `testbed` | `crates/rust-fable-testbed` harness: task spec -> prompt -> model -> sandbox -> verify -> receipt. |
| `example` | `show` | | The `#[verb]` / `linkme` registration pattern, kept in-repo for contributors adding a noun (`src/verbs/example.rs`). |

`cargo run -- --help` prints the generated command tree; `cargo run -- <noun> --help` lists one
noun's verbs. Other Cargo features: `typestate` (default), `repl`, `otel`, `discovery`, `lsp`,
`andon`, `mcp`, `law-ocel`, and the `all-features` umbrella.

## How to start

### Build and verify

The root `rust-toolchain.toml` pins `nightly-2026-06-22`; `Cargo.toml` declares `rust-version = "1.82"`
and `edition = "2021"`. Several dependencies are path dependencies on sibling checkouts
(`../bcinr`, `../wasm4pm`, `../wasm4pm-compat`, `../ggen`), so the workspace only builds when
those repos are present next to this one. `just check-sibling-deps` verifies each of them.

```bash
$ just check-sibling-deps     # every hard-coded ../path dependency present, on a branch, version-matched
$ just verify-all             # check + test + clippy + doctor + lean-receipt-gate (the Definition-of-Done gate)
$ just test-changed           # fast inner loop
$ just doctor                 # cargo run --all-features -- doctor check
$ just frontier               # cargo run --all-features -- frontier matrix
$ ./scripts/walkthrough.sh    # scripted end-to-end pass; narrative in docs/WALKTHROUGH.md
```

CI (`.github/workflows/ci.yml`) runs `cargo fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`,
`cargo doc`, `cargo check`, and `cargo llvm-cov`; `praxis-validate.yml` installs `praxis-retrofit`
and runs it as a gate; `release.yml` fires on `YY.M.patch` tags. The justfile exports
`RUSTC_WRAPPER=sccache` (`docs/BUILD_CACHING.md`) and documents per-agent `CARGO_TARGET_DIR`
isolation for concurrent builds.

### New project from the templates

`docs/getting-started.md` describes `cargo generate` against this repository:

```bash
$ cargo install cargo-generate
$ cargo generate --git https://github.com/seanchatmangpt/praxis --name my-project
```

At HEAD, `template/` carries no `Cargo.toml` or `cargo-generate.toml` of its own; the Tera
manifests are `templates/Cargo.toml.tera` and `templates/Cargo.workspace.toml.tera`, and the only
`cargo-generate.toml` files in the tree sit under `backup_template/`, `my-conforming-project/` and
`playground/`. Read `docs/getting-started.md` and `docs/faq.md` for the template-selection table
before relying on the generate flow.

### Existing repo: apply.sh

```bash
$ /path/to/praxis/apply.sh /path/to/repo --dry-run   # preview, no writes
$ /path/to/praxis/apply.sh /path/to/repo             # copy, print manual Cargo.toml steps, audit
$ /path/to/praxis/apply.sh /path/to/repo --check     # dry-run that exits 1 when anything is stale
```

`apply.sh` copies from `template/` only the files that exist there (at HEAD: `deny.toml`,
`rustfmt.toml`, `.editorconfig`, `justfile`, `cliff.toml`, `cicd.toml`, `anti-llm.toml`). The
hygiene files named in its header and `HYGIENE_FILES` list but absent from `template/`
(`typos.toml`, `rust-toolchain.toml`, `SECURITY.md`, `LICENSE-*`, `CONTRIBUTING.md`,
`CHANGELOG.md`, `.gitignore`, `ci.yml`, `release.yml`, `dependabot.yml`,
`pull_request_template.md`) are listed under the `NOT_IN_TPL` row of its summary table; the
`SKIPPED` row is reserved for target files that already exist.

`apply.sh` prints no checklist of its own. The manual `Cargo.toml` steps are in the HEAD
`README.md`, section "Existing project (apply.sh)": set `repository`/`homepage`, set
`license = "MIT OR Apache-2.0"`, `edition = "2021"`, `rust-version = "1.82"`, trim `keywords` and
`categories` to at most five each, add the `[lints]` / `[workspace.lints]` block, run
`cargo clippy --all-targets --all-features -- -D warnings`, then get `just ci` green, commit on a
branch, and open a PR with the house template. Note that `just ci` is not a recipe in the HEAD
`justfile` (`just --list` has `verify-all` instead), and the `[lints]` block the README says to
copy from `template/` lives in `templates/Cargo.toml.tera` at HEAD.
`crates/praxis-retrofit/README.md` describes the Rust equivalent for a whole fleet.

## Key patterns encoded in the template

- **BLAKE3 chain.** Receipts and artifacts are identified by the BLAKE3 digest of canonical bytes;
  see `template/src/chain.rs`, `src/chain.rs`, and `crates/chatman-common/src/provenance.rs`.
- **Noun-verb CLI.** `#[verb]` functions in `src/verbs/<noun>.rs` register through
  `linkme::distributed_slice`; `cli.rs` owns argument parsing only (`src/verbs/example.rs`).
- **Seal pattern.** Types that must pass validation get a private `_seal: ()` field so struct-literal
  construction fails (E0451); `template/tests/compile/fail/seal_forgery.rs` asserts this.
- **Typestate.** `Raw`, `Pending`, `Validated`, `Admitted`, `Rejected`, `Verified` state markers in
  `template/src/types.rs`, closed by a private `Sealed` trait (not itself a state);
  `template/tests/compile/fail/typestate_wrong_state.rs` guards it.
- **CalVer.** `YY.M.patch` everywhere; `.github/workflows/release.yml` triggers on that tag shape.
- **Discipline invariants** (`CLAUDE.md`): typed `Refusal` variants instead of panics, receipts
  computed never asserted, no wall clock in hash paths, zero unsafe except audited crypto.

## Documentation

- `docs/getting-started.md`, `docs/faq.md`, `docs/troubleshooting.md` - adopting the templates.
- `CONTRIBUTING.md` - scope, the survey-first rule, and the PR criteria (bug fixes include
  "`apply.sh` corrupts or misses files").
- `crates/chatman-common/DESIGN.md` - API reference for the house crate.
- `CLAUDE.md`, `docs/CORE_TEAM_DISCIPLINE.md`, `docs/CHATMAN_EQUATION.md` - engineering standards
  and the Chatman Engine formulation the CLI realizes.
- `docs/WALKTHROUGH.md` and `docs/standing/REALITY_INDEX.md` - what the running system proves and
  what it deliberately does not; `docs/releases/v26.7.6/RELEASE_CONTROL.md` tracks lint debt.
- `survey/00-SYNTHESIS.md` (rulings, section 6) and `survey/01-SECOND-WAVE.md` - fleet evidence.
- `CHECKLIST.md`, `BROADEN-ACCESS.md`, `REPO_REGISTRY.md`, `CHANGELOG.md` - fleet rollout records.

## House defaults (the rulings)

| Axis | Default | Where |
|------|---------|-------|
| Version | CalVer `YY.M.patch` (root package `26.7.2`) | `Cargo.toml`, `CHANGELOG.md` |
| Edition / MSRV | 2021 / `rust-version = "1.82"` | `Cargo.toml`, `templates/Cargo.toml.tera` |
| License | `MIT OR Apache-2.0`, both files committed | `LICENSE-MIT`, `LICENSE-APACHE` |
| Lints | `unsafe_code = forbid`; clippy `all` + `pedantic` warn; `todo` / `unimplemented` / `dbg_macro` deny | `Cargo.toml` `[lints]`, `templates/Cargo.toml.tera` `[lints]` (not `Cargo.workspace.toml`, which has no lint block) |
| Errors | `thiserror` 2 with typed refusals | `src/error.rs`, `crates/chatman-common/src/error.rs` |
| Task runner | `just` (`justfile` at the root; `just --list` enumerates recipes) | `justfile` |
| Supply chain | `cargo deny check` (license + advisory) | `deny.toml` |
| Spell check | `typos` | `typos.toml` |
| Toolchain | root pin `nightly-2026-06-22`; `template-wasm/` pins `1.82.0` | `rust-toolchain.toml` |

Evidence for each ruling is in `survey/00-SYNTHESIS.md`. `repos.toml` records the fleet and the
completion state of each repo's retrofit (`[repos.<name>]`).

## First praxis project

[mac-artifact-cleaner](https://github.com/seanchatmangpt/mac-artifact-cleaner) (crate `osx-clnr`) is
recorded in `repos.toml` under `[repos.mac-artifact-cleaner]` (`retrofit_phase_complete = 5`) as the
first fleet repo to complete the full retrofit: CalVer, dual license, workspace lints,
rustfmt/deny/typos, pinned toolchain, canonical justfile, macOS CI, plus star-toml `TrustedLoader`
admission for its `osxclnr.toml` policy file and a `cicd.toml` for cargo-cicd. It is the reference
example of a praxis-conforming project.

## License

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).

## Repository status

| Field | Value |
|-------|-------|
| As-of commit | `0fc311df27` (`git -C /Users/sac/praxis rev-parse HEAD` -> `0fc311df27c6c36bfaf14730e552caa011cde3b0`) |
| Branch | `main` (remote `https://github.com/seanchatmangpt/praxis.git`) |
| Primary language | Rust: 206,240 `.rs` lines vs 80,439 `.ttl`, 9,877 `.py`, 7,189 `.erl` (`git ls-files '<ext>' \| xargs wc -l`; `.ttl` summed per file with `git show HEAD:<f> \| wc -l`) |
| Active source lines | 206,240 `.rs` across 643 files (`git -C /Users/sac/praxis ls-files '*.rs' \| xargs wc -l`; 186,489 after excluding `playground/`, `backup_template/`, `my-conforming-project/`) |
| Markdown docs | 756 `.md` files (`git ls-tree -r --name-only HEAD \| grep -c '\.md$'`) |
| Last commit | 2026-12-05T22:27:38-08:00, "chore: preserve in-flight work (sweep 2026-12-05)" (`git log -1 --format='%cI %s'`) |
| Status | active |
| Evidence | HEAD is 3 days before this draft (2026-12-08); `git log --since='2026-11-08' --format=%h \| wc -l` = 2 commits in the last 30 days; the prior commit (2026-11-16) is a migration snapshot and 2026-09-27 "Extract GraphLaw into canonical repository". `README.md` itself was last touched 2026-07-02 and `src/` 2026-08-19, so the CLI surface described above is what those commits left at HEAD. |
