use crate::character::CharacterClass;
use crate::combat::{
    ActivateAbilityRequest, CombatEffectSubscriptions, CombatResources, KnownAbilities,
    ResetTalentsRequest, TalentAllocation, CLASSIC_LEVEL_60_TALENT_POINTS,
};
use crate::content::{
    ContentId, ContentMetadata, EffectDefinition, EffectKind, EffectMagnitude, EffectTarget,
    EffectTrigger, TalentDefinition, TalentPosition, TalentRankDefinition, TalentTreeDefinition,
};
use bevy::prelude::*;

use super::{classic_database, id, setup_app, spawn_character};

#[test]
fn classic_level_60_warrior_build_unlocks_mortal_strike_and_triggers_capstone_rage() {
    let database = classic_database();
    let mut app = setup_app(database.clone());
    let warrior = spawn_character(&mut app, CharacterClass::Warrior, "resource.rage", 50.0);

    let enemy = app
        .world_mut()
        .spawn((
            crate::combat::Enemy,
            crate::combat::EnemyAi::default(),
            crate::combat::CombatLevel::new(60).unwrap(),
            crate::combat::CombatAttributes::default(),
            crate::combat::CombatStats {
                current_health: 2000.0,
                max_health: 2000.0,
                resource: 0.0,
            },
            crate::combat::HealthPool::new(2000.0, 2000.0).unwrap(),
            Transform::from_xyz(2.0, 0.0, 0.0),
        ))
        .id();
    app.world_mut()
        .entity_mut(warrior)
        .insert(crate::combat::Target {
            entity: Some(enemy),
        });

    app.world_mut()
        .get_mut::<KnownAbilities>(warrior)
        .unwrap()
        .learn(id("ability.heroic_strike"));

    let build = [
        (id("talent.improved_heroic_strike"), 5),
        (id("talent.deflection"), 5),
        (id("talent.improved_rend"), 5),
        (id("talent.impale"), 5),
        (id("talent.two_handed_weapon_specialization"), 5),
        (id("talent.axe_specialization"), 5),
        (id("talent.mortal_strike"), 1),
        (id("talent.booming_voice"), 5),
        (id("talent.cruelty"), 5),
        (id("talent.unbridled_wrath"), 5),
        (id("talent.enrage"), 5),
    ];

    {
        let mut alloc = app
            .world_mut()
            .get_mut::<TalentAllocation>(warrior)
            .unwrap();
        alloc
            .apply_build(&build, &database, Some(CharacterClass::Warrior), Some(60))
            .unwrap();
        assert_eq!(
            alloc.total_points_spent(&database),
            CLASSIC_LEVEL_60_TALENT_POINTS
        );
        assert_eq!(alloc.remaining_points(&database, Some(60)), 0);
    }

    app.update();

    assert!(app
        .world()
        .get::<KnownAbilities>(warrior)
        .unwrap()
        .contains(&id("ability.mortal_strike")));
    assert!(app
        .world()
        .get::<CombatEffectSubscriptions>(warrior)
        .unwrap()
        .contains(&id("effect.capstone_warrior_arms")));

    app.world_mut().write_message(ActivateAbilityRequest::new(
        warrior,
        id("ability.mortal_strike"),
    ));
    app.update();
    app.update();

    assert_eq!(
        app.world()
            .get::<CombatResources>(warrior)
            .unwrap()
            .pool(&id("resource.rage"))
            .unwrap()
            .current(),
        22.0
    );

    app.world_mut()
        .write_message(ResetTalentsRequest { entity: warrior });
    app.update();

    assert!(!app
        .world()
        .get::<KnownAbilities>(warrior)
        .unwrap()
        .contains(&id("ability.mortal_strike")));
    assert!(app
        .world()
        .get::<KnownAbilities>(warrior)
        .unwrap()
        .contains(&id("ability.heroic_strike")));
}

#[test]
fn talent_system_supports_custom_trees_and_builds_beyond_classic_trees() {
    let mut database = classic_database();
    let pack_id = ContentId::new("pack:classic_1_12_1").unwrap();
    let custom_effect = ContentId::new("custom:effect.chronomancer_mastery").unwrap();
    database
        .register_effect(EffectDefinition {
            metadata: ContentMetadata {
                id: custom_effect.clone(),
                pack_id: pack_id.clone(),
                name: "Chronomancy Mastery".to_string(),
                description: String::new(),
                icon: None,
                tags: Vec::new(),
            },
            trigger: EffectTrigger::OnCast,
            target: EffectTarget::Caster,
            kind: EffectKind::GainResource {
                resource: id("resource.mana"),
                amount: EffectMagnitude {
                    base: 50.0,
                    scaling: Vec::new(),
                },
            },
        })
        .unwrap();

    let custom_tree = ContentId::new("custom:tree.mage_chronomancy").unwrap();
    let custom_talent = ContentId::new("custom:talent.time_dilation").unwrap();
    database
        .register_talent_tree(TalentTreeDefinition {
            metadata: ContentMetadata {
                id: custom_tree.clone(),
                pack_id: pack_id.clone(),
                name: "Chronomancy".to_string(),
                description: String::new(),
                icon: None,
                tags: Vec::new(),
            },
            class: id("class.mage"),
            display_order: 3,
            talents: vec![custom_talent.clone()],
        })
        .unwrap();
    database
        .register_talent(TalentDefinition {
            metadata: ContentMetadata {
                id: custom_talent.clone(),
                pack_id,
                name: "Time Dilation".to_string(),
                description: String::new(),
                icon: None,
                tags: Vec::new(),
            },
            tree: custom_tree,
            position: TalentPosition { row: 0, column: 0 },
            required_tree_points: 0,
            points_per_rank: 1,
            prerequisites: Vec::new(),
            ranks: vec![TalentRankDefinition {
                rank: 1,
                effects: vec![custom_effect.clone()],
                unlocks: vec![id("ability.arcane_explosion")],
            }],
        })
        .unwrap();
    assert!(database.validate().is_ok());

    let mut alloc = TalentAllocation::default().with_budget(60);
    alloc
        .allocate_point(
            &custom_talent,
            &database,
            Some(CharacterClass::Mage),
            Some(60),
        )
        .unwrap();
    assert_eq!(alloc.active_effects(&database), vec![custom_effect]);
    assert_eq!(
        alloc.unlocked_abilities(&database),
        vec![id("ability.arcane_explosion")]
    );
}
