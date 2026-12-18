use tellus::{HostConfig, InMemoryStore, Persistence};

use crate::{
    game::{GameHost, GameHostError, Users},
    test_support::ShuffledDeckSource,
    user::UserId,
};

#[tokio::test]
async fn create_then_cut_for_deal_routes_to_same_entity() {
    let store = InMemoryStore::default();
    let persistence = Persistence::new(store.clone()).with_snapshot_store(store);

    let game_host = GameHost::start(persistence, HostConfig::default());

    let host = UserId::new();
    let guest = UserId::new();

    let game_id = game_host
        .create(Users::new(host, guest), ShuffledDeckSource::default())
        .await
        .expect("game must be created");

    game_host
        .cut_for_deal(game_id, host)
        .await
        .expect("host must be able to cut for the deal");
}

#[tokio::test]
async fn cut_for_deal_by_unknown_user_is_rejected() {
    let store = InMemoryStore::default();
    let persistence = Persistence::new(store.clone()).with_snapshot_store(store);

    let game_host = GameHost::start(persistence, HostConfig::default());

    let host = UserId::new();
    let guest = UserId::new();
    let unknown = UserId::new();

    let game_id = game_host
        .create(Users::new(host, guest), ShuffledDeckSource::default())
        .await
        .expect("game must be created");

    let result = game_host.cut_for_deal(game_id, unknown).await;

    assert!(
        matches!(result, Err(GameHostError::Rejected(_))),
        "expected GameHostError::Rejected, got {result:?}"
    );
}
