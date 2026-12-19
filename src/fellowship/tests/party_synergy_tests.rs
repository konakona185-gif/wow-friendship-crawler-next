use bevy::prelude::*;

use super::*;
use crate::character::CharacterClass;
use crate::combat::{ActiveDungeonRun, CombatAttributes};
use crate::content::DungeonDifficulty;
use crate::fellowship::{
    Fellowship, FellowshipLootMode, LeaveFellowship, QueueSharedDungeonRequest, ReadyCheckOutcome,
    SetFellowshipLeader, SetFellowshipLootMode, SetReadyState, SharedDungeonOutcome,
    StartReadyCheck,
};
use crate::player::{FellowshipRole, PlayerId};

#[test]
fn fellowship_synergies_apply_and_revert_cleanly_between_coop_and_solo() {
    let mut app = setup_app();
    let tank = spawn_member(
        &mut app,
        1,
        CharacterClass::Warrior,
        FellowshipRole::Tank,
        Vec3::ZERO,
    );
    let healer = spawn_member(
        &mut app,
        2,
        CharacterClass::Priest,
        FellowshipRole::Healer,
        Vec3::new(10.0, 0.0, 0.0),
    );
    app.update();

    let tank_attrs = app.world().get::<CombatAttributes>(tank).unwrap();
    assert_eq!(tank_attrs.value(&id("stat.healing_power")), 15.0);

    let healer_attrs = app.world().get::<CombatAttributes>(healer).unwrap();
    assert_eq!(healer_attrs.value(&id("stat.armor")), 50.0);

    app.world_mut().write_message(LeaveFellowship {
        player_id: PlayerId(2),
    });
    app.update();

    let tank_attrs = app.world().get::<CombatAttributes>(tank).unwrap();
    assert_eq!(tank_attrs.value(&id("stat.healing_power")), 0.0);
    assert!(app.world().resource::<Fellowship>().party_summary().is_solo);
}

#[test]
fn shared_dungeon_requires_ready_check_in_coop_but_allows_solo() {
    let mut app = setup_app();
    let _solo = spawn_member(
        &mut app,
        1,
        CharacterClass::Warrior,
        FellowshipRole::Tank,
        Vec3::ZERO,
    );
    app.update();

    app.world_mut().write_message(QueueSharedDungeonRequest {
        initiator: PlayerId(1),
        dungeon_id: id("dungeon.deadmines"),
        difficulty: DungeonDifficulty::Normal,
        origin: Vec3::new(0.0, 0.0, 100.0),
        require_ready_check: true,
    });
    app.update();
    app.update();

    assert!(app
        .world()
        .resource::<ActiveDungeonRun>()
        .dungeon_id
        .is_some());

    let _healer = spawn_member(
        &mut app,
        2,
        CharacterClass::Priest,
        FellowshipRole::Healer,
        Vec3::new(5.0, 0.0, 0.0),
    );
    app.update();

    app.world_mut().write_message(SetFellowshipLeader {
        player_id: PlayerId(1),
    });
    app.world_mut().write_message(SetFellowshipLootMode {
        requester: PlayerId(1),
        mode: FellowshipLootMode::NeedBeforeGreed,
    });
    app.world_mut().write_message(StartReadyCheck);
    app.update();

    app.world_mut().write_message(QueueSharedDungeonRequest {
        initiator: PlayerId(1),
        dungeon_id: id("dungeon.deadmines"),
        difficulty: DungeonDifficulty::Heroic,
        origin: Vec3::new(0.0, 0.0, 100.0),
        require_ready_check: true,
    });
    app.update();

    let mut queue_outcomes = app
        .world_mut()
        .resource_mut::<Messages<SharedDungeonOutcome>>();
    let outcomes: Vec<_> = queue_outcomes.drain().collect();
    assert!(outcomes
        .iter()
        .any(|o| matches!(o, SharedDungeonOutcome::Rejected { .. })));

    app.world_mut().write_message(SetReadyState {
        player_id: PlayerId(1),
        ready: true,
    });
    app.world_mut().write_message(SetReadyState {
        player_id: PlayerId(2),
        ready: true,
    });
    app.update();

    let mut ready_reader = app
        .world_mut()
        .resource_mut::<Messages<ReadyCheckOutcome>>();
    let ready_events: Vec<_> = ready_reader.drain().collect();
    assert!(ready_events.last().is_some_and(|e| e.all_ready));
    assert_eq!(
        app.world().resource::<Fellowship>().loot_mode(),
        FellowshipLootMode::NeedBeforeGreed
    );
}
