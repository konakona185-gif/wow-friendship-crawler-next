use bevy::prelude::*;

use super::*;
use crate::character::CharacterClass;
use crate::combat::HealthPool;
use crate::fellowship::{
    ApplyAuthoritativeSnapshot, ConnectionState, DisconnectPlayerRequest, Fellowship,
    FellowshipNetworkSession, NetworkAuthorityRole, ReconnectPlayerRequest, RequestSyncSnapshot,
    SessionNetworkEvent, SnapshotBroadcasted,
};
use crate::player::{FellowshipRole, PlayerId};

#[test]
fn host_server_replicates_authoritative_snapshot_and_client_applies_it() {
    let mut host_app = setup_app();
    host_app
        .world_mut()
        .resource_mut::<FellowshipNetworkSession>()
        .authority = NetworkAuthorityRole::HostServer;

    let host_p1 = spawn_member(
        &mut host_app,
        1,
        CharacterClass::Warrior,
        FellowshipRole::Tank,
        Vec3::new(12.0, 0.0, -4.0),
    );
    host_app
        .world_mut()
        .get_mut::<HealthPool>(host_p1)
        .unwrap()
        .apply_damage(250.0)
        .unwrap();
    host_app.update();

    host_app.world_mut().write_message(RequestSyncSnapshot);
    host_app.update();

    let snapshot = {
        let mut writer = host_app
            .world_mut()
            .resource_mut::<Messages<SnapshotBroadcasted>>();
        writer.drain().last().unwrap().snapshot
    };
    assert_eq!(snapshot.tick, 1);
    assert_eq!(snapshot.members.len(), 1);
    assert_eq!(snapshot.members[0].health_current, 750.0);

    let mut client_app = setup_app();
    client_app
        .world_mut()
        .resource_mut::<FellowshipNetworkSession>()
        .authority = NetworkAuthorityRole::Client;

    let client_p1 = spawn_member(
        &mut client_app,
        1,
        CharacterClass::Warrior,
        FellowshipRole::Tank,
        Vec3::ZERO,
    );
    client_app.update();

    client_app
        .world_mut()
        .write_message(ApplyAuthoritativeSnapshot { snapshot });
    client_app.update();

    assert_eq!(
        client_app
            .world()
            .get::<HealthPool>(client_p1)
            .unwrap()
            .current(),
        750.0
    );
    assert_eq!(
        client_app
            .world()
            .get::<Transform>(client_p1)
            .unwrap()
            .translation,
        Vec3::new(12.0, 0.0, -4.0)
    );
}

#[test]
fn ungraceful_disconnect_preserves_slot_until_grace_expiry_or_reconnect() {
    let mut app = setup_app();
    app.world_mut()
        .resource_mut::<FellowshipNetworkSession>()
        .grace_period_seconds = 10.0;

    let _p1 = spawn_member(
        &mut app,
        1,
        CharacterClass::Warrior,
        FellowshipRole::Tank,
        Vec3::ZERO,
    );
    let _p2 = spawn_member(
        &mut app,
        2,
        CharacterClass::Priest,
        FellowshipRole::Healer,
        Vec3::new(4.0, 0.0, 0.0),
    );
    app.update();

    app.world_mut().write_message(DisconnectPlayerRequest {
        player_id: PlayerId(2),
        graceful: false,
    });
    app.update();

    assert!(matches!(
        app.world()
            .resource::<FellowshipNetworkSession>()
            .connection_state(PlayerId(2)),
        Some(ConnectionState::Disconnected { .. })
    ));
    assert!(app.world().resource::<Fellowship>().contains(PlayerId(2)));

    app.world_mut().write_message(ReconnectPlayerRequest {
        player_id: PlayerId(2),
    });
    app.update();
    assert_eq!(
        app.world()
            .resource::<FellowshipNetworkSession>()
            .connection_state(PlayerId(2)),
        Some(ConnectionState::Connected)
    );

    app.world_mut().write_message(DisconnectPlayerRequest {
        player_id: PlayerId(2),
        graceful: false,
    });
    advance_seconds(&mut app, 11.0);
    app.update();
    app.update();

    assert!(!app.world().resource::<Fellowship>().contains(PlayerId(2)));
    let mut events = app
        .world_mut()
        .resource_mut::<Messages<SessionNetworkEvent>>();
    assert!(events
        .drain()
        .any(|e| matches!(e, SessionNetworkEvent::PlayerTimedOut(PlayerId(2)))));
}
