use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::QueryBuilder;
use sqlx::SqlitePool;
use sqlx::prelude::FromRow;
use std::sync::Arc;
use tokio::sync::{Mutex, Notify};

use uuid::Uuid;

use crate::paginate;
use crate::pagination::Paginated;
use crate::pagination::PaginationRequest;
use crate::pagination::PaginationResponse;

#[derive(Debug, Serialize, Deserialize)]
pub struct Container {
    id: String,
    name: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Tag {
    id: String,
    container_id: String,
    name: String,
    event: String,
    conditions: String,
    action: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct NewTag {
    name: String,
    event: String,
    conditions: String,
    action: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct TagUpdate {
    name: Option<String>,
    event: Option<String>,
    conditions: Option<String>,
    action: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct Track {
    id: String,
    container_id: String,
    event: String,
    timestamp: f64,
    data: String,
    received_at: String,
}

#[derive(Deserialize)]
pub struct NewTrack {
    container_id: String,
    event: String,
    timestamp: f64,
    data: String,
}

pub struct Service {
    pool: SqlitePool,
    tracks_buffer: Arc<Mutex<Vec<Track>>>,
    notify: Arc<Notify>,
}

impl Service {
    pub fn new(pool: SqlitePool) -> Arc<Self> {
        Arc::new(Self {
            pool,
            tracks_buffer: Arc::new(Mutex::new(Vec::new())),
            notify: Arc::new(Notify::new()),
        })
    }
    pub async fn create_container(&self, name: Option<String>) -> Result<Container, sqlx::Error> {
        let id = Uuid::new_v4().to_string()[..8].to_string();
        let name = name.unwrap_or_else(|| "Unnamed".to_string());

        sqlx::query!("INSERT INTO containers (id, name) VALUES (?, ?)", id, name)
            .execute(&self.pool)
            .await?;

        Ok(Container { id, name })
    }

    pub async fn get_container(&self, cid: &str) -> Result<Option<Container>, sqlx::Error> {
        let row = sqlx::query_as!(
            Container,
            "SELECT id, name FROM containers WHERE id = ?",
            cid
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row)
    }

    pub async fn list_containers(
        &self,
        pagination: PaginationRequest,
    ) -> Result<Paginated<Container>, sqlx::Error> {
        let count = sqlx::query_scalar!("SELECT COUNT(*) FROM containers")
            .fetch_one(&self.pool)
            .await?;
        let rows = sqlx::query_as!(
            Container,
            "SELECT id, name FROM containers LIMIT ?",
            pagination.limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(Paginated(
            rows,
            PaginationResponse::new(count as u32, pagination),
        ))
    }

    pub async fn create_tag(
        &self,
        container_id: String,
        new_tag: NewTag,
    ) -> Result<Tag, sqlx::Error> {
        let NewTag {
            name,
            event,
            conditions,
            action,
        } = new_tag;
        let id = Uuid::new_v4().to_string()[..8].to_string();

        let tag = Tag {
            id: id.clone(),
            container_id,
            name,
            event,
            conditions,
            action,
        };
        let conditions_json = tag.conditions.to_string();
        let action_json = tag.action.to_string();
        sqlx::query!(
            r#"
        INSERT INTO tags (id, container_id, name, event, conditions_json, action_json)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
            tag.id,
            tag.container_id,
            tag.name,
            tag.event,
            conditions_json,
            action_json
        )
        .execute(&self.pool)
        .await?;

        Ok(tag)
    }

    pub async fn list_tags(
        &self,
        cid: &str,
        pagination: PaginationRequest,
    ) -> Result<Paginated<Tag>, sqlx::Error> {
        let paginated = paginate!(
            &self.pool,
            Tag,
            pagination,
            "SELECT id, container_id, name, event, conditions_json, action_json FROM tags WHERE container_id = ?",
            cid
        );

        Ok(paginated)
    }

    pub async fn update_tag(
        &self,
        tid: &str,
        tag_update: TagUpdate,
    ) -> Result<Option<Tag>, sqlx::Error> {
        let TagUpdate {
            name,
            event,
            conditions,
            action,
        } = tag_update;
        let existing = sqlx::query!(
            r#"
        SELECT id, container_id, name, event, conditions_json, action_json
        FROM tags WHERE id = ?
        "#,
            tid
        )
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = existing else {
            return Ok(None);
        };

        let mut tag = Tag {
            id: row.id,
            container_id: row.container_id,
            name: row.name,
            event: row.event,
            conditions: serde_json::from_str(&row.conditions_json).unwrap_or_default(),
            action: serde_json::from_str(&row.action_json).unwrap_or_default(),
        };

        if let Some(v) = name {
            tag.name = v;
        }
        if let Some(v) = event {
            tag.event = v;
        }
        if let Some(v) = conditions {
            tag.conditions = v;
        }
        if let Some(v) = action {
            tag.action = v;
        }

        let conditions_json = tag.conditions.to_string();
        let action_json = tag.action.to_string();

        sqlx::query!(
            r#"
        UPDATE tags
        SET name = ?, event = ?, conditions_json = ?, action_json = ?
        WHERE id = ?
        "#,
            tag.name,
            tag.event,
            conditions_json,
            action_json,
            tid
        )
        .execute(&self.pool)
        .await?;

        Ok(Some(tag))
    }

    pub async fn delete_tag(&self, tid: &str) -> Result<(bool, Option<Tag>), sqlx::Error> {
        let row = sqlx::query!(
            r#"
        SELECT id, container_id, name, event, conditions_json, action_json
        FROM tags WHERE id = ?
        "#,
            tid
        )
        .fetch_optional(&self.pool)
        .await?;

        let Some(r) = row else {
            return Ok((false, None));
        };

        let tag = Tag {
            id: r.id,
            container_id: r.container_id,
            name: r.name,
            event: r.event,
            conditions: serde_json::from_str(&r.conditions_json).unwrap_or_default(),
            action: serde_json::from_str(&r.action_json).unwrap_or_default(),
        };

        sqlx::query!("DELETE FROM tags WHERE id = ?", tid)
            .execute(&self.pool)
            .await?;

        Ok((true, Some(tag)))
    }

    pub fn start_worker(self: Arc<Self>) {
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = self.notify.notified() => {},
                    _ = tokio::time::sleep(std::time::Duration::from_secs(1)) => {},
                }

                self.flush_tracks().await;
            }
        });
    }

    pub async fn flush_tracks(&self) {
        let mut buffer = self.tracks_buffer.lock().await;

        if buffer.is_empty() {
            return;
        }

        let mut batch = buffer.drain(..).collect::<Vec<_>>();
        drop(buffer);

        let mut qb = QueryBuilder::new(
            "INSERT INTO tracks (id, container_id, event, timestamp, data_json, received_at) ",
        );

        qb.push_values(batch.iter(), |mut b, t| {
            b.push_bind(&t.id)
                .push_bind(&t.container_id)
                .push_bind(&t.event)
                .push_bind(t.timestamp)
                .push_bind(t.data.to_string())
                .push_bind(&t.received_at);
        });

        match qb.build().execute(&self.pool).await {
            Ok(_) => (),
            Err(e) => {
                eprintln!("Error inserting tracks batch: {}", e);
                self.tracks_buffer.lock().await.append(&mut batch);
                self.notify.notify_one();
            }
        };
    }

    pub async fn create_track(&self, payload: NewTrack) -> Track {
        let now = Utc::now();

        let track = Track {
            id: Uuid::new_v4().to_string()[..8].to_string(),
            container_id: payload.container_id,
            event: payload.event,
            timestamp: payload.timestamp,
            data: payload.data,
            received_at: now.to_rfc3339(),
        };

        let mut buffer = self.tracks_buffer.lock().await;
        buffer.push(track.clone());
        if buffer.len() >= 50 {
            self.notify.notify_one();
        }

        track
    }

    pub async fn list_tracks(
        &self,
        container_id: Option<&str>,
        pagination: PaginationRequest,
    ) -> Result<Paginated<Track>, sqlx::Error> {
        let rows = if let Some(cid) = container_id {
            paginate!(
                &self.pool,
                Track,
                pagination.clone(),
                r#"
            SELECT id, container_id, event, timestamp, data_json, received_at
            FROM tracks
            WHERE container_id = ?
            ORDER BY rowid ASC
            "#,
                cid
            )
        } else {
            paginate!(
                &self.pool,
                Track,
                pagination,
                r#"
            SELECT id, container_id, event, timestamp, data_json, received_at
            FROM tracks
            ORDER BY rowid ASC
            "#
            )
        };
        Ok(rows)
    }
}
fn parse_conditions(raw: &str) -> Vec<Value> {
    raw.lines()
        .filter_map(|line| {
            let parts: Vec<_> = line.split(',').map(|p| p.trim()).collect();
            if parts.len() == 3 {
                Some(serde_json::json!({
                    "field": parts[0],
                    "operator": parts[1],
                    "value": parts[2]
                }))
            } else {
                None
            }
        })
        .collect()
}
