use dbc_gui_lib::ReadSignal;
use sqlx::{SqlitePool, prelude::FromRow, query, query_as, sqlite::SqliteQueryResult};
use uuid::Uuid;

#[derive(FromRow)]
pub struct DbSignal {
    pub uuid: String,
    pub message_uuid: String,
    pub name: String,
    pub value_type: String,
    pub byte_order: String,
    pub start_bit: i64,
    pub length: i64,
    pub factor: f64,
    pub offset: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub unit: Option<String>,
}

impl DbSignal {
    pub async fn insert(
        pool: &SqlitePool,
        uuid: Uuid,
        message_uuid: Uuid,
        name: String,
        value_type: String,
        byte_order: String,
        start_bit: i64,
        length: i64,
        factor: f64,
        offset: f64,
        min: Option<f64>,
        max: Option<f64>,
        unit: Option<String>,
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
            r#"
INSERT INTO signal (
    uuid, message_uuid, name, value_type, byte_order, start_bit, length, factor, offset, min, max, unit
) VALUES (
    ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
)"#,
            uuid,
            message_uuid,
            name,
            value_type,
            byte_order,
            start_bit,
            length,
            factor,
            offset,
            min,
            max,
            unit,
        )
        .execute(pool)
        .await
    }

    pub async fn get_by_uuid(pool: &SqlitePool, uuid: Uuid) -> sqlx::Result<Option<DbSignal>> {
        let uuid = uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(DbSignal, "SELECT * FROM signal WHERE uuid = ?", uuid)
            .fetch_optional(pool)
            .await
    }

    pub async fn get_by_message_uuid(
        pool: &SqlitePool,
        message_uuid: Uuid,
    ) -> sqlx::Result<Option<DbSignal>> {
        let message_uuid = message_uuid
            .as_hyphenated()
            .encode_lower(&mut Uuid::encode_buffer())
            .to_string();

        query_as!(
            DbSignal,
            "SELECT * FROM signal WHERE message_uuid = ?",
            message_uuid
        )
        .fetch_optional(pool)
        .await
    }

    pub async fn update(
        pool: &SqlitePool,
        uuid: Uuid,
        message_uuid: Uuid,
        name: String,
        value_type: String,
        byte_order: String,
        start_bit: i64,
        length: i64,
        factor: f64,
        offset: f64,
        min: Option<f64>,
        max: Option<f64>,
        unit: Option<String>,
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
            r#"
UPDATE signal
SET message_uuid = ?, name = ?, value_type = ?, byte_order = ?, start_bit = ?, length = ?, factor = ?, offset = ?, min = ?, max = ?, unit = ?
WHERE uuid = ?
"#,
message_uuid,
name,
value_type,
byte_order,
start_bit,
length,
factor,
offset,
min,
max,
unit,
uuid,
        )
        .execute(pool)
        .await
    }
}

pub async fn delete_by_uuid(pool: &SqlitePool, uuid: Uuid) -> sqlx::Result<SqliteQueryResult> {
    let uuid = uuid
        .as_hyphenated()
        .encode_lower(&mut Uuid::encode_buffer())
        .to_string();

    query_as!(DbSignal, "DELETE FROM signal WHERE uuid = ?", uuid)
        .execute(pool)
        .await
}
