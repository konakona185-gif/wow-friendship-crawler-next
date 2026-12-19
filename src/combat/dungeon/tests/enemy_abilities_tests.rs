use bevy::prelude::*;

use super::*;
use crate::combat::dungeon::spawn_enemy_from_archetype;
use crate::combat::{ActiveCast, EnemyAi, EnemyCombatProfile, HealthPool};
use crate::content::DungeonDifficulty;

#[test]
fn hostile_melee_archetype_uses_ability_and_scales_by_difficulty() {
    let database = classic_database();
    let mut app = setup_app(database);
    let player = spawn_player(&mut app, Vec3::ZERO, 1000.0);

    let cutpurse = {
        let db = app.world().resource::<ContentDatabase>().clone();
        let mut commands = app.world_mut().commands();
        let entity = spawn_enemy_from_archetype(
            &mut commands,
            &db,
            &id("archetype.defias_cutpurse"),
            Vec3::new(2.0, 0.0, 0.0),
            DungeonDifficulty::Heroic,
            None,
        )
        .unwrap();
        entity
    };

    // Il primo aggiornamento permette al nemico di acquisire il giocatore
    // e inizializzare il proprio timer di attacco.
    app.update();

    // Il Cutpurse attacca ogni 1,8 secondi.
    advance_and_update(&mut app, 1.8);

    let hp_before = app.world().get::<HealthPool>(player).unwrap().current();
    assert!(hp_before < 1000.0);

    let profile = app.world().get::<EnemyCombatProfile>(cutpurse).unwrap();
    assert!((profile.damage_multiplier - 1.35).abs() < 0.001);

    let enemy_hp = app.world().get::<HealthPool>(cutpurse).unwrap().maximum();
    assert!((enemy_hp - 320.0 * 1.6).abs() < 0.1);
}

#[test]
fn hostile_caster_starts_cast_and_deals_damage_when_completed() {
    let database = classic_database();
    let mut app = setup_app(database);
    let player = spawn_player(&mut app, Vec3::ZERO, 1000.0);

    let pillager = {
        let db = app.world().resource::<ContentDatabase>().clone();
        let mut commands = app.world_mut().commands();
        spawn_enemy_from_archetype(
            &mut commands,
            &db,
            &id("archetype.defias_pillager"),
            Vec3::new(15.0, 0.0, 0.0),
            DungeonDifficulty::Normal,
            None,
        )
        .unwrap()
    };

    // Primo aggiornamento: il Pillager acquisisce il giocatore.
    advance_and_update(&mut app, 0.1);

    // Secondo aggiornamento: l'IA vede il bersaglio e avvia Fireball.
    advance_and_update(&mut app, 0.1);

    assert!(app.world().get::<ActiveCast>(pillager).is_some());

    // Fireball richiede 1,5 secondi per completare il lancio.
    advance_and_update(&mut app, 1.6);
    app.update();

    let player_hp = app.world().get::<HealthPool>(player).unwrap().current();
    assert!(player_hp < 1000.0);
}

#[test]
fn healer_archetype_heals_injured_ally_enemy() {
    let database = classic_database();
    let mut app = setup_app(database);
    let _player = spawn_player(&mut app, Vec3::new(0.0, 0.0, 0.0), 1000.0);

    let (taskmaster, injured_ally) = {
        let db = app.world().resource::<ContentDatabase>().clone();
        let mut commands = app.world_mut().commands();

        let taskmaster = spawn_enemy_from_archetype(
            &mut commands,
            &db,
            &id("archetype.defias_taskmaster"),
            Vec3::new(8.0, 0.0, 0.0),
            DungeonDifficulty::Normal,
            None,
        )
        .unwrap();

        let injured = spawn_enemy_from_archetype(
            &mut commands,
            &db,
            &id("archetype.defias_cutpurse"),
            Vec3::new(6.0, 0.0, 0.0),
            DungeonDifficulty::Normal,
            None,
        )
        .unwrap();

        (taskmaster, injured)
    };

    app.update();

    app.world_mut()
        .get_mut::<HealthPool>(injured_ally)
        .unwrap()
        .apply_damage(160.0)
        .unwrap();

    if let Some(mut ai) = app.world_mut().get_mut::<EnemyAi>(taskmaster) {
        ai.returning_home = false;
    }

    advance_and_update(&mut app, 0.1);
    assert!(app.world().get::<ActiveCast>(taskmaster).is_some());

    advance_and_update(&mut app, 1.6);
    app.update();

    let healed_hp = app
        .world()
        .get::<HealthPool>(injured_ally)
        .unwrap()
        .current();

    assert!(healed_hp > 160.0);
}
