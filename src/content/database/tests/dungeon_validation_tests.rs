use super::*;
use crate::content::{
    BossPhaseDefinition, CreatureDefinition, DungeonDefinition, DungeonDifficulty,
    DungeonEncounterGroup, DungeonEnemySpawn, EnemyAbilityEntry, EnemyArchetypeDefinition,
    EnemyArchetypeRole, EnemyBehaviorProfile,
};

fn test_creature() -> CreatureDefinition {
    CreatureDefinition {
        metadata: metadata("classic:creature.boss", "Boss"),
        health: 500.0,
        attack_damage: 20.0,
        attack_interval_seconds: 2.0,
        melee_range: 3.0,
        aggro_range: 20.0,
        leash_range: 40.0,
        movement_speed: 6.0,
    }
}

fn test_archetype() -> EnemyArchetypeDefinition {
    EnemyArchetypeDefinition {
        metadata: metadata("classic:archetype.boss", "Boss Archetype"),
        creature: ContentId::new("classic:creature.boss").unwrap(),
        role: EnemyArchetypeRole::Boss,
        behavior: EnemyBehaviorProfile::BossController,
        abilities: vec![EnemyAbilityEntry {
            ability: ContentId::new("classic:ability.strike").unwrap(),
            cooldown_seconds: 4.0,
            phase: Some(2),
            priority: 10,
        }],
        boss_phases: vec![BossPhaseDefinition {
            phase: 2,
            health_threshold_percent: 50.0,
            damage_multiplier: 1.5,
            trigger_effects: vec![ContentId::new("classic:effect.strike").unwrap()],
        }],
    }
}

fn test_dungeon() -> DungeonDefinition {
    DungeonDefinition {
        metadata: metadata("classic:dungeon.keep", "Keep"),
        min_players: 1,
        max_players: 5,
        supported_difficulties: vec![
            DungeonDifficulty::Normal,
            DungeonDifficulty::MythicPlus { keystone_level: 2 },
        ],
        encounters: vec![DungeonEncounterGroup {
            id: "boss_room".to_string(),
            unlock_order: 1,
            is_boss_encounter: true,
            enemy_spawns: vec![DungeonEnemySpawn {
                archetype: ContentId::new("classic:archetype.boss").unwrap(),
                offset: [0.0, 0.0, -10.0],
                patrol_radius: 0.0,
            }],
        }],
    }
}

#[test]
fn valid_enemy_archetype_and_dungeon_pass_database_validation() {
    let mut database = database_with_classic_pack();
    database
        .register_damage_school(physical_damage_school())
        .unwrap();
    database.register_effect(damage_effect()).unwrap();
    database.register_creature(test_creature()).unwrap();
    database.register_ability(ability()).unwrap();
    database.register_enemy_archetype(test_archetype()).unwrap();
    database.register_dungeon(test_dungeon()).unwrap();

    assert!(database.validate().is_ok());
}

#[test]
fn dungeon_missing_archetype_reference_fails_validation() {
    let mut database = database_with_classic_pack();
    database.register_dungeon(test_dungeon()).unwrap();

    assert_eq!(
        database.validate(),
        Err(ContentDatabaseError::MissingReference {
            owner: ContentId::new("classic:dungeon.keep").unwrap(),
            reference: ContentId::new("classic:archetype.boss").unwrap(),
        })
    );
}
