use bevy::prelude::*;

use super::*;
use crate::combat::dungeon::spawn_enemy_from_archetype;
use crate::combat::{
    ActiveDungeonRun, BossEncounterState, BossPhaseTransitioned, DungeonRunEvent, HealthPool,
    ResetDungeonEncounterRequest, StartDungeonRunRequest,
};
use crate::content::DungeonDifficulty;

fn drain_dungeon_events(app: &mut App) -> Vec<DungeonRunEvent> {
    let mut reader = app.world_mut().resource_mut::<Messages<DungeonRunEvent>>();
    reader.drain().collect()
}

fn drain_phase_events(app: &mut App) -> Vec<BossPhaseTransitioned> {
    let mut reader = app
        .world_mut()
        .resource_mut::<Messages<BossPhaseTransitioned>>();
    reader.drain().collect()
}

#[test]
fn boss_phase_transitions_scale_damage_and_fire_once() {
    let database = classic_database();
    let mut app = setup_app(database);
    let _player = spawn_player(&mut app, Vec3::ZERO, 2000.0);

    let boss = {
        let db = app.world().resource::<ContentDatabase>().clone();
        let mut commands = app.world_mut().commands();
        spawn_enemy_from_archetype(
            &mut commands,
            &db,
            &id("archetype.edwin_vancleef"),
            Vec3::new(2.0, 0.0, 0.0),
            DungeonDifficulty::MythicPlus { keystone_level: 3 },
            None,
        )
        .unwrap()
    };
    app.update();

    let max_hp = app.world().get::<HealthPool>(boss).unwrap().maximum();
    app.world_mut()
        .get_mut::<HealthPool>(boss)
        .unwrap()
        .apply_damage(max_hp * 0.45)
        .unwrap();

    app.update();
    let phase_events = drain_phase_events(&mut app);
    assert_eq!(phase_events.len(), 1);
    assert_eq!(phase_events[0].new_phase, 2);

    let state = app.world().get::<BossEncounterState>(boss).unwrap();
    assert_eq!(state.current_phase, 2);
    assert!((state.phase_damage_multiplier - 1.25).abs() < 0.001);

    app.world_mut()
        .get_mut::<HealthPool>(boss)
        .unwrap()
        .apply_damage(max_hp * 0.35)
        .unwrap();

    app.update();
    let phase_events = drain_phase_events(&mut app);
    assert_eq!(phase_events.len(), 1);
    assert_eq!(phase_events[0].new_phase, 3);
}

#[test]
fn dungeon_run_progresses_encounters_and_resets_on_wipe() {
    let database = classic_database();
    let mut app = setup_app(database);
    let player = spawn_player(&mut app, Vec3::new(0.0, 0.0, 30.0), 1000.0);

    app.world_mut().write_message(StartDungeonRunRequest {
        dungeon_id: id("dungeon.deadmines"),
        difficulty: DungeonDifficulty::Mythic,
        origin: Vec3::ZERO,
    });
    app.update();

    let events = drain_dungeon_events(&mut app);
    assert!(events.iter().any(|e| matches!(
        e,
        DungeonRunEvent::EncounterSpawned {
            encounter_id,
            enemy_count: 3
        } if encounter_id == "defias_patrol"
    )));

    let spawned_first = app
        .world()
        .resource::<ActiveDungeonRun>()
        .spawned_enemies
        .clone();
    assert_eq!(spawned_first.len(), 3);

    for enemy in spawned_first {
        app.world_mut()
            .get_mut::<HealthPool>(enemy)
            .unwrap()
            .set_current(0.0)
            .unwrap();
    }
    app.update();
    app.update();

    let events = drain_dungeon_events(&mut app);
    assert!(events.iter().any(|e| matches!(
        e,
        DungeonRunEvent::EncounterCleared { encounter_id } if encounter_id == "defias_patrol"
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        DungeonRunEvent::EncounterSpawned {
            encounter_id,
            enemy_count: 1
        } if encounter_id == "edwin_vancleef"
    )));

    app.world_mut()
        .get_mut::<HealthPool>(player)
        .unwrap()
        .set_current(0.0)
        .unwrap();
    app.update();

    let events = drain_dungeon_events(&mut app);
    assert!(events.iter().any(|e| matches!(
        e,
        DungeonRunEvent::EncounterReset { encounter_id } if encounter_id == "edwin_vancleef"
    )));

    app.world_mut()
        .get_mut::<HealthPool>(player)
        .unwrap()
        .set_current(1000.0)
        .unwrap();
    app.world_mut().write_message(ResetDungeonEncounterRequest);
    app.update();

    let boss_entities = app
        .world()
        .resource::<ActiveDungeonRun>()
        .spawned_enemies
        .clone();
    assert_eq!(boss_entities.len(), 1);
    for boss in boss_entities {
        app.world_mut()
            .get_mut::<HealthPool>(boss)
            .unwrap()
            .set_current(0.0)
            .unwrap();
    }
    app.update();
    app.update();

    let run = app.world().resource::<ActiveDungeonRun>();
    assert!(run.completed);
    let events = drain_dungeon_events(&mut app);
    assert!(events.iter().any(|e| matches!(
        e,
        DungeonRunEvent::DungeonCompleted {
            difficulty: DungeonDifficulty::Mythic,
            ..
        }
    )));
}
