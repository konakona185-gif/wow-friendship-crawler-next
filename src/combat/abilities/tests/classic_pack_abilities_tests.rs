use std::time::Duration;

use bevy::prelude::*;

use crate::character::CharacterClass;
use crate::combat::{
    AbilityActivationFailure, AbilityActivationStage, AbilityInterruptReason,
    ActivateAbilityRequest, ActiveAuras, ActiveCast, CombatResources, HealthPool, KnownAbilities,
};

use super::{
    base_database, id, read_interrupts, read_outcomes, setup_app, spawn_enemy, spawn_player,
    spawn_player_with_resource,
};

#[test]
fn classic_warrior_abilities_spend_rage_enforce_prerequisites_and_apply_sunder() {
    let database = base_database();
    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(3.0, 0.0, 0.0), 2000.0);
    let warrior = spawn_player_with_resource(
        &mut app,
        CharacterClass::Warrior,
        Vec3::ZERO,
        Some(enemy),
        "resource.rage",
        80.0,
        100.0,
    );

    let heroic_strike = id("ability.heroic_strike");
    let sunder_armor = id("ability.sunder_armor");
    let mortal_strike = id("ability.mortal_strike");

    app.world_mut()
        .get_mut::<KnownAbilities>(warrior)
        .unwrap()
        .learn(mortal_strike.clone());

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warrior, mortal_strike.clone()));
    app.update();
    assert_eq!(
        read_outcomes(&mut app)[0].result,
        Err(AbilityActivationFailure::MissingPrerequisite(
            heroic_strike.clone()
        ))
    );

    {
        let mut known = app.world_mut().get_mut::<KnownAbilities>(warrior).unwrap();
        known.learn(heroic_strike.clone());
        known.learn(sunder_armor.clone());
    }

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warrior, heroic_strike));
    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warrior, sunder_armor));
    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warrior, mortal_strike));
    app.update();

    let outcomes = read_outcomes(&mut app);
    assert!(outcomes
        .iter()
        .all(|o| o.result == Ok(AbilityActivationStage::ExecutedInstant)));
    assert_eq!(
        app.world()
            .get::<CombatResources>(warrior)
            .unwrap()
            .pool(&id("resource.rage"))
            .unwrap()
            .current(),
        20.0
    );
    assert_eq!(
        app.world()
            .get::<ActiveAuras>(enemy)
            .unwrap()
            .stacks(&id("aura.sunder_armor")),
        1
    );
    assert!(app.world().get::<HealthPool>(enemy).unwrap().current() < 2000.0);
}

#[test]
fn classic_rogue_relentless_strikes_and_kick_work_together() {
    let database = base_database();
    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(2.0, 0.0, 0.0), 1000.0);

    let rogue = spawn_player_with_resource(
        &mut app,
        CharacterClass::Rogue,
        Vec3::ZERO,
        Some(enemy),
        "resource.energy",
        60.0,
        100.0,
    );

    let sinister_strike = id("ability.sinister_strike");
    let relentless_strikes = id("ability.relentless_strikes");
    let kick = id("ability.kick");

    {
        let mut known = app.world_mut().get_mut::<KnownAbilities>(rogue).unwrap();
        known.learn(sinister_strike.clone());
        known.learn(relentless_strikes);
        known.learn(kick.clone());
    }

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(rogue, sinister_strike));
    app.update();
    app.update();

    assert_eq!(
        app.world()
            .get::<CombatResources>(rogue)
            .unwrap()
            .pool(&id("resource.energy"))
            .unwrap()
            .current(),
        40.0
    );

    // Il cast nemico viene creato solo ora: deve essere valido e avere
    // il Rogue come bersaglio, altrimenti il sistema lo annulla prima di Kick.
    app.world_mut().entity_mut(enemy).insert(
        ActiveCast::new_cast(
            id("ability.fireball"),
            Some(rogue),
            None,
            3.0,
            Some(Vec3::new(2.0, 0.0, 0.0)),
        )
        .unwrap(),
    );

    assert!(app.world().get::<ActiveCast>(enemy).is_some());

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(rogue, kick).with_target(enemy));
    app.update();

    let outcomes = read_outcomes(&mut app);
    assert_eq!(
        outcomes.last().unwrap().result,
        Ok(AbilityActivationStage::ExecutedInstant)
    );
    assert!(app.world().get::<ActiveCast>(enemy).is_none());

    let interrupts = read_interrupts(&mut app);
    assert_eq!(interrupts.len(), 1);
    assert_eq!(interrupts[0].caster, enemy);
    assert_eq!(
        interrupts[0].reason,
        AbilityInterruptReason::EffectInterrupt
    );
}

