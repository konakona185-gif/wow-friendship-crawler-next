use std::time::Duration;

use bevy::prelude::*;

use crate::character::CharacterClass;
use crate::combat::{
    class_content_id, AbilityActivationFailure, AbilityActivationStage, AbilityCooldowns,
    ActivateAbilityRequest, CombatResources, CombatStats, HealthPool, KnownAbilities,
};
use crate::content::{AbilityActivation, AbilityRange, AbilityTargeting, ResourceCost};

use super::{
    base_database, id, read_completed, read_outcomes, register_damage_ability, setup_app,
    spawn_enemy, spawn_player,
};

#[test]
fn instant_ability_spends_mana_starts_cooldown_and_applies_damage() {
    let mut database = base_database();
    let ability_id = register_damage_ability(
        &mut database,
        "ability.fire_blast",
        "effect.fire_blast",
        AbilityActivation::Instant,
        AbilityTargeting::HostileUnit,
        AbilityRange {
            min_range: 0.0,
            max_range: 20.0,
        },
        8.0,
        vec![ResourceCost {
            resource: id("resource.mana"),
            amount: 40.0,
        }],
        vec![class_content_id(CharacterClass::Mage)],
        Vec::new(),
    );

    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(10.0, 0.0, 0.0), 100.0);
    let player = spawn_player(
        &mut app,
        CharacterClass::Mage,
        Vec3::ZERO,
        Some(enemy),
        200.0,
    );
    app.world_mut()
        .get_mut::<KnownAbilities>(player)
        .unwrap()
        .learn(ability_id.clone());

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(player, ability_id.clone()));
    app.update();

    assert_eq!(
        app.world().get::<HealthPool>(enemy).unwrap().current(),
        75.0
    );
    assert_eq!(
        app.world()
            .get::<CombatResources>(player)
            .unwrap()
            .pool(&id("resource.mana"))
            .unwrap()
            .current(),
        160.0
    );
    assert_eq!(
        app.world().get::<CombatStats>(player).unwrap().resource,
        160.0
    );
    assert_eq!(
        app.world()
            .get::<AbilityCooldowns>(player)
            .unwrap()
            .remaining(&ability_id),
        8.0
    );

    let outcomes = read_outcomes(&mut app);
    assert_eq!(outcomes.len(), 1);
    assert_eq!(
        outcomes[0].result,
        Ok(AbilityActivationStage::ExecutedInstant)
    );
    assert_eq!(read_completed(&mut app).len(), 1);

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(player, ability_id.clone()));
    app.update();
    let outcomes = read_outcomes(&mut app);
    assert_eq!(
        outcomes[0].result,
        Err(AbilityActivationFailure::OnCooldown)
    );

    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(8));
    app.update();
    assert!(!app
        .world()
        .get::<AbilityCooldowns>(player)
        .unwrap()
        .is_on_cooldown(&ability_id));
}

