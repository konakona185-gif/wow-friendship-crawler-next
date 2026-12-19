use bevy::prelude::*;

use crate::character::CharacterClass;
use crate::combat::{
    class_content_id, AbilityActivationFailure, AbilitySlots, ActivateAbilityRequest,
    CombatEffectSubscriptions, CombatResources, EffectTrigger, HealthPool, KnownAbilities,
};
use crate::content::{
    AbilityActivation, AbilityDefinition, AbilityRange, AbilityTargeting, EffectDefinition,
    EffectKind, EffectMagnitude, EffectTarget,
};
use crate::player::CharacterCommand;

use super::{
    base_database, id, metadata, read_outcomes, register_damage_ability, setup_app, spawn_enemy,
    spawn_player,
};

#[test]
fn passive_abilities_auto_subscribe_reactive_effects_and_clean_up_when_forgotten() {
    let mut database = base_database();
    let active_strike = register_damage_ability(
        &mut database,
        "ability.test_sinister_strike",
        "effect.test_sinister_strike",
        AbilityActivation::Instant,
        AbilityTargeting::HostileUnit,
        AbilityRange {
            min_range: 0.0,
            max_range: 5.0,
        },
        0.0,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );

    let passive_effect_id = id("effect.test_relentless_strikes");
    database
        .register_effect(EffectDefinition {
            metadata: metadata(passive_effect_id.clone(), "Relentless Strikes"),
            trigger: EffectTrigger::OnCast,
            target: EffectTarget::Caster,
            kind: EffectKind::GainResource {
                resource: id("resource.mana"),
                amount: EffectMagnitude {
                    base: 15.0,
                    scaling: Vec::new(),
                },
            },
        })
        .unwrap();

    let passive_ability_id = id("ability.relentless_strikes_passive");
    database
        .register_ability(AbilityDefinition {
            metadata: metadata(passive_ability_id.clone(), "Relentless Strikes Passive"),
            activation: AbilityActivation::Passive,
            targeting: AbilityTargeting::None,
            range: AbilityRange {
                min_range: 0.0,
                max_range: 0.0,
            },
            cooldown_seconds: 0.0,
            costs: Vec::new(),
            effects: vec![passive_effect_id.clone()],
            class_restrictions: Vec::new(),
            prerequisites: Vec::new(),
        })
        .unwrap();

    let manual_effect_id = id("effect.manual_sub");
    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(2.0, 0.0, 0.0), 200.0);
    let player = spawn_player(
        &mut app,
        CharacterClass::Rogue,
        Vec3::ZERO,
        Some(enemy),
        100.0,
    );

    let mut manual_subs = CombatEffectSubscriptions::default();
    manual_subs.subscribe(manual_effect_id.clone());
    app.world_mut().entity_mut(player).insert(manual_subs);

    {
        let mut known = app.world_mut().get_mut::<KnownAbilities>(player).unwrap();
        known.learn(active_strike.clone());
        known.learn(passive_ability_id.clone());
    }

    app.world_mut().write_message(ActivateAbilityRequest::new(
        player,
        passive_ability_id.clone(),
    ));
    app.update();

    let subs = app
        .world()
        .get::<CombatEffectSubscriptions>(player)
        .unwrap();
    assert!(subs.contains(&passive_effect_id));
    assert!(subs.contains(&manual_effect_id));
    assert_eq!(
        read_outcomes(&mut app)[0].result,
        Err(AbilityActivationFailure::PassiveAbility)
    );

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(player, active_strike));
    app.update();
    app.update();

    assert_eq!(
        app.world()
            .get::<CombatResources>(player)
            .unwrap()
            .pool(&id("resource.mana"))
            .unwrap()
            .current(),
        115.0
    );

    app.world_mut()
        .get_mut::<KnownAbilities>(player)
        .unwrap()
        .forget(&passive_ability_id);
    app.update();

    let subs = app
        .world()
        .get::<CombatEffectSubscriptions>(player)
        .unwrap();
    assert!(!subs.contains(&passive_effect_id));
    assert!(subs.contains(&manual_effect_id));
}

#[test]
fn player_ability_slot_1_dispatches_bound_ability_instead_of_legacy_attack() {
    let mut database = base_database();
    let ability_id = register_damage_ability(
        &mut database,
        "ability.test_heroic_strike",
        "effect.test_heroic_strike",
        AbilityActivation::Instant,
        AbilityTargeting::HostileUnit,
        AbilityRange {
            min_range: 0.0,
            max_range: 5.0,
        },
        0.0,
        Vec::new(),
        vec![class_content_id(CharacterClass::Warrior)],
        Vec::new(),
    );

    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(2.0, 0.0, 0.0), 100.0);
    let player = spawn_player(
        &mut app,
        CharacterClass::Warrior,
        Vec3::ZERO,
        Some(enemy),
        0.0,
    );
    app.world_mut()
        .get_mut::<KnownAbilities>(player)
        .unwrap()
        .learn(ability_id.clone());

    let mut slots = AbilitySlots::default();
    slots.bind(1, ability_id);
    app.world_mut().entity_mut(player).insert(slots);

    app.world_mut()
        .get_mut::<CharacterCommand>(player)
        .unwrap()
        .ability_1 = true;
    app.update();

    assert_eq!(
        app.world().get::<HealthPool>(enemy).unwrap().current(),
        75.0
    );
    assert!(
        !app.world()
            .get::<CharacterCommand>(player)
            .unwrap()
            .ability_1
    );
}

#[test]
fn on_kill_reactive_passive_triggers_when_enemy_is_defeated() {
    let mut database = base_database();
    let lethal_ability = register_damage_ability(
        &mut database,
        "ability.execute",
        "effect.execute",
        AbilityActivation::Instant,
        AbilityTargeting::HostileUnit,
        AbilityRange {
            min_range: 0.0,
            max_range: 5.0,
        },
        0.0,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );

    let kill_reward_effect = id("effect.victory_rush_heal");
    database
        .register_effect(EffectDefinition {
            metadata: metadata(kill_reward_effect.clone(), "Victory Heal"),
            trigger: EffectTrigger::OnKill,
            target: EffectTarget::Caster,
            kind: EffectKind::Heal {
                amount: EffectMagnitude {
                    base: 30.0,
                    scaling: Vec::new(),
                },
            },
        })
        .unwrap();
    let kill_passive = id("ability.victory_rush_passive");
    database
        .register_ability(AbilityDefinition {
            metadata: metadata(kill_passive.clone(), "Victory Passive"),
            activation: AbilityActivation::Passive,
            targeting: AbilityTargeting::None,
            range: AbilityRange {
                min_range: 0.0,
                max_range: 0.0,
            },
            cooldown_seconds: 0.0,
            costs: Vec::new(),
            effects: vec![kill_reward_effect],
            class_restrictions: Vec::new(),
            prerequisites: Vec::new(),
        })
        .unwrap();

    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(2.0, 0.0, 0.0), 20.0);
    let player = spawn_player(
        &mut app,
        CharacterClass::Warrior,
        Vec3::ZERO,
        Some(enemy),
        0.0,
    );
    app.world_mut()
        .get_mut::<HealthPool>(player)
        .unwrap()
        .apply_damage(50.0)
        .unwrap();
    {
        let mut known = app.world_mut().get_mut::<KnownAbilities>(player).unwrap();
        known.learn(lethal_ability.clone());
        known.learn(kill_passive);
    }

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(player, lethal_ability));
    app.update();
    app.update();
    app.update();

    assert!(app.world().get_entity(enemy).is_err());
    assert_eq!(
        app.world().get::<HealthPool>(player).unwrap().current(),
        80.0
    );
}
