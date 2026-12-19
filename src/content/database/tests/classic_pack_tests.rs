use bevy::prelude::Entity;

use crate::combat::{calculate_damage_mitigation, CombatAttributes, CombatLevel, DamageRequest};
use crate::content::{ContentDatabase, ContentId, ContentPackLoader, DamageSchoolMitigation};

#[test]
fn classic_pack_loads_all_composite_damage_schools() {
    let mut database = ContentDatabase::new();

    ContentPackLoader::load_ron(
        &mut database,
        include_str!("../../../../content/packs/classic_1_12_1.ron"),
    )
    .unwrap();

    let expected_schools = [
        (
            "classic_1_12_1:school.shadowfrost",
            "Shadowfrost",
            "classic_1_12_1:stat.shadow_resistance",
            "classic_1_12_1:stat.frost_resistance",
        ),
        (
            "classic_1_12_1:school.entropy",
            "Entropy",
            "classic_1_12_1:stat.fire_resistance",
            "classic_1_12_1:stat.shadow_resistance",
        ),
        (
            "classic_1_12_1:school.frostfire",
            "Frostfire",
            "classic_1_12_1:stat.frost_resistance",
            "classic_1_12_1:stat.fire_resistance",
        ),
    ];

    for (school_id, expected_name, first_stat, second_stat) in expected_schools {
        let school_id = ContentId::new(school_id).unwrap();
        let school = database.damage_school(&school_id).unwrap();

        assert_eq!(school.metadata.name, expected_name);

        assert_eq!(
            school.mitigation,
            DamageSchoolMitigation::Composite {
                components: vec![
                    DamageSchoolMitigation::Resistance {
                        stat: ContentId::new(first_stat).unwrap(),
                    },
                    DamageSchoolMitigation::Resistance {
                        stat: ContentId::new(second_stat).unwrap(),
                    },
                ],
            }
        );
    }
}

#[test]
fn classic_pack_composite_schools_use_only_the_highest_mitigation() {
    let mut database = ContentDatabase::new();

    ContentPackLoader::load_ron(
        &mut database,
        include_str!("../../../../content/packs/classic_1_12_1.ron"),
    )
    .unwrap();

    let expected_schools = [
        (
            "classic_1_12_1:school.shadowfrost",
            "classic_1_12_1:stat.shadow_resistance",
            "classic_1_12_1:stat.frost_resistance",
        ),
        (
            "classic_1_12_1:school.entropy",
            "classic_1_12_1:stat.fire_resistance",
            "classic_1_12_1:stat.shadow_resistance",
        ),
        (
            "classic_1_12_1:school.frostfire",
            "classic_1_12_1:stat.frost_resistance",
            "classic_1_12_1:stat.fire_resistance",
        ),
    ];

    let armor_id = ContentId::new("classic_1_12_1:stat.armor").unwrap();
    let attacker_level = CombatLevel::new(60).unwrap();

    for (school_id, first_stat, second_stat) in expected_schools {
        let school_id = ContentId::new(school_id).unwrap();
        let school = database.damage_school(&school_id).unwrap();

        let mut attributes = CombatAttributes::default();

        attributes
            .set(ContentId::new(first_stat).unwrap(), 100.0)
            .unwrap();

        attributes
            .set(ContentId::new(second_stat).unwrap(), 200.0)
            .unwrap();

        let request = DamageRequest {
            source: None,
            target: Entity::from_bits(1),
            base_amount: 100.0,
            school: school_id,
        };

        let result =
            calculate_damage_mitigation(&request, school, &armor_id, &attributes, &attacker_level)
                .unwrap();

        assert_eq!(result.incoming_amount, 100.0);
        assert_eq!(result.mitigated_amount, 50.0);
        assert_eq!(result.remaining_amount(), 50.0);
    }
}