#[test]
fn classic_priest_mind_flay_and_renew_work_with_classic_pack() {
    let database = base_database();
    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(10.0, 0.0, 0.0), 1000.0);
    let ally = spawn_player(
        &mut app,
        CharacterClass::Warrior,
        Vec3::new(5.0, 0.0, 0.0),
        None,
        0.0,
    );
    app.world_mut()
        .get_mut::<HealthPool>(ally)
        .unwrap()
        .apply_damage(1000.0)
        .unwrap();

    let priest = spawn_player(
        &mut app,
        CharacterClass::Priest,
        Vec3::ZERO,
        Some(enemy),
        1000.0,
    );
    {
        let mut known = app.world_mut().get_mut::<KnownAbilities>(priest).unwrap();
        known.learn(id("ability.renew"));
        known.learn(id("ability.mind_flay"));
    }

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(priest, id("ability.renew")).with_target(ally));
    app.update();

    assert_eq!(
        app.world()
            .get::<ActiveAuras>(ally)
            .unwrap()
            .stacks(&id("aura.renew")),
        1
    );

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(priest, id("ability.mind_flay")));
    app.update();

    assert!(app
        .world()
        .get::<ActiveCast>(priest)
        .unwrap()
        .is_channeling());

    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(3));
    app.update();

    // Il tick di Renew viene trasformato in effetto pendente dal dispatcher
    // alla fine dell'aggiornamento precedente. Ora lo eseguiamo.
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::ZERO);
    app.update();

    assert!(app.world().get::<ActiveCast>(priest).is_none());
    assert!(app.world().get::<HealthPool>(enemy).unwrap().current() < 1000.0);
    assert!(app.world().get::<HealthPool>(ally).unwrap().current() > 1000.0);
}

#[test]
fn classic_mage_hunter_and_paladin_abilities_respect_aoe_and_range() {
    let database = base_database();
    let mut app = setup_app(database);
    let near_enemy = spawn_enemy(&mut app, Vec3::new(4.0, 0.0, 0.0), 1000.0);
    let far_enemy = spawn_enemy(&mut app, Vec3::new(20.0, 0.0, 0.0), 1000.0);

    let paladin = spawn_player(
        &mut app,
        CharacterClass::Paladin,
        Vec3::ZERO,
        Some(near_enemy),
        1000.0,
    );
    let hunter = spawn_player(
        &mut app,
        CharacterClass::Hunter,
        Vec3::ZERO,
        Some(near_enemy),
        1000.0,
    );

    app.world_mut()
        .get_mut::<KnownAbilities>(paladin)
        .unwrap()
        .learn(id("ability.consecration"));
    app.world_mut()
        .get_mut::<KnownAbilities>(hunter)
        .unwrap()
        .learn(id("ability.arcane_shot"));

    app.world_mut().write_message(ActivateAbilityRequest::new(
        paladin,
        id("ability.consecration"),
    ));
    app.world_mut().write_message(ActivateAbilityRequest::new(
        hunter,
        id("ability.arcane_shot"),
    ));
    app.world_mut().write_message(
        ActivateAbilityRequest::new(hunter, id("ability.arcane_shot")).with_target(far_enemy),
    );
    app.update();

    let outcomes = read_outcomes(&mut app);
    assert_eq!(outcomes.len(), 3);
    assert_eq!(
        outcomes[0].result,
        Ok(AbilityActivationStage::ExecutedInstant)
    );
    assert_eq!(
        outcomes[1].result,
        Err(AbilityActivationFailure::OutOfRange)
    );
    assert_eq!(
        outcomes[2].result,
        Ok(AbilityActivationStage::ExecutedInstant)
    );
    assert!(app.world().get::<HealthPool>(near_enemy).unwrap().current() < 1000.0);
    assert!(app.world().get::<HealthPool>(far_enemy).unwrap().current() < 1000.0);
}
