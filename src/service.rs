use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::{QueryBuilder, SqlitePool, prelude::FromRow};
use std::sync::Arc;
use tokio::sync::{Mutex, Notify};

use uuid::Uuid;

use pagination::{Paginated, PaginationRequest, PaginationResponse, paginate};

#[derive(Debug)]
pub enum Error {
    Db(sqlx::Error),
}

impl From<sqlx::Error> for Error {
    fn from(value: sqlx::Error) -> Self {
        eprintln!("Error from database: {}", value);
        Self::Db(value)
    }
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Container {
    id: String,
    name: String,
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

mod api_model {
    use serde::{Deserialize, Serialize};
    use serde_json::from_str;

    use crate::service::db_model;

    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct Condition {
        pub field: String,
        pub operator: String,
        pub value: String,
    }

    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct Tag {
        pub id: String,
        pub container_id: String,
        pub name: String,
        pub event: String,
        pub conditions: Vec<Condition>,
        pub action: String,
    }

    impl From<&db_model::Tag> for Tag {
        fn from(value: &db_model::Tag) -> Self {
            let db_model::Tag {
                id,
                container_id,
                name,
                event,
                conditions,
                action,
            } = value;
            let cs: Vec<Condition> = match from_str(&conditions) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!(
                        "Error in serializing Vec<Condition> : string = {} , error = {}",
                        conditions, e
                    );
                    Vec::new()
                }
            };
            Self {
                id: id.to_string(),
                container_id: container_id.to_string(),
                name: name.to_string(),
                event: event.to_string(),
                conditions: cs,
                action: action.to_string(),
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct NewTag {
        pub name: String,
        pub event: String,
        pub conditions: Vec<Condition>,
        pub action: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    pub struct TagUpdate {
        pub name: Option<String>,
        pub event: Option<String>,
        pub conditions: Option<Vec<Condition>>,
        pub action: Option<String>,
    }
}

pub use api_model::{NewTag, Tag, TagUpdate};

mod db_model {
    use serde_json::to_string;
    use sqlx::prelude::FromRow;

    use crate::service::api_model;

    #[derive(Debug, FromRow, Clone)]
    pub struct Tag {
        pub id: String,
        pub container_id: String,
        pub name: String,
        pub event: String,
        pub conditions: String,
        pub action: String,
    }

    impl From<api_model::Tag> for Tag {
        fn from(value: api_model::Tag) -> Self {
            let api_model::Tag {
                id,
                container_id,
                name,
                event,
                conditions,
                action,
            } = value;
            Self {
                id,
                container_id,
                name,
                event,
                conditions: to_string(&conditions).unwrap(),
                action,
            }
        }
    }
}

impl Service {
    pub fn new(pool: SqlitePool) -> Arc<Self> {
        Arc::new(Self {
            pool,
            tracks_buffer: Arc::new(Mutex::new(Vec::new())),
            notify: Arc::new(Notify::new()),
        })
    }
    pub async fn create_container(&self, name: Option<String>) -> Result<Container, Error> {
        let id = Uuid::new_v4().to_string()[..8].to_string();
        let name = name.unwrap_or_else(|| "Unnamed".to_string());

        sqlx::query!("INSERT INTO containers (id, name) VALUES (?, ?)", id, name)
            .execute(&self.pool)
            .await?;

        Ok(Container { id, name })
    }

    pub async fn get_container(&self, cid: &str) -> Result<Option<Container>, Error> {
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
        let paginated = paginate!(
            &self.pool,
            Container,
            pagination,
            "SELECT id, name FROM containers"
        );

        Ok(paginated)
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
        let _tag: db_model::Tag = tag.clone().into();
        sqlx::query!(
            r#"
        INSERT INTO tags (id, container_id, name, event, conditions, action)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
            _tag.id,
            _tag.container_id,
            _tag.name,
            _tag.event,
            _tag.conditions,
            _tag.action
        )
        .execute(&self.pool)
        .await?;

        Ok(tag)
    }

    pub async fn list_tags(
        &self,
        cid: &str,
        pagination: PaginationRequest,
    ) -> Result<Paginated<Tag>, Error> {
        let paginated = paginate!(
            &self.pool,
            db_model::Tag,
            pagination,
            "SELECT id, container_id, name, event, conditions, action FROM tags WHERE container_id = ?",
            cid
        );

        Ok(Paginated {
            items: paginated.items.iter().map(Into::into).collect(),
            pagination: paginated.pagination,
        })
    }

    pub async fn update_tag(&self, tid: &str, tag_update: TagUpdate) -> Result<Option<Tag>, Error> {
        let TagUpdate {
            name,
            event,
            conditions,
            action,
        } = tag_update;
        let existing = sqlx::query_as!(
            db_model::Tag,
            r#"
        SELECT id, container_id, name, event, conditions, action
        FROM tags WHERE id = ?
        "#,
            tid
        )
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = existing else {
            return Ok(None);
        };
        let mut tag: Tag = (&row).into();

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

        let _tag: db_model::Tag = tag.clone().into();
        sqlx::query!(
            r#"
        UPDATE tags
        SET name = ?, event = ?, conditions = ?, action = ?
        WHERE id = ?
        "#,
            _tag.name,
            _tag.event,
            _tag.conditions,
            _tag.action,
            tid
        )
        .execute(&self.pool)
        .await?;

        Ok(Some(tag))
    }

    pub async fn delete_tag(&self, tid: &str) -> Result<(bool, Option<Tag>), Error> {
        let row = sqlx::query_as!(
            db_model::Tag,
            r#"
        SELECT id, container_id, name, event, conditions, action
        FROM tags WHERE id = ?
        "#,
            tid
        )
        .fetch_optional(&self.pool)
        .await?;

        let Some(_r) = row.clone() else {
            return Ok((false, None));
        };

        let tag = row.unwrap();

        sqlx::query!("DELETE FROM tags WHERE id = ?", tid)
            .execute(&self.pool)
            .await?;

        Ok((true, Some((&tag).into())))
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
            "INSERT INTO tracks (id, container_id, event, timestamp, data, received_at) ",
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
            SELECT id, container_id, event, timestamp, data, received_at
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
            SELECT id, container_id, event, timestamp, data, received_at
            FROM tracks
            ORDER BY rowid ASC
            "#
            )
        };
        Ok(rows)
    }
}
