# WebTrack

WebTrack is a small event tracking service built with Actix Web and SQLite. It exposes a JSON API for containers, tags, and tracking events, plus a simple admin UI rendered with Tera templates.

## Features

- Create and manage containers
- Attach tags with conditions/actions to containers
- Track events from web client(`/track`) and list them with pagination
- Admin UI for containers, tags, and tracks

## Tech Stack

- Rust + Actix Web
- SQLite via `sqlx`
- Tera templates
- `pagination` crate (local workspace dependency)

## Project Structure

- `src/main.rs`: app entry point and server boot
- `src/config.rs`: API and admin route wiring
- `src/handlers.rs`: public JSON API handlers
- `src/admin_handlers.rs`: admin UI handlers
- `src/service.rs`: database and domain logic
- `templates/`: Tera templates for admin UI
- `migrations/`: SQL schema migrations
- `database.db`: local SQLite database file

## API Documentation

See `API.md` for the endpoint reference.

## Setup

### Prerequisites

- Rust toolchain (stable)
- SQLite (optional, for inspecting `database.db`)

### Database

The app connects to `sqlite:database.db/?mode=rwc`, which creates the database file if it doesn’t exist. You still need to apply the schema in `migrations/20260321113832_create_tables.sql`.

Apply the migration with one of the following approaches:

Option A: Using `sqlite3`

```bash
sqlite3 database.db < migrations/20260321113832_create_tables.sql
```

Option B: Using `sqlx-cli`

```bash
cargo install sqlx-cli
sqlx database create
sqlx migrate run
```

## Running the Server

```bash
cargo run
```

The server binds to `0.0.0.0:5000`.

## Admin UI

The admin routes are mounted at:

- `/` (container list)
- `/admin/containers/{cid}`
- `/admin/containers/{cid}/snippet`
- `/admin/tracks`
- `/test-page/{cid}`

## Notes

- Track events are buffered in memory and flushed in batches.
- Pagination defaults: `page=1`, `limit=100` (max `1000`).
