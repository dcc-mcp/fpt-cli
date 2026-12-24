## `fpt-cli`

[English](README.md) | [简体中文](README_zh.md)

A Rust CLI for Autodesk Flow Production Tracking (**ShotGrid / FPT**) designed for **OpenClaw, AI agents, and automation-first workflows**.

`fpt-cli` is intentionally **CLI-first**. It aims to provide a stable command contract for ShotGrid/FPT operations, make agent orchestration easier, and reduce unnecessary **MCP token consumption** by moving repeatable interactions into explicit CLI commands with structured JSON output.

This repository is also a practical validation and exploration of the ideas discussed in [MCP Is Dead, Long Live the CLI](https://ejholmes.github.io/2026/02/28/mcp-is-dead-long-live-the-cli.html).

It is also my primary validation and comparison project around MCP-oriented capabilities. For a direct MCP-based counterpart, see [shotgrid-mcp-server](https://github.com/loonghao/shotgrid-mcp-server).


### Current status

This repository provides near-complete coverage of the ShotGrid REST and RPC API surface:

- **Rust workspace** split into focused crates (`fpt-cli`, `fpt-core`, `fpt-domain`)
- **CLI-first** command tree with **96 registered commands** (all implemented)
- **Structured JSON output** for automation, now used as the default output mode
- **Command capability / inspect** discovery APIs, including `inspect list` for agent schema introspection
- **Agent DX best practices**: input hardening against hallucination (entity type validation, control-character rejection, query-parameter injection prevention)
- **REST transport** for auth, schema, entity CRUD, relationships, followers, hierarchy, activity, event log, preferences, scheduling, license, uploads/downloads, and thumbnails
- **Full schema management**: entity and field CRUD including create, read, update, delete, and revive
- **`entity.find-one`** for the common "return the first match" workflow
- **`entity.count`** convenience wrapper for record counting with optional filters
- **`entity.batch.count`** for counting records across multiple entity types in one call
- **`entity.summarize`** for server-side aggregate summaries and grouped rollups
- **`entity.find` structured `_search` support**, including `additional_filter_presets`
- **`entity batch`** client-side orchestration for batch CRUD, including **`batch.upsert`** and **`batch.summarize`**
- **Controlled batch concurrency** with stable ordered results
- **Dry-run** planning for write operations
- **Three auth modes**: script, user password, and session token
- **In-process access token reuse** to reduce repeated auth overhead
- **Server info**, **license**, **activity stream**, **event log**, **hierarchy navigation**, and **scheduling** endpoints
- **Follower management**: list, follow, unfollow, and user following
- **Note thread management**: threads, reply CRUD
- **Upload/download URL generation** and **thumbnail/filmstrip URL** retrieval
- **Persistent CLI configuration** via `config get/set/clear/path`
- **A publishable OpenClaw skill bundle** under `skills/fpt-cli` following Agent DX best practices

### Development environment


All environments in this project should be managed through **`vx`**, and command collections should be exposed through the repository **`justfile`**.

Building from source requires **Rust 1.88.0 or newer**. The minimum-Rust CI matrix reads the workspace's `rust-version` and checks Linux, macOS, and Windows. **Prebuilt release binaries do not require Rust.**

```bash
vx setup
vx just test
vx just capabilities
```

### Installation

`dccmcp` is the standard command-line control plane for the DCC-MCP ecosystem.
Install it with the official installer from [dcc-mcp-cli](https://github.com/dcc-mcp/dcc-mcp-cli).
On Linux/macOS it installs into `~/.local/bin` (or `$DCC_MCP_INSTALL_DIR`); on
Windows it installs into `%LOCALAPPDATA%\dcc-mcp\bin` (or `$env:DCC_MCP_INSTALL_DIR`).
It also creates the `dcc-mcp-cli` compatibility alias.

Download and inspect the Unix installer before running it:

```bash
curl -fL https://raw.githubusercontent.com/dcc-mcp/dcc-mcp-cli/main/scripts/install-cli.sh -o install-cli.sh
cat ./install-cli.sh
```

Run it only after reviewing the downloaded script:

```bash
sh ./install-cli.sh
```

On Windows, download and inspect the PowerShell installer first:

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/dcc-mcp/dcc-mcp-cli/main/scripts/install-cli.ps1 -OutFile .\install-cli.ps1
Get-Content .\install-cli.ps1
```

Run it with a process-scoped execution-policy override, because Windows PowerShell
blocks local scripts under the default `Restricted` policy. This does not change
the user or machine policy:

```powershell
powershell -ExecutionPolicy Bypass -File .\install-cli.ps1
```

Set `DCC_MCP_VERSION` or pass `--version` to install a specific release. Package-manager alternatives are
`winget install --id DccMcp.DccMcpCli --exact` and
`brew tap dcc-mcp/tap && brew install dccmcp`.

The Unix installer only prints a `PATH` hint; it does not edit your shell profile.
Add its install directory and open a new shell before using `dccmcp` directly:

```bash
export PATH="$HOME/.local/bin:$PATH"   # use $DCC_MCP_INSTALL_DIR when overridden
```

For a persistent change, add the same line to `~/.bashrc` or `~/.zshrc`. The Windows
installer updates the user `PATH`; open a new terminal before running `dccmcp`.

The FPT-specific CLI binary uses its own release channel:

Download and inspect the Unix installer before running it:

```bash
curl -fL https://raw.githubusercontent.com/dcc-mcp/fpt-cli/main/scripts/install.sh -o install-fpt.sh
cat ./install-fpt.sh
```

Run it only after reviewing the downloaded script:

```bash
sh ./install-fpt.sh
```

On Windows, download and inspect the installer first:

```powershell
Invoke-WebRequest https://raw.githubusercontent.com/dcc-mcp/fpt-cli/main/scripts/install.ps1 -OutFile .\install-fpt.ps1
Get-Content .\install-fpt.ps1
```

Run it with the same process-scoped policy override:

```powershell
powershell -ExecutionPolicy Bypass -File .\install-fpt.ps1
```

Prebuilt `fpt` release binaries are published for:

- **Linux**: `x86_64-unknown-linux-gnu`
- **Windows**: `x86_64-pc-windows-msvc`
- **macOS**: `x86_64-apple-darwin`, `aarch64-apple-darwin`

Optional installer environment variables:

- `FPT_INSTALL_VERSION`: install a specific release instead of `latest`
- `FPT_INSTALL_DIR`: override the installation directory
- `FPT_INSTALL_REPOSITORY`: override the GitHub repository in `owner/repo` format

Neither `fpt` installer modifies `PATH`: the default directory is `~/.local/bin`
on Linux/macOS and `%USERPROFILE%\.fpt\bin` on Windows, unless `FPT_INSTALL_DIR`
is set. Add that directory to your shell profile or user `PATH` and open a new
shell before running `fpt` from anywhere, or call the installed binary by full path.

### Self-update

Installed binaries can update themselves in place:

```bash
fpt self update --check --output pretty-json
fpt self update
fpt self update --version 0.1.0
```

Notes:

- `self-update` downloads assets from GitHub Releases over HTTPS
- It automatically selects the archive that matches the current host platform
- If a release includes `fpt-checksums.txt`, the archive is verified before replacement

### OpenClaw skill

This repository includes a publishable OpenClaw skill at `skills/fpt-cli`.
The skill uses the OpenClaw `SKILL.md` frontmatter contract; it does not use the
gateway `tools.yaml` manifest because it is not a DCC-MCP gateway skill.

Install it from ClawHub after publication:

```bash
npx clawhub@latest install fpt-cli
```

Package all repository skills from the local checkout:

```bash
vx just package-skills
```

Use the single-skill packaging alias when you only want the OpenClaw bundle:

```bash
vx just package-openclaw-skill
```

`generate-skills.yml` packages all skill directories under `skills/`, while `clawhub.yml` runs a ClawHub dry-run sync on pull requests and syncs the same root on `main` pushes.



### Release automation

Version management is handled by **`release-please`**:

- Push conventional commits to `main`
- `release-please` opens or updates a release PR
- Merging the release PR creates the version tag and GitHub release metadata
- `release-please.yml` then directly calls the reusable `release.yml` workflow to publish the cross-platform CLI archives for the created tag
- `generate-skills.yml` packages every skill under `skills/`
- `clawhub.yml` runs a dry-run sync on pull requests, syncs the `skills/` root on `main` pushes, and is also called directly by `release-please.yml` so release-time ClawHub publishing does not depend on a second tag-triggered workflow run

`RELEASE_PLEASE_TOKEN` is optional. If provided, `release-please` uses it instead of `GITHUB_TOKEN`, but downstream release and ClawHub publishing no longer depend on tag-triggered workflow fan-out.

To enable ClawHub publishing, set `CLAWHUB_TOKEN`.


### Pre-commit


This repository includes a root `.pre-commit-config.yaml` and wraps hook management through `vx`:

```bash
vx just pre-commit-install
vx just pre-commit-run
```

Configured hooks:

- `pre-commit`: whitespace / merge-conflict checks, `vx just fmt-check`, `vx just lint`
- `pre-push`: `vx just test`

### Dependency updates and workspace-hack

`workspace-hack/Cargo.toml` is generated by [cargo hakari](https://docs.rs/cargo-hakari) from the
dependency graph, and `just ci` fails on its `hakari-check` step while it is stale. A dependency
bump that changes the feature graph must therefore regenerate it on the same branch:

```bash
vx just hakari-generate   # cargo hakari generate + cargo hakari manage-deps -y
vx just hakari-check      # verify before pushing
```

Bot branches are handled by `.github/workflows/hakari-autofix.yml`, which detects the drift on
renovate and dependabot pull requests and pushes a `chore(hakari): regenerate workspace-hack`
commit. It only pushes when the PAT `HAKARI_AUTOFIX_TOKEN` is configured, because a push made with
`GITHUB_TOKEN` does not start a new workflow run: that would move the PR head to a commit no CI run
ever validates, i.e. it hides the failing check instead of fixing it. The token has to be stored
twice — as an **Actions secret** (read by renovate and `workflow_dispatch` runs) and as a
**Dependabot secret** (read by Dependabot runs). Without it the workflow reports the drift in its
job summary and leaves the branch untouched, so the drift still fails `Quality Checks`.

Renovate's `postUpgradeTasks.commands` is not used because `allowedCommands` is a global-only
option that the hosted Mend Renovate App cannot set.

The pinned `cargo-hakari` version lives in `CARGO_HAKARI_VERSION` in both workflows and must be
bumped deliberately, so a tool release cannot change the result of `hakari-check`.

That workflow can also be started manually with `workflow_dispatch`. It requires an explicit `ref`
and holds `contents: write`, so it will push a regenerated `workspace-hack` straight to that ref:
pin it to a branch you intend to change, not to `main`.

### Authentication environment variables


The CLI prefers the `FPT_*` prefix and also supports `SG_*` as a fallback when `FPT_*` is not present.

- `FPT_SITE` / `SG_SITE`
- `FPT_AUTH_MODE` / `SG_AUTH_MODE`: `script` / `user_password` / `session_token`
- `FPT_SCRIPT_NAME` / `SG_SCRIPT_NAME`
- `FPT_SCRIPT_KEY` / `SG_SCRIPT_KEY`
- `FPT_USERNAME` / `SG_USERNAME`
- `FPT_PASSWORD` / `SG_PASSWORD`
- `FPT_AUTH_TOKEN` / `SG_AUTH_TOKEN`: optional when the site uses 2FA
- `FPT_SESSION_TOKEN` / `SG_SESSION_TOKEN`
- `FPT_PROFILE` / `SG_PROFILE`: secure local credential profile created by `fpt auth login`
- `FPT_API_VERSION` / `SG_API_VERSION` (optional, default `v1.1`)

### Authentication modes

- **script**: uses `script_name + script_key` with the `client_credentials` flow
- **user_password**: uses `username + password` with the `password` grant
- **session_token**: uses an existing `session_token` with the `session_token` grant

### Secure local user profile (recommended for agents)

For Autodesk Identity/Oxygen sites, create a profile on the user's workstation. `--open-browser`
opens the FPT site so the user can sign in and complete any required PAT setup; secrets are then
prompted locally and saved only in the operating system credential store.

```bash
fpt auth login --profile gamedemo --site https://gamedemo.shotgrid.autodesk.com \
  --auth-mode user-password --username artist@example.com --open-browser
fpt user current --profile gamedemo
fpt auth logout --profile gamedemo
```

Agents and adapters receive only `FPT_PROFILE=gamedemo`; they never receive the password, PAT, or session token.

If `--auth-mode` is not provided explicitly, the CLI infers it from the available inputs:

- **Prefer user password**: if any of `username`, `password`, or `auth_token` is present
- **Then session token**: if `session_token` is present
- **Otherwise script**: fall back to `script_name + script_key`

### Implemented commands

```bash
# Core
fpt capabilities --output json
fpt inspect command entity.update --output json
fpt inspect list --output json

# Auth
fpt auth test --site https://example.shotgrid.autodesk.com --auth-mode script --script-name bot --script-key xxx
fpt auth test --site https://example.shotgrid.autodesk.com --auth-mode user-password --username user@example.com --password secret
fpt auth test --site https://example.shotgrid.autodesk.com --auth-mode session-token --session-token xxx
fpt auth login --profile gamedemo --site https://gamedemo.shotgrid.autodesk.com --auth-mode user-password --username artist@example.com --open-browser
fpt user current --profile gamedemo
fpt auth logout --profile gamedemo

# Server
fpt server info --site ...

# Schema — entity types
fpt schema entities --site ...
fpt schema entities --input '{"project_id": 123}' --site ...
fpt schema entity-read Shot --site ...
fpt schema entity-read Shot --input '{"project_id": 123}' --site ...
fpt schema entity-create --input @entity_def.json --site ...
fpt schema entity-update CustomEntity01 --input @entity_props.json --site ...
fpt schema entity-delete CustomEntity01 --site ...
fpt schema entity-revive CustomEntity01 --site ...

# Schema — fields
fpt schema fields Shot --site ...
fpt schema fields Shot --input '{"project_id": 123}' --site ...
fpt schema field-read Shot code --site ...
fpt schema field-read Shot code --input '{"project_id": 123}' --site ...
fpt schema field-create Shot --input '{"data_type":"text","properties":[{"property_name":"name","value":"Custom Field"}]}' --site ...
fpt schema field-update Shot sg_custom_field --input @field_props.json --site ...
fpt schema field-delete Shot sg_custom_field --site ...
fpt schema field-revive Shot sg_custom_field --site ...

# Entity CRUD
fpt entity get Shot 123 --site ...
fpt entity find Asset --input @query.json --site ...
fpt entity field-download Shot 123 sg_uploaded_movie --alt original --site ...
fpt entity find Asset --filter-dsl "sg_status_list == 'ip' and (code ~ 'bunny' or id > 100)" --site ...
fpt entity find-one Shot --input @query.json --site ...
fpt entity summarize Version --input @summaries.json --site ...
fpt entity count Shot --filter-dsl "sg_status_list == 'ip'" --output json
fpt entity create Version --input @payload.json --dry-run
fpt entity update Task 42 --input @patch.json --dry-run
fpt entity delete Playlist 99 --dry-run
fpt entity revive Shot 860 --dry-run
fpt entity text-search --input '{"text":"hero shot"}' --site ...
fpt entity update-last-accessed 123 --site ...

# Entity relationships
fpt entity relationship Shot 123 --field assets --site ...
fpt entity relationship-create Shot 123 --field assets --input '{"data":[{"type":"Asset","id":7}]}' --site ...
fpt entity relationship-update Shot 123 --field assets --input '{"data":[{"type":"Asset","id":10}]}' --site ...
fpt entity relationship-delete Shot 123 --field assets --input '{"data":[{"type":"Asset","id":7}]}' --site ...
fpt entity share Shot 123 --input '{"entities":[{"type":"Project","id":85}]}' --site ...

# Entity batch operations
fpt entity batch get Shot --input '{"ids":[101,102],"fields":["code","sg_status_list"]}' --output json
fpt entity batch find Asset --input @batch_queries.json --output json
fpt entity batch find-one Shot --input @batch_queries.json --output json
fpt entity batch create Version --input @batch_payloads.json --dry-run --output json
fpt entity batch update Task --input @batch_updates.json --dry-run --output json
fpt entity batch delete Playlist --input '{"ids":[99,100]}' --dry-run --output json
fpt entity batch revive Shot --input '{"ids":[860,861]}' --dry-run --output json
fpt entity batch upsert Shot --input @items.json --key code --on-conflict skip --dry-run --output json
fpt entity batch summarize --input @batch_summaries.json --output json
fpt entity batch count --input '["Shot","Asset","Task"]' --output json

# Followers
fpt followers list Shot 123 --site ...
fpt followers follow Shot 123 --input '{"type":"HumanUser","id":456}' --site ...
fpt followers unfollow Shot 123 --input '{"type":"HumanUser","id":456}' --site ...
fpt followers following 456 --site ...

# Notes
fpt note threads 456 --site ...
fpt note reply-create 456 --input '{"content":"Looks great!"}' --site ...
fpt note reply-read 456 789 --site ...
fpt note reply-update 456 789 --input '{"content":"Updated reply"}' --site ...
fpt note reply-delete 456 789 --site ...

# User
fpt user current --site ...
fpt user current --user-type api --site ...

# Hierarchy
fpt hierarchy search --input @hierarchy_query.json --site ...
fpt hierarchy expand --input @expand_query.json --site ...

# Scheduling
fpt work-schedule read --input @schedule.json --site ...
fpt work-schedule update --input '{"date":"2026-04-01","working":false}' --site ...
fpt schedule work-day-rules --site ...
fpt schedule work-day-rules-read 42 --site ...
fpt schedule work-day-rules-update 42 --input '{"date":"2026-04-01","is_working":false}' --site ...
fpt schedule work-day-rules-set --input '{"date":"2026-04-01","working":false}' --site ...

# Activity & event log
fpt activity stream Shot 123 --site ...
fpt event-log entries --site ...

# Preferences
fpt preferences get --site ...
fpt preferences get --input '{"prefs": "project_name,*"}' --site ...
fpt preferences update --input '{"name":"value"}' --site ...
fpt preferences custom-entity --input '{"entity_type":"CustomEntity01"}' --site ...

# License
fpt license get --site ...

# Webhooks
fpt webhook hooks-list --site ...
fpt webhook hook-create --input '{"event_type":"shotgrid.entity.Shot.change","url":"https://example.com/hook"}' --site ...
fpt webhook hook-read 9f1c2b7e --site ...
fpt webhook hook-update 9f1c2b7e --input '{"url":"https://example.com/updated"}' --site ...
fpt webhook hook-delete 9f1c2b7e --site ...
fpt webhook hook-test 9f1c2b7e --site ...
fpt webhook deliveries-list 9f1c2b7e --input '{"status":"failed"}' --site ...
fpt webhook delivery-read 4a2d9f10 --site ...
fpt webhook delivery-update 4a2d9f10 --input '{"acknowledgement":"reviewed"}' --site ...
fpt webhook delivery-redeliver 4a2d9f10 --site ...

# Subscription seats
fpt subscription user-list --site ...
fpt subscription user-assign --input '{"1554":"standard","1588":"trial"}' --site ...

# Upload / download / thumbnails
fpt upload url Shot 123 sg_uploaded_movie movie.mp4 --site ...
fpt upload record-file Shot 123 --file ./movie.mp4 --site ...
fpt upload field-url Shot 123 sg_uploaded_movie movie.mp4 --site ...
fpt upload field-file Shot 123 sg_uploaded_movie --file ./movie.mp4 --site ...
fpt download url Shot 123 sg_uploaded_movie --site ...
fpt thumbnail url Asset 55 --site ...
fpt filmstrip url Version 456 --site ...

# Self-update
fpt self update --check --output pretty-json
fpt self update
fpt self update --version 0.1.0

# Config
fpt config get --output pretty-json
fpt config path
fpt config set --site https://example.shotgrid.autodesk.com --auth-mode script --script-name bot --script-key xxx
fpt config clear --all
fpt config clear --fields site,auth-mode
```

### Batch CRUD

`entity batch` provides batch get / find / find-one / create / update / delete / revive / upsert / summarize / count workflows.
The current implementation is **client-side orchestration over existing REST CRUD endpoints** and returns a unified `results` array where each item carries its own `ok` state plus `response` or `error`.

Input conventions:

- **`entity batch get`**: `[1,2,3]` or `{"ids":[1,2,3],"fields":["code"]}`
- **`entity batch find`**: `[{...query1...},{...query2...}]` or `{"requests":[...]}`
- **`entity batch find-one`**: same as `batch find` but returns only the first matching record per query
- **`entity batch create`**: `[{...body1...},{...body2...}]` or `{"items":[...]}`
- **`entity batch update`**: `[{"id":42,"body":{...}}, {"id":43,"body":{...}}]` or `{"items":[...]}`
- **`entity batch delete`**: `[42,43]` or `{"ids":[42,43]}`
- **`entity batch revive`**: `[860,861]` or `{"ids":[860,861]}`
- **`entity batch upsert`**: `[{...body...}]` or `{"items":[...]}` with `--key` field and `--on-conflict` strategy
- **`entity batch summarize`**: `[{"entity":"Shot","payload":{...}}]` or `{"requests":[...]}`
- **`entity batch count`**: `["Shot","Asset","Task"]` or `{"entities":["Shot","Asset"]}` or `[{"entity":"Task","filters":[...]}]`

Notes:

- **Batch create / update / delete / revive support `--dry-run`**
- **Batch delete still requires explicit `--yes` for real execution**
- Batch sub-requests in the same CLI process **reuse the access token**
- Batch sub-requests run with **controlled concurrency**, defaulting to `8`
- Use **`FPT_BATCH_CONCURRENCY`** to tune concurrency; set it to `1` to force serial execution
- **`entity batch count`** avoids calling `entity.count` once per type — use it when counting across multiple entity types to reduce round-trips and context window overhead

### Complex filter DSL and structured search

`entity find` supports complex filtering through `--filter-dsl` (or `filter_dsl` inside the `--input` JSON).
It also accepts a native `search` object and top-level `additional_filter_presets` for ShotGrid REST `_search` payloads.
When DSL is used, the CLI automatically switches to ShotGrid REST `_search`.


Supported DSL features:

- Field paths: `field` / `linked.field`
- Logical operators: `and` / `or` / `(...)`
- Comparison operators: `==`, `!=`, `>`, `>=`, `<`, `<=`, `~` (mapped to `contains`)
- Keyword operators: such as `in`, `not in`, `starts_with` (forwarded as-is to ShotGrid)
- Value types: string, number, boolean, `null`, array

Example:

```bash
fpt entity find Asset --filter-dsl "sg_status_list == 'ip' and (code ~ 'bunny' or id > 100)"
```

> `filters` and `filter_dsl` cannot be used together.

### Test coverage

Current coverage is split across three layers with **97+ tests** across 3 crates:

- **App orchestration tests**: `auth.test`, `server.info`, `schema.entities/fields/field-read/field-create/field-update/field-delete/field-revive/entity-read/entity-create/entity-update/entity-delete/entity-revive`, `entity.get/find/find-one/count/create/update/delete/revive/text-search/update-last-accessed`, `entity.batch.*` (get, find, find-one, create, update, delete, revive, upsert, summarize), `entity.relationship/relationship-create/relationship-update/relationship-delete`, `entity.share`, `work-schedule.read/update`, `schedule.work-day-rules/work-day-rules-update`, `note.threads/reply-create/reply-read/reply-update/reply-delete`, `preferences.get/update/custom-entity`, `followers.list/follow/unfollow/following`, `user.current`, `hierarchy.search/expand`, `activity.stream`, `event-log.entries`, `license.get`, `upload.url`, `download.url`, `thumbnail.url`, `filmstrip.url`
- **REST transport tests**: OAuth token acquisition, schema/entity route mapping, `_search` switching, write-method mapping, error classification, token reuse, all schema field/entity CRUD endpoints, all follower endpoints, all note endpoints, all relationship endpoints, hierarchy/activity/event-log/preferences/schedule/license/upload/download/thumbnail/filmstrip endpoints, current user endpoint
- **CLI contract tests**: capabilities output validation, inspect command validation, dry-run plan output, policy-blocked delete, config CRUD, hierarchy/license/preferences contract presence

Recommended command during development:

```bash
vx just test
```

### OpenClaw site debugging example

Prefer environment variables instead of putting secrets directly into shell history.

```powershell
$env:FPT_SITE = "https://openclaw.shotgrid.autodesk.com"
$env:FPT_AUTH_MODE = "user_password"
$env:FPT_USERNAME = "user@example.com"
$env:FPT_PASSWORD = "your-password"
vx cargo run -p fpt-cli -- auth test --output pretty-json
```

When debugging `scripts/local_count_projects.ps1`, you can also place a `.env` file in the repository root. The script loads it automatically and does not overwrite variables already set in the current shell.

```dotenv
FPT_SITE=https://openclaw.shotgrid.autodesk.com
FPT_AUTH_MODE=script
FPT_SCRIPT_NAME=openclaw
FPT_SCRIPT_KEY="your-script-key"
```

```powershell
pwsh -File .\scripts\local_count_projects.ps1 -AuthMode script -VerbosePage
```

> Pass secrets through environment variables or `.env`, not raw command-line arguments.
> On Windows, characters such as `^`, `&`, `!`, and `%` may be escaped or swallowed somewhere in the shell and process launch chain.
> The script now passes only `--auth-mode`, while credentials are loaded from the environment by the CLI.
> Its direct connectivity precheck uses `Invoke-WebRequest -SkipHttpErrorCheck`, so even a `400` response from ShotGrid can still surface the response body for diagnosis.

If the site uses two-factor authentication, you can also set:

```powershell
$env:FPT_AUTH_TOKEN = "123456"
vx cargo run -p fpt-cli -- auth test --output pretty-json
```

### Agent DX best practices

`fpt-cli` follows the Agent DX principles from [You Need to Rewrite Your CLI for AI Agents](https://justin.poehnelt.com/posts/rewrite-your-cli-for-ai-agents/):

**1. Schema introspection at runtime — do not guess**

```bash
# List all command names (low cost — no full payload)
fpt inspect list --output json

# Fetch contract for the specific command you need
fpt inspect command entity.batch.count --output json
```

**2. Input hardening against hallucination**

The CLI validates entity type names and rejects:
- Names containing `?` or `#` (query parameter / fragment injection)
- Names containing control characters (below ASCII 0x20)

This prevents hallucinated inputs like `entity get "Shot?fields=code" 123` from silently building malformed URLs.

**3. Context window discipline**

Use `inspect list` to get command names, then `inspect command <name>` for only the contracts you need.
Use `entity batch count` to count multiple entity types in one call instead of looping.
Request only the fields you need via the `fields` parameter.

**4. Write safety**

Every mutating command supports `--dry-run` to preview the request plan before execution.
Destructive operations (delete) require explicit `--yes`.

**5. OpenClaw skill**

The `skills/fpt-cli/SKILL.md` encodes all Agent DX invariants that cannot be inferred from `--help`:
- Schema introspection patterns
- Input hardening rules
- Context window discipline
- Write safety protocol

### Design principles

- **The CLI contract stays independent from transport implementation details**
- **JSON is the default output for agent-friendly integration**
- **`--output toon`** and **`--output pretty-json`** remain available for explicit human or tool-specific formatting needs

- **Write operations support `--dry-run`**
- **Future transports beyond REST can be added without breaking the OpenClaw-facing contract**
