use std::time::Duration;

use bevy::prelude::*;

use crate::character::CharacterClass;
use crate::combat::{
    AbilityInterruptReason, ActivateAbilityRequest, ActiveAuras, ActiveCast, CancelCastRequest,
    CombatAttributes, CombatResources, EffectTrigger, HealthPool, KnownAbilities,
    PendingCombatEffects,
};
use crate::content::{
    AbilityActivation, AbilityDefinition, AbilityRange, AbilityTargeting, ContentDatabase,
    EffectDefinition, EffectKind, EffectMagnitude, EffectTarget, ResourceCost,
};
use crate::player::CharacterCommand;

use super::{
    base_database, id, metadata, read_completed, read_interrupts, setup_app, spawn_enemy,
    spawn_player,
};

#[test]
fn classic_corruption_cast_completes_spends_mana_and_applies_aura() {
    let database = base_database();
    let corruption_id = id("ability.corruption");
    let corruption_aura_id = id("aura.corruption");

    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(10.0, 0.0, 0.0), 1000.0);
    let warlock = spawn_player(
        &mut app,
        CharacterClass::Warlock,
        Vec3::ZERO,
        Some(enemy),
        400.0,
    );
    app.world_mut()
        .get_mut::<KnownAbilities>(warlock)
        .unwrap()
        .learn(corruption_id.clone());

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warlock, corruption_id));
    app.update();

    assert!(app.world().get::<ActiveCast>(warlock).unwrap().is_casting());
    assert_eq!(
        app.world()
            .get::<CombatResources>(warlock)
            .unwrap()
            .pool(&id("resource.mana"))
            .unwrap()
            .current(),
        400.0
    );
    assert!(app
        .world()
        .get::<ActiveAuras>(enemy)
        .unwrap()
        .get(&corruption_aura_id)
        .is_none());

    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(1));
    app.update();
    assert_eq!(
        app.world()
            .get::<ActiveCast>(warlock)
            .unwrap()
            .remaining_seconds(),
        1.0
    );

    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(1));
    app.update();
    assert!(app.world().get::<ActiveCast>(warlock).is_none());
    assert_eq!(
        app.world()
            .get::<CombatResources>(warlock)
            .unwrap()
            .pool(&id("resource.mana"))
            .unwrap()
            .current(),
        60.0
    );
    assert_eq!(
        app.world()
            .get::<ActiveAuras>(enemy)
            .unwrap()
            .stacks(&corruption_aura_id),
        1
    );
    assert_eq!(read_completed(&mut app).len(), 1);
}

#[test]
fn channeled_ability_spends_up_front_and_ticks_periodically() {
    let mut database = base_database();
    let tick_effect_id = id("effect.drain_tick");
    database
        .register_effect(EffectDefinition {
            metadata: metadata(tick_effect_id.clone(), "Drain Tick"),
            trigger: EffectTrigger::OnPeriodicTick,
            target: EffectTarget::SelectedTarget,
            kind: EffectKind::Damage {
                amount: EffectMagnitude {
                    base: 20.0,
                    scaling: Vec::new(),
                },
                school: id("school.shadow"),
            },
        })
        .unwrap();
    let channel_id = id("ability.drain_life");
    database
        .register_ability(AbilityDefinition {
            metadata: metadata(channel_id.clone(), "Drain Life"),
            activation: AbilityActivation::Channeled {
                duration_seconds: 3.0,
                tick_interval_seconds: 1.0,
            },
            targeting: AbilityTargeting::HostileUnit,
            range: AbilityRange {
                min_range: 0.0,
                max_range: 20.0,
            },
            cooldown_seconds: 10.0,
            costs: vec![ResourceCost {
                resource: id("resource.mana"),
                amount: 100.0,
            }],
            effects: vec![tick_effect_id],
            class_restrictions: Vec::new(),
            prerequisites: Vec::new(),
        })
        .unwrap();

    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(10.0, 0.0, 0.0), 200.0);
    let warlock = spawn_player(
        &mut app,
        CharacterClass::Warlock,
        Vec3::ZERO,
        Some(enemy),
        300.0,
    );
    app.world_mut()
        .get_mut::<KnownAbilities>(warlock)
        .unwrap()
        .learn(channel_id.clone());

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warlock, channel_id));
    app.update();

    assert!(app
        .world()
        .get::<ActiveCast>(warlock)
        .unwrap()
        .is_channeling());
    assert_eq!(
        app.world()
            .get::<CombatResources>(warlock)
            .unwrap()
            .pool(&id("resource.mana"))
            .unwrap()
            .current(),
        200.0
    );

    for expected_health in [180.0, 160.0, 140.0] {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.update();
        assert_eq!(
            app.world().get::<HealthPool>(enemy).unwrap().current(),
            expected_health
        );
    }
    assert!(app.world().get::<ActiveCast>(warlock).is_none());
    assert_eq!(read_completed(&mut app).len(), 1);
}

