pub mod  users;
use sqlx::{
    postgres::PgPoolOptions,
    Pool,
    Postgres,
};

pub async fn connect_db(
    database_url: &str,
) -> Pool<Postgres> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .unwrap()
}