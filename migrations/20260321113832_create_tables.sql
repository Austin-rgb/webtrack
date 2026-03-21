-- Add migration script here
CREATE TABLE
IF NOT EXISTS tracks
(
            id TEXT PRIMARY KEY NOT NULL,
            container_id TEXT NOT NULL,
            event TEXT NOT NULL,
            timestamp REAL NOT NULL,
            data_json TEXT NOT NULL,
            received_at TEXT NOT NULL
        );

CREATE TABLE
IF NOT EXISTS containers
(
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL
        );
CREATE TABLE
IF NOT EXISTS tags
(
            id TEXT PRIMARY KEY NOT NULL,
            container_id TEXT NOT NULL,
            name TEXT NOT NULL,
            event TEXT NOT NULL,
            conditions_json TEXT NOT NULL,
            action_json TEXT NOT NULL,
            FOREIGN KEY
(container_id) REFERENCES containers
(id) ON
DELETE CASCADE
        );