#[test]
fn movement_and_interrupt_effects_cancel_active_casts() {
    let mut database = base_database();
    let corruption_id = id("ability.corruption");
    let kick_effect_id = id("effect.test_kick");
    database
        .register_effect(EffectDefinition {
            metadata: metadata(kick_effect_id.clone(), "Kick"),
            trigger: EffectTrigger::OnCast,
            target: EffectTarget::SelectedTarget,
            kind: EffectKind::Interrupt,
        })
        .unwrap();
    let kick_id = id("ability.test_kick");
    database
        .register_ability(AbilityDefinition {
            metadata: metadata(kick_id, "Kick"),
            activation: AbilityActivation::Instant,
            targeting: AbilityTargeting::HostileUnit,
            range: AbilityRange {
                min_range: 0.0,
                max_range: 5.0,
            },
            cooldown_seconds: 10.0,
            costs: Vec::new(),
            effects: vec![kick_effect_id.clone()],
            class_restrictions: Vec::new(),
            prerequisites: Vec::new(),
        })
        .unwrap();

    let mut app = setup_app(database);
    let enemy = spawn_enemy(&mut app, Vec3::new(3.0, 0.0, 0.0), 500.0);
    let warlock = spawn_player(
        &mut app,
        CharacterClass::Warlock,
        Vec3::ZERO,
        Some(enemy),
        400.0,
    );
    app.world_mut()
        .get_mut::<KnownAbilities>(warlock)
        .unwrap()
        .learn(corruption_id.clone());

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warlock, corruption_id.clone()));
    app.update();
    assert!(app.world().get::<ActiveCast>(warlock).is_some());

    app.world_mut()
        .get_mut::<CharacterCommand>(warlock)
        .unwrap()
        .movement = Vec2::new(1.0, 0.0);
    app.update();
    assert!(app.world().get::<ActiveCast>(warlock).is_none());
    let interrupts = read_interrupts(&mut app);
    assert_eq!(interrupts.len(), 1);
    assert_eq!(interrupts[0].reason, AbilityInterruptReason::Movement);

    app.world_mut()
        .get_mut::<CharacterCommand>(warlock)
        .unwrap()
        .movement = Vec2::ZERO;
    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warlock, corruption_id.clone()));
    app.update();
    assert!(app.world().get::<ActiveCast>(warlock).is_some());

    {
        let database = app.world().resource::<ContentDatabase>().clone();
        app.world_mut()
            .resource_mut::<PendingCombatEffects>()
            .resolve_and_enqueue_from_database(
                &database,
                &kick_effect_id,
                Some(enemy),
                crate::combat::EffectTargetSelection::Selected(warlock),
                &CombatAttributes::default(),
            )
            .unwrap();
    }
    app.update();

    assert!(app.world().get::<ActiveCast>(warlock).is_none());
    let interrupts = read_interrupts(&mut app);
    assert_eq!(interrupts.len(), 1);
    assert_eq!(
        interrupts[0].reason,
        AbilityInterruptReason::EffectInterrupt
    );

    app.world_mut()
        .write_message(ActivateAbilityRequest::new(warlock, corruption_id));
    app.update();
    app.world_mut()
        .write_message(CancelCastRequest { caster: warlock });
    app.update();
    assert!(app.world().get::<ActiveCast>(warlock).is_none());
    let interrupts = read_interrupts(&mut app);
    assert_eq!(interrupts.len(), 1);
    assert_eq!(interrupts[0].reason, AbilityInterruptReason::Cancelled);
}
