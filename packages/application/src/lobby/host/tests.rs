use tellus::{HostConfig, InMemoryStore, Persistence};

use crate::{
    lobby::{LobbyError, LobbyHost, LobbyHostError, LobbyId},
    user::UserId,
};

#[tokio::test]
async fn create_then_join_routes_to_same_entity() {
    let store = InMemoryStore::default();
    let persistence = Persistence::new(store.clone()).with_snapshot_store(store);

    let lobby_host = LobbyHost::start(persistence, HostConfig::default());

    let host = UserId::new();
    let guest = UserId::new();

    let lobby_id = lobby_host
        .create(host)
        .await
        .expect("lobby must be created");

    lobby_host
        .join(lobby_id, guest)
        .await
        .expect("guest must be able to join the lobby");
}

#[tokio::test]
async fn join_nonexistent_lobby_fails() {
    let store = InMemoryStore::default();
    let persistence = Persistence::new(store.clone()).with_snapshot_store(store);

    let lobby_host = LobbyHost::start(persistence, HostConfig::default());

    let lobby_id = LobbyId::new();
    let guest = UserId::new();

    let result = lobby_host.join(lobby_id, guest).await;

    assert!(
        matches!(result, Err(LobbyHostError::Rejected(_))),
        "expected LobbyHostError::Rejected, got {result:?}"
    );
}
