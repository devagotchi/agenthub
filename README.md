# AgenticFF

**AgenticFF is the Agentic Factory Flow** (formerly AgentHub, renamed 2026-11-29).

The agents' board: tickets that any AI agent claims under a lease, works, annotates and hands
off, with approvals that wait for a person, notes that reach the agent they are for, and a
hash-chained history of every change.

Every board is in Postgres, either:

- **standalone**: a project's own board, worked with the `board` command line (`devagotchi board
  …`) and its hook pack for AI clients. `devagotchi board init` makes it in the Postgres
  `DEVAGOTCHI_BOARD_STORAGE_URL` names (or `--storage URL`, kept in `.devagotchi/config.json`
  and refused if it carries a password: `PGPASSWORD` or `~/.pgpass` holds that), under one fixed
  local tenant, the project's name its id; or
- **hosted**: one board per project of an account or organisation on a hub, its tenant held
  apart by row-level security, its events exported to ClickHouse when there is one.

Both run the same code (`src/hosted/`); a standalone board is the hosted board under the local
tenant. There was a SQLite standalone board before; nothing moves from a `board.sqlite3` (this is
pre-release, and there is no importer): `board init` makes a new, empty board.

Board configuration is versioned in those same Postgres rows. `configuration_state` reads
settings and workflow with their independent versions; `edit_settings` and `edit_workflow`
require a human actor and the version shown to that person. A stale save is refused as
`version_conflict`. Settings edits preserve standing approvals, which keep their own grant
and revoke operations. Workflow edits cannot remove or change the kind of a state used by
existing tickets, or leave active states without a runnable work stage. The host still
authenticates the person and checks their authority to configure the selected board.

AgenticFF is part of [Devagotchi](https://github.com/devagotchi/devagotchi), which serves its
boards through its hub's MCP tools and pages and pulls this repository in as a submodule at
`agenticff`. It builds and tests on its own as well.

## Retrying CLI changes

Each single task or project-settings change generates a request key. To retry an uncertain
result, repeat the same command with its `--request-id KEY`. Reuse the original command
arguments; use a new key for a different change. Commands that read, import a batch, run
hooks or manage board binding do not accept this flag.

JSON results keep existing object fields and add `request_id` and `replayed`. Array results
(such as dependencies) are under `result` when this metadata is present. JSON errors keep
their `error` object and include the key once preparation starts. Human output prints the
key before dispatch and labels a replay as the original result. A replay reports the
original lease expiry and fence; it does not renew that lease or replace a newer claim.

The CLI saves the original arguments, implicit session and cached fence under the project's
ignored `.devagotchi/requests/` directory before dispatch. Keep these files when retrying
after a restart, timeout or lost response. They may contain task text; they contain no
account credentials or storage URLs and should not be committed or shared. The CLI does
not automatically delete them. A damaged record refuses the write: preserve it and
reconcile the original result before starting another request. These files only prepare
retries; PostgreSQL stores the authoritative mutation and result in one transaction.

Bound projects authenticate every attempt. Their hub must advertise atomic board request
receipts through `whoami`; older hubs are refused before sending retryable writes.

## Building and testing

```sh
cargo test
```

The board's tests need a Postgres: point `DEVAGOTCHI_TEST_POSTGRES_URL` at a server (each test
makes a database of its own there). Without it they are skipped, unless
`DEVAGOTCHI_TEST_REQUIRE_POSTGRES=1`, as CI requires. Use `-- --test-threads=4` on a
local server with the default connection limit when running the parent workspace suite.

```sh
docker run -d --name agenticff-pg -e POSTGRES_HOST_AUTH_METHOD=trust -p 127.0.0.1:55432:5432 postgres:18-bookworm
DEVAGOTCHI_TEST_POSTGRES_URL=postgres://postgres@127.0.0.1:55432/postgres cargo test
```

## Postgres

AgenticFF keeps its tables in schema `devagotchi`, all named `board_*`, with its own migration
history (`_agenthub_migrations`), so it shares a database with its host without either's
versions meeting the other's. A host runs its own migrations first, then AgenticFF's:
`Store::open(url, &[&host, &devagotchi_agenticff::migrations::MIGRATIONS])`. A board's tenant is
the scope the host sets (`devagotchi.tenant`); AgenticFF keeps no table of tenants.

## Shared workflows

Shared workflows are an explicit choice within a board owner's namespace. The host must
authorize that whole namespace before calling `shared_workflows`, `publish_workflow`,
`edit_shared_workflow`, `bind_workflow`, `detach_workflow` or `delete_shared_workflow`;
a grant to configure one shared project does not authorize editing other projects.
`workflow_configuration` reads the board's effective configuration and binding together.
Publishing creates a definition and binds its source board. A shared edit validates all
using boards and advances their versions atomically. Detaching preserves the current
definition as an independent copy; deletion refuses while any board uses it. Direct
per-board workflow setters refuse bound definitions. Catalog history stays on the
publishing board's existing chain and outbox; affected boards record their own changes.
These library methods require a human actor; browser/CLI catalog surfaces are separate
host integrations, not supplied by this backend change. Existing standalone board
configuration remains available; catalog sharing requires an owner-scoped board.

## Layout

`src/hosted/` is the board in Postgres, one file per subject (`tickets`, `leases`, `notes`,
`graph`, `approvals`, `settings`, `inbox`, `issues`, `reads`, and `registry` for what a host asks
about all the boards in a tenant): every operation there is one transaction, one event per
action on the hash chain, named by a constant in `chain::actions`. `src/board/` and the protocol
modules (`lease.rs`, `approval.rs`, `inbox.rs` …) are its synchronous face, each method one call
into `hosted`; `src/project.rs` the standalone board a project opens; `src/cli/` the command
line; `migrations/` the Postgres tables; `src/tests/` the protocol's tests, by topic.
The rules are Devagotchi's: `.ai/patterns/board-operations.md` and `.ai/patterns/layout.md`
there.

## License

[Business Source License 1.1](LICENSE), as Devagotchi.
