use std::assert_matches;

use tellus::{HostConfig, InMemoryStore, Persistence};

use crate::{
    game::{GameHost, GameId, Users},
    game_session::{AckReply, GameSessionHost, GameSessionHostError},
    user::UserId,
};

#[tokio::test]
async fn create_then_ack_cut_for_deal_routes_to_same_entity() {
    let config = HostConfig::default();

    let store = InMemoryStore::default();
    let persistence = Persistence::new(store.clone()).with_snapshot_store(store);

    let game_host = GameHost::start(persistence.clone(), config);
    let session_host = GameSessionHost::start(persistence, config, game_host);

    let host = UserId::new();
    let guest = UserId::new();

    let session_id = session_host
        .create(GameId::new(), Users::new(host, guest))
        .await
        .expect("session must be created");

    let reply = session_host
        .ack_cut_for_deal(session_id, host)
        .await
        .expect("host must be able to acknowledge the cut");

    assert_eq!(reply, AckReply::Pending);

    let reply = session_host
        .ack_cut_for_deal(session_id, guest)
        .await
        .expect("guest must be able to acknowledge the cut");

    assert_eq!(reply, AckReply::Acked);
}

#[tokio::test]
async fn ack_cut_for_deal_by_unknown_user_is_rejected() {
    let config = HostConfig::default();

    let store = InMemoryStore::default();
    let persistence = Persistence::new(store.clone()).with_snapshot_store(store);

    let game_host = GameHost::start(persistence.clone(), config);
    let session_host = GameSessionHost::start(persistence, config, game_host);

    let host = UserId::new();
    let guest = UserId::new();
    let unknown = UserId::new();

    let session_id = session_host
        .create(GameId::new(), Users::new(host, guest))
        .await
        .expect("session must be created");

    let result = session_host.ack_cut_for_deal(session_id, unknown).await;

    assert_matches!(
        result,
        Err(GameSessionHostError::Rejected(_)),
        "expected GameSessionHostError::Rejected, got {result:?}"
    );
}
