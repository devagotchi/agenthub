//! AgenticFF's tables in Postgres (`migrations/`), all `board_*` in schema `devagotchi`, with a
//! version history of their own, `_agenthub_migrations`, so they never meet the versions of
//! the host's migrations in the same database. A host runs its own migrations first (they may
//! make the schema and the role `devagotchi_hub`), then these: `Store::open(url, &[&host,
//! &MIGRATIONS])`.
//!
//! The history table keeps its first name, `_agenthub_migrations`, past the rename to AgenticFF:
//! renaming it would make every existing database run its migrations again. It and the
//! `board_*` tables move to the `agenticff_` prefix together, by a migration of their own.

use std::borrow::Cow;

use devagotchi_store::Migrator;

pub static MIGRATIONS: Migrator = Migrator {
    table_name: Cow::Borrowed("_agenthub_migrations"),
    ignore_missing: true,
    ..sqlx::migrate!("./migrations")
};

#[cfg(test)]
mod tests;