#[test]
fn classic_pack_validates_and_covers_all_nine_classic_classes() {
    let mut database = ContentDatabase::new();

    ContentPackLoader::load_ron(
        &mut database,
        include_str!("../../../../content/packs/classic_1_12_1.ron"),
    )
    .unwrap();

    assert!(database.validate().is_ok());
    assert_eq!(database.creature_count(), 5);
    assert_eq!(database.effect_count(), 160);
    assert_eq!(database.aura_count(), 7);
    assert_eq!(database.ability_count(), 31);
    assert_eq!(database.talent_tree_count(), 27);
    assert_eq!(database.talent_count(), 189);
    assert_eq!(database.enemy_archetype_count(), 4);
    assert_eq!(database.dungeon_count(), 1);
    assert_eq!(database.item_count(), 3);
    assert_eq!(database.loot_table_count(), 1);
    assert!(database
        .dungeon(&ContentId::new("classic_1_12_1:dungeon.deadmines").unwrap())
        .is_some());

    let expected_by_class = [
        (
            "classic_1_12_1:class.warrior",
            [
                "classic_1_12_1:ability.heroic_strike",
                "classic_1_12_1:ability.sunder_armor",
                "classic_1_12_1:ability.mortal_strike",
            ],
            [
                "classic_1_12_1:tree.warrior_arms",
                "classic_1_12_1:tree.warrior_fury",
                "classic_1_12_1:tree.warrior_protection",
            ],
        ),
        (
            "classic_1_12_1:class.paladin",
            [
                "classic_1_12_1:ability.holy_light",
                "classic_1_12_1:ability.crusader_strike",
                "classic_1_12_1:ability.consecration",
            ],
            [
                "classic_1_12_1:tree.paladin_holy",
                "classic_1_12_1:tree.paladin_protection",
                "classic_1_12_1:tree.paladin_retribution",
            ],
        ),
        (
            "classic_1_12_1:class.hunter",
            [
                "classic_1_12_1:ability.arcane_shot",
                "classic_1_12_1:ability.aimed_shot",
                "classic_1_12_1:ability.serpent_sting",
            ],
            [
                "classic_1_12_1:tree.hunter_beast_mastery",
                "classic_1_12_1:tree.hunter_marksmanship",
                "classic_1_12_1:tree.hunter_survival",
            ],
        ),
        (
            "classic_1_12_1:class.rogue",
            [
                "classic_1_12_1:ability.sinister_strike",
                "classic_1_12_1:ability.kick",
                "classic_1_12_1:ability.relentless_strikes",
            ],
            [
                "classic_1_12_1:tree.rogue_assassination",
                "classic_1_12_1:tree.rogue_combat",
                "classic_1_12_1:tree.rogue_subtlety",
            ],
        ),
        (
            "classic_1_12_1:class.priest",
            [
                "classic_1_12_1:ability.flash_heal",
                "classic_1_12_1:ability.renew",
                "classic_1_12_1:ability.mind_flay",
            ],
            [
                "classic_1_12_1:tree.priest_discipline",
                "classic_1_12_1:tree.priest_holy",
                "classic_1_12_1:tree.priest_shadow",
            ],
        ),
        (
            "classic_1_12_1:class.shaman",
            [
                "classic_1_12_1:ability.lightning_bolt",
                "classic_1_12_1:ability.earth_shock",
                "classic_1_12_1:ability.healing_wave",
            ],
            [
                "classic_1_12_1:tree.shaman_elemental",
                "classic_1_12_1:tree.shaman_enhancement",
                "classic_1_12_1:tree.shaman_restoration",
            ],
        ),
        (
            "classic_1_12_1:class.mage",
            [
                "classic_1_12_1:ability.fireball",
                "classic_1_12_1:ability.frostbolt",
                "classic_1_12_1:ability.arcane_explosion",
            ],
            [
                "classic_1_12_1:tree.mage_arcane",
                "classic_1_12_1:tree.mage_fire",
                "classic_1_12_1:tree.mage_frost",
            ],
        ),
        (
            "classic_1_12_1:class.warlock",
            [
                "classic_1_12_1:ability.corruption",
                "classic_1_12_1:ability.shadow_bolt",
                "classic_1_12_1:ability.summon_imp",
            ],
            [
                "classic_1_12_1:tree.warlock_affliction",
                "classic_1_12_1:tree.warlock_demonology",
                "classic_1_12_1:tree.warlock_destruction",
            ],
        ),
        (
            "classic_1_12_1:class.druid",
            [
                "classic_1_12_1:ability.wrath",
                "classic_1_12_1:ability.rejuvenation",
                "classic_1_12_1:ability.moonfire",
            ],
            [
                "classic_1_12_1:tree.druid_balance",
                "classic_1_12_1:tree.druid_feral_combat",
                "classic_1_12_1:tree.druid_restoration",
            ],
        ),
    ];

    for (class_id, ability_ids, tree_ids) in expected_by_class {
        let class_id = ContentId::new(class_id).unwrap();
        for ability_id in ability_ids {
            let ability_id = ContentId::new(ability_id).unwrap();
            let ability = database.ability(&ability_id).unwrap();
            if ability_id.as_str() != "classic_1_12_1:ability.corruption" {
                assert!(
                    ability.class_restrictions.contains(&class_id),
                    "{} dovrebbe essere associata a {}",
                    ability_id.as_str(),
                    class_id.as_str()
                );
            }
        }
        for (order, tree_id) in tree_ids.iter().enumerate() {
            let tree_id = ContentId::new(*tree_id).unwrap();
            let tree = database.talent_tree(&tree_id).unwrap();
            assert_eq!(tree.class, class_id);
            assert_eq!(tree.display_order as usize, order);
            assert_eq!(tree.talents.len(), 7);
        }
    }

    let mortal_strike = database
        .ability(&ContentId::new("classic_1_12_1:ability.mortal_strike").unwrap())
        .unwrap();
    assert_eq!(
        mortal_strike.prerequisites,
        vec![ContentId::new("classic_1_12_1:ability.heroic_strike").unwrap()]
    );

    let aimed_shot = database
        .ability(&ContentId::new("classic_1_12_1:ability.aimed_shot").unwrap())
        .unwrap();
    assert_eq!(
        aimed_shot.prerequisites,
        vec![ContentId::new("classic_1_12_1:ability.arcane_shot").unwrap()]
    );
}

