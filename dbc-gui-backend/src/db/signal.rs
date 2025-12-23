use argon2::{
    Argon2, PasswordHash, PasswordVerifier,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use sqlx::{prelude::FromRow, query, query_as, sqlite::SqliteQueryResult, SqlitePool};
use uuid::Uuid;

#[derive(FromRow)]
pub struct DbSignal {
    pub id: Uuid,
    pub name: String,
    pub value_type: String,
    pub byte_order: String,
    pub start_bit: i64,
    pub length: i64,
    pub factor: f64,
    pub offset: f64,
    pub min: f64,
    pub max: f64,
    pub unit: String,
    pub comment: String,
}

impl DbSignal {
    pub async fn insert(
        pool: &SqlitePool,
        id: Uuid,
        name: String,
        value_type: String,
        byte_order: String,
        start_bit: i64,
        length: i64,
        factor: f64,
        offset: f64,
        min: f64,
        max: f64,
        unit: String,
        comment: String,
    ) -> sqlx::Result<SqliteQueryResult> {
        query!(
            "INSERT INTO user (username, passhash) VALUES (?, ?)",
            username,
            passhash,
        )
        .execute(pool)
        .await
    }

    pub async fn get_by_id(pool: &SqlitePool, id: i64) -> sqlx::Result<Option<DbUser>> {
        query_as!(DbUser, "SELECT * FROM user WHERE id = ?", id,)
            .fetch_optional(pool)
            .await
    }

    pub async fn get_by_username(
        pool: &SqlitePool,
        username: &str,
    ) -> sqlx::Result<Option<DbUser>> {
        query_as!(DbUser, "SELECT * FROM user WHERE username = ?", username,)
            .fetch_optional(pool)
            .await
    }

    pub fn verify_password(&self, password: &str) -> bool {
        let passhash = PasswordHash::new(&self.passhash).unwrap();
        Argon2::default()
            .verify_password(password.as_bytes(), &passhash)
            .is_ok()
    }
}

impl From<DbSignal> for ReadSignal {
    fn from(value: DbSignal) -> Self {
        Self {
            id: value.id,
            username: value.username,
        }
    }
}
