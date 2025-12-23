use std::str::FromStr;

use dbc_gui_lib::ReadMessage;
use sqlx::{SqlitePool, prelude::FromRow, query, query_as, sqlite::SqliteQueryResult};
use uuid::{Uuid, fmt::Hyphenated};

#[derive(FromRow)]
pub struct DbMessage {
    pub uuid: String,
    pub user_id: i64,
    pub name: String,
    pub can_id: i64,
    pub size: i64,
}

impl DbMessage {
    pub async fn insert(
        pool: &SqlitePool,
        uuid: Uuid,
        user_id: i64,
        name: String,
        can_id: i64,
        size: i64,
    ) -> sqlx::Result<Self> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(
            Self,
            "INSERT INTO message (uuid, user_id, name, can_id, size) VALUES (?, ?, ?, ?, ?) RETURNING *",
            uuid,
            user_id,
            name,
            can_id,
            size,
        )
        .fetch_one(pool)
        .await
    }

    pub async fn get_by_uuid(pool: &SqlitePool, uuid: Uuid) -> sqlx::Result<Option<DbMessage>> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(DbMessage, "SELECT * FROM message WHERE uuid = ?", uuid)
            .fetch_optional(pool)
            .await
    }

    pub async fn update(
        pool: &SqlitePool,
        uuid: Uuid,
        user_id: i64,
        name: String,
        can_id: i64,
        size: i64,
    ) -> sqlx::Result<SqliteQueryResult> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query!(
            "UPDATE message SET name = ?, user_id = ?, can_id = ?, size = ? WHERE uuid = ?",
            name,
            user_id,
            can_id,
            size,
            uuid,
        )
        .execute(pool)
        .await
    }

    pub async fn delete_by_uuid(pool: &SqlitePool, uuid: Uuid) -> sqlx::Result<SqliteQueryResult> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(DbMessage, "DELETE FROM message WHERE uuid = ?", uuid)
            .execute(pool)
            .await
    }
}

impl TryFrom<DbMessage> for ReadMessage {
    type Error = uuid::Error;

    fn try_from(value: DbMessage) -> Result<Self, Self::Error> {
        Ok(Self {
            uuid: Hyphenated::from_str(value.uuid.as_str())?.into_uuid(),
            user_id: value.user_id,
            name: value.name,
            can_id: value.can_id,
            size: value.size,
        })
    }
}