#[test]
fn class_restrictions_prerequisites_and_learned_state_are_enforced() {
    let mut database = base_database();
    let base_ability = register_damage_ability(
        &mut database,
        "ability.base_strike",
        "effect.base_strike",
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
    let advanced_ability = register_damage_ability(
        &mut database,
        "ability.test_mortal_strike",
        "effect.test_mortal_strike",
        AbilityActivation::Instant,
        AbilityTargeting::HostileUnit,
        AbilityRange {
            min_range: 0.0,
            max_range: 5.0,
        },
        0.0,
        Vec::new(),
        vec![class_content_id(CharacterClass::Warrior)],
        vec![base_ability.clone()],
    );

    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(2.0, 0.0, 0.0), 100.0);
    let mage = spawn_player(
        &mut app,
        CharacterClass::Mage,
        Vec3::ZERO,
        Some(enemy),
        100.0,
    );
    let warrior = spawn_player(
        &mut app,
        CharacterClass::Warrior,
        Vec3::ZERO,
        Some(enemy),
        100.0,
    );

    app.world_mut()
        .get_mut::<KnownAbilities>(mage)
        .unwrap()
        .learn(base_ability.clone());
    app.world_mut()
        .get_mut::<KnownAbilities>(warrior)
        .unwrap()
        .learn(advanced_ability.clone());

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(mage, base_ability.clone()));
    app.world_mut().write_message(ActivateAbilityRequest::new(
        warrior,
        advanced_ability.clone(),
    ));
    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warrior, base_ability.clone()));
    app.update();

    let outcomes = read_outcomes(&mut app);
    assert_eq!(outcomes.len(), 3);
    assert_eq!(
        outcomes[0].result,
        Err(AbilityActivationFailure::ClassRestricted)
    );
    assert_eq!(
        outcomes[1].result,
        Err(AbilityActivationFailure::MissingPrerequisite(
            base_ability.clone()
        ))
    );
    assert_eq!(
        outcomes[2].result,
        Err(AbilityActivationFailure::NotLearned)
    );

    app.world_mut()
        .get_mut::<KnownAbilities>(warrior)
        .unwrap()
        .learn(base_ability);
    app.world_mut().write_message(ActivateAbilityRequest::new(
        warrior,
        advanced_ability,
    ));
    app.update();

    let outcomes = read_outcomes(&mut app);
    assert_eq!(
        outcomes[0].result,
        Ok(AbilityActivationStage::ExecutedInstant)
    );
    assert_eq!(
        app.world().get::<HealthPool>(enemy).unwrap().current(),
        75.0
    );
}

#[test]
fn target_faction_range_and_ground_location_validation_work() {
    let mut database = base_database();
    let charge_like = register_damage_ability(
        &mut database,
        "ability.ranged_shot",
        "effect.ranged_shot",
        AbilityActivation::Instant,
        AbilityTargeting::HostileUnit,
        AbilityRange {
            min_range: 8.0,
            max_range: 30.0,
        },
        0.0,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    let ground_aoe = register_damage_ability(
        &mut database,
        "ability.blizzard",
        "effect.blizzard",
        AbilityActivation::Instant,
        AbilityTargeting::GroundLocation,
        AbilityRange {
            min_range: 0.0,
            max_range: 30.0,
        },
        0.0,
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );

    let mut app = setup_app(database);
    let too_close_enemy = spawn_enemy(&mut app, Vec3::new(3.0, 0.0, 0.0), 100.0);
    let valid_enemy = spawn_enemy(&mut app, Vec3::new(15.0, 0.0, 0.0), 100.0);
    let ally = spawn_player(
        &mut app,
        CharacterClass::Priest,
        Vec3::new(12.0, 0.0, 0.0),
        None,
        100.0,
    );
    let caster = spawn_player(
        &mut app,
        CharacterClass::Hunter,
        Vec3::ZERO,
        Some(too_close_enemy),
        100.0,
    );

    {
        let mut known = app.world_mut().get_mut::<KnownAbilities>(caster).unwrap();
        known.learn(charge_like.clone());
        known.learn(ground_aoe.clone());
    }

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(caster, charge_like.clone()));
    app.world_mut()
        .write_message(ActivateAbilityRequest::new(caster, charge_like).with_target(ally));
    app.world_mut().write_message(
        ActivateAbilityRequest::new(caster, ground_aoe)
            .with_location(Vec3::new(14.0, 0.0, 0.0)),
    );
    app.update();

    let outcomes = read_outcomes(&mut app);
    assert_eq!(outcomes.len(), 3);
    assert_eq!(
        outcomes[0].result,
        Err(AbilityActivationFailure::OutOfRange)
    );
    assert_eq!(
        outcomes[1].result,
        Err(AbilityActivationFailure::InvalidTarget)
    );
    assert_eq!(
        outcomes[2].result,
        Ok(AbilityActivationStage::ExecutedInstant)
    );
    assert_eq!(
        app.world()
            .get::<HealthPool>(valid_enemy)
            .unwrap()
            .current(),
        75.0
    );
    assert_eq!(
        app.world()
            .get::<HealthPool>(too_close_enemy)
            .unwrap()
            .current(),
        100.0
    );
}
