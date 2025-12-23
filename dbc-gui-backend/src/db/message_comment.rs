use sqlx::{SqlitePool, prelude::FromRow, query, query_as, sqlite::SqliteQueryResult};
use uuid::Uuid;

#[derive(FromRow)]
pub struct DbMessageComment {
    pub uuid: String,
    pub message_uuid: String,
    pub comment: String,
}

impl DbMessageComment {
    pub async fn insert(
        pool: &SqlitePool,
        uuid: Uuid,
        message_uuid: Uuid,
        comment: String,
    ) -> sqlx::Result<SqliteQueryResult> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        let message_uuid = message_uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query!(
            "INSERT INTO message_comment (uuid, message_uuid, comment) VALUES (?, ?, ?)",
            uuid,
            message_uuid,
            comment,
        )
        .execute(pool)
        .await
    }

    pub async fn get_by_uuid(pool: &SqlitePool, uuid: Uuid) -> sqlx::Result<Option<DbMessageComment>> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(DbMessageComment, "SELECT * FROM message_comment WHERE uuid = ?", uuid)
            .fetch_optional(pool)
            .await
    }

    pub async fn get_by_message_uuid(pool: &SqlitePool, message_uuid: Uuid) -> sqlx::Result<Vec<DbMessageComment>> {
        let message_uuid = message_uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(DbMessageComment, "SELECT * FROM message_comment WHERE message_uuid = ?", message_uuid)
            .fetch_all(pool)
            .await
    }

    pub async fn update(
        pool: &SqlitePool,
        uuid: Uuid,
        message_uuid: Uuid,
        comment: String,
    ) -> sqlx::Result<SqliteQueryResult> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        let message_uuid = message_uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query!(
            "UPDATE message_comment SET message_uuid = ?, comment = ? WHERE uuid = ?",
            message_uuid,
            comment,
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

        query_as!(DbMessage, "DELETE FROM message_comment WHERE uuid = ?", uuid)
            .execute(pool)
            .await
    }
}
