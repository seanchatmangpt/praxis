# code-alignment — praxis v26.11.17

Standing: PASS

## Identity
- Path: `/Users/sac/praxis`
- Branch at generation: main
- HEAD: 9ae6a464b1294cd94425631ec405849193eb7c72
- Tracked files: 3333
- Tracked docs markdown: 572

## Build manifests (tracked at the commit above)
- `Cargo.toml`
- `justfile`
- `ggen.toml`
- `CLAUDE.md`
- `AGENTS.md`
- `README.md`

## Top-level layout (tracked file counts)
- `.`: 67
- `.cargo`: 1
- `.cargo-cicd`: 63
- `.chatmangpt`: 2
- `.claude`: 4
- `.config`: 1
- `.ggen`: 26
- `.ggen-v2`: 2
- `.github`: 9
- `.praxis`: 1
- `apps`: 49
- `audit-tools`: 2
- `backup_template`: 43
- `benches`: 3
- `clients`: 32
- `crates`: 824
- `deploy`: 6
- `docs`: 913
- `examples`: 5
- `generated`: 3
- `my-conforming-project`: 40
- `ocel`: 3
- `ontology`: 10
- `packs`: 293
- `playground`: 233
- `registry`: 2
- `research`: 9
- `schema`: 1
- `scripts`: 23
- `src`: 47
- `survey`: 14
- `template`: 39
- `template-integration`: 4
- `template-mcp`: 13
- `template-wasm`: 11
- `templates`: 25
- `tests`: 76
- `tools`: 428
- `workflows`: 6

## Prior doc waves
- `docs/jira/v26.8.16`
- `docs/jira/v26.9.19`
- `docs/jira/v26.11.16`

## Falsifiers
- Any tracked path above absent at HEAD, or a count differing from `git ls-files`.
- HEAD sha not equal to or an ancestor of the live HEAD.

## Acceptance
```bash
python3 ~/zcode-cli/scripts/docs_v261117.py validate /Users/sac/praxis
```
Expected: exit 0 and `PASS`.

## See Also
- `~/zcode-cli/scripts/docs_v261117.py`
