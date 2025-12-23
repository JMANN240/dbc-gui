use sqlx::{SqlitePool, prelude::FromRow, query, query_as, sqlite::SqliteQueryResult};
use uuid::Uuid;

#[derive(FromRow)]
pub struct DbSignalComment {
    pub uuid: String,
    pub signal_uuid: String,
    pub comment: String,
}

impl DbSignalComment {
    pub async fn insert(
        pool: &SqlitePool,
        uuid: Uuid,
        signal_uuid: Uuid,
        comment: String,
    ) -> sqlx::Result<SqliteQueryResult> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        let signal_uuid = signal_uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query!(
            "INSERT INTO signal_comment (uuid, signal_uuid, comment) VALUES (?, ?, ?)",
            uuid,
            signal_uuid,
            comment,
        )
        .execute(pool)
        .await
    }

    pub async fn get_by_uuid(pool: &SqlitePool, uuid: Uuid) -> sqlx::Result<Option<DbSignalComment>> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(DbSignalComment, "SELECT * FROM signal_comment WHERE uuid = ?", uuid)
            .fetch_optional(pool)
            .await
    }

    pub async fn get_by_signal_uuid(pool: &SqlitePool, signal_uuid: Uuid) -> sqlx::Result<Vec<DbSignalComment>> {
        let signal_uuid = signal_uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(DbSignalComment, "SELECT * FROM signal_comment WHERE signal_uuid = ?", signal_uuid)
            .fetch_all(pool)
            .await
    }

    pub async fn update(
        pool: &SqlitePool,
        uuid: Uuid,
        signal_uuid: Uuid,
        comment: String,
    ) -> sqlx::Result<SqliteQueryResult> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        let signal_uuid = signal_uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query!(
            "UPDATE signal_comment SET signal_uuid = ?, comment = ? WHERE uuid = ?",
            signal_uuid,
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

        query_as!(DbMessage, "DELETE FROM signal_comment WHERE uuid = ?", uuid)
            .execute(pool)
            .await
    }
}
