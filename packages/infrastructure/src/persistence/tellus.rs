use tellus::Persistence;
use tellus_persistence_postgres::{Error, PostgresStore, sqlx::PgPool};

pub type TellusPersistence = Persistence<PostgresStore, PostgresStore>;

pub async fn configure(pool: PgPool) -> Result<TellusPersistence, Error> {
    let store = PostgresStore::new(pool);
    store.migrate().await?;
    Ok(Persistence::new(store.clone()).with_snapshot_store(store))
}
