use crate::character::CharacterClass;
use crate::combat::{
    class_content_id, talent_point_budget_for_level, AllocateTalentPointRequest,
    CombatEffectSubscriptions, CombatLevel, DeallocateTalentPointRequest, KnownAbilities,
    ResetTalentsRequest, TalentAllocation, TalentAllocationError,
};

use super::{classic_database, id, read_talent_outcomes, setup_app, spawn_character};

#[test]
fn talent_allocation_enforces_class_tier_points_and_prerequisites() {
    let database = classic_database();
    let mut alloc = TalentAllocation::default();

    assert_eq!(
        alloc.allocate_point(
            &id("talent.improved_fireball"),
            &database,
            Some(CharacterClass::Warrior),
            Some(60),
        ),
        Err(TalentAllocationError::ClassMismatch {
            talent: id("talent.improved_fireball"),
            expected_class: class_content_id(CharacterClass::Warrior),
        })
    );

    assert_eq!(
        alloc.allocate_point(
            &id("talent.improved_rend"),
            &database,
            Some(CharacterClass::Warrior),
            Some(60),
        ),
        Err(TalentAllocationError::InsufficientTreePoints {
            tree: id("tree.warrior_arms"),
            required: 5,
            current: 0,
        })
    );

    for _ in 0..5 {
        alloc
            .allocate_point(
                &id("talent.deflection"),
                &database,
                Some(CharacterClass::Warrior),
                Some(60),
            )
            .unwrap();
    }

    assert_eq!(
        alloc.allocate_point(
            &id("talent.improved_rend"),
            &database,
            Some(CharacterClass::Warrior),
            Some(60),
        ),
        Err(TalentAllocationError::MissingPrerequisite {
            talent: id("talent.improved_rend"),
            required_talent: id("talent.improved_heroic_strike"),
            required_rank: 5,
        })
    );

    for _ in 0..5 {
        alloc
            .allocate_point(
                &id("talent.improved_heroic_strike"),
                &database,
                Some(CharacterClass::Warrior),
                Some(60),
            )
            .unwrap();
    }

    assert_eq!(
        alloc.allocate_point(
            &id("talent.improved_rend"),
            &database,
            Some(CharacterClass::Warrior),
            Some(60),
        ),
        Ok(1)
    );

    assert!(matches!(
        alloc.deallocate_point(&id("talent.improved_heroic_strike"), &database),
        Err(TalentAllocationError::DependencyBlocked { .. })
    ));

    alloc
        .deallocate_point(&id("talent.improved_rend"), &database)
        .unwrap();
    assert_eq!(
        alloc.deallocate_point(&id("talent.improved_heroic_strike"), &database),
        Ok(4)
    );
}

#[test]
fn talent_point_budget_scales_with_level_and_blocks_overspending() {
    assert_eq!(talent_point_budget_for_level(9), 0);
    assert_eq!(talent_point_budget_for_level(10), 1);
    assert_eq!(talent_point_budget_for_level(60), 51);

    let database = classic_database();
    let mut app = setup_app(database);
    let mage = spawn_character(&mut app, CharacterClass::Mage, "resource.mana", 1000.0);
    *app.world_mut().get_mut::<CombatLevel>(mage).unwrap() = CombatLevel::new(11).unwrap();

    for _ in 0..3 {
        app.world_mut().write_message(AllocateTalentPointRequest {
            entity: mage,
            talent: id("talent.improved_fireball"),
        });
    }
    app.update();

    let outcomes = read_talent_outcomes(&mut app);
    assert_eq!(outcomes.len(), 3);
    assert_eq!(outcomes[0].result, Ok(1));
    assert_eq!(outcomes[1].result, Ok(2));
    assert_eq!(
        outcomes[2].result,
        Err(TalentAllocationError::InsufficientTalentPoints {
            required: 1,
            available: 0,
        })
    );
}

#[test]
fn syncing_talents_replaces_rank_effects_and_preserves_manual_abilities_and_subs() {
    let database = classic_database();
    let mut app = setup_app(database);
    let warlock = spawn_character(&mut app, CharacterClass::Warlock, "resource.mana", 1000.0);

    let manual_ability = id("ability.shadow_bolt");
    let manual_effect = id("effect.manual_custom");
    app.world_mut()
        .get_mut::<KnownAbilities>(warlock)
        .unwrap()
        .learn(manual_ability.clone());
    let mut subs = CombatEffectSubscriptions::default();
    subs.subscribe(manual_effect.clone());
    app.world_mut().entity_mut(warlock).insert(subs);

    app.world_mut().write_message(AllocateTalentPointRequest {
        entity: warlock,
        talent: id("talent.suppression"),
    });
    app.update();

    let subs = app
        .world()
        .get::<CombatEffectSubscriptions>(warlock)
        .unwrap();
    assert!(subs.contains(&id("effect.talent_t0_s0_r1")));
    assert!(subs.contains(&manual_effect));

    app.world_mut().write_message(AllocateTalentPointRequest {
        entity: warlock,
        talent: id("talent.suppression"),
    });
    app.update();

    let subs = app
        .world()
        .get::<CombatEffectSubscriptions>(warlock)
        .unwrap();
    assert!(!subs.contains(&id("effect.talent_t0_s0_r1")));
    assert!(subs.contains(&id("effect.talent_t0_s0_r2")));
    assert!(subs.contains(&manual_effect));

    app.world_mut().write_message(DeallocateTalentPointRequest {
        entity: warlock,
        talent: id("talent.suppression"),
    });
    app.update();
    let subs = app
        .world()
        .get::<CombatEffectSubscriptions>(warlock)
        .unwrap();
    assert!(subs.contains(&id("effect.talent_t0_s0_r1")));
    assert!(!subs.contains(&id("effect.talent_t0_s0_r2")));

    app.world_mut()
        .write_message(ResetTalentsRequest { entity: warlock });
    app.update();
    let subs = app
        .world()
        .get::<CombatEffectSubscriptions>(warlock)
        .unwrap();
    assert!(!subs.contains(&id("effect.talent_t0_s0_r1")));
    assert!(subs.contains(&manual_effect));
    assert!(app
        .world()
        .get::<KnownAbilities>(warlock)
        .unwrap()
        .contains(&manual_ability));
}
