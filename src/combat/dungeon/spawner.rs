use bevy::prelude::*;

use crate::combat::enemy::{EnemyAbilityPlan, EnemyCombatProfile};
use crate::combat::{
    AbilityCooldowns, CombatAttributes, CombatLevel, CombatStats, Enemy, EnemyAi,
    EnemyHomePosition, HealthPool, KnownAbilities, Target,
};
use crate::content::{ContentDatabase, ContentId, DungeonDifficulty};

use super::boss::BossEncounterState;

const DEFAULT_ENEMY_LEVEL: u32 = 60;

#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct DungeonEncounterMember {
    pub dungeon_id: ContentId,
    pub encounter_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpawnArchetypeError {
    UnknownArchetype(ContentId),
    MissingCreature(ContentId),
    InvalidScaledHealth,
    InvalidCombatLevel,
}

pub fn spawn_enemy_from_archetype(
    commands: &mut Commands,
    database: &ContentDatabase,
    archetype_id: &ContentId,
    position: Vec3,
    difficulty: DungeonDifficulty,
    encounter_member: Option<DungeonEncounterMember>,
) -> Result<Entity, SpawnArchetypeError> {
    let archetype = database
        .enemy_archetype(archetype_id)
        .ok_or_else(|| SpawnArchetypeError::UnknownArchetype(archetype_id.clone()))?;
    let creature = database
        .creature(&archetype.creature)
        .ok_or_else(|| SpawnArchetypeError::MissingCreature(archetype.creature.clone()))?;

    let scaled_health = (creature.health * difficulty.health_multiplier()).max(1.0);
    let health_pool = HealthPool::new(scaled_health, scaled_health)
        .map_err(|_| SpawnArchetypeError::InvalidScaledHealth)?;
    let level = CombatLevel::new(DEFAULT_ENEMY_LEVEL)
        .map_err(|_| SpawnArchetypeError::InvalidCombatLevel)?;

    let mut known_abilities = KnownAbilities::default();
    for entry in &archetype.abilities {
        known_abilities.learn(entry.ability.clone());
    }

    let profile = EnemyCombatProfile {
        archetype: Some(archetype.metadata.id.clone()),
        role: archetype.role,
        behavior: archetype.behavior,
        attack_damage: creature.attack_damage,
        attack_interval_seconds: creature.attack_interval_seconds,
        melee_range: creature.melee_range,
        aggro_range: creature.aggro_range,
        leash_range: creature.leash_range,
        movement_speed: creature.movement_speed,
        damage_multiplier: difficulty.damage_multiplier(),
    };

    let mut entity_commands = commands.spawn((
        Enemy,
        EnemyAi {
            target: None,
            aggro_range: creature.aggro_range,
            leash_range: creature.leash_range,
            returning_home: false,
        },
        EnemyHomePosition(position),
        Target { entity: None },
        profile,
        EnemyAbilityPlan::new(archetype.abilities.clone()),
        CombatStats {
            current_health: scaled_health,
            max_health: scaled_health,
            resource: 0.0,
        },
        health_pool,
        level,
        CombatAttributes::default(),
        known_abilities,
        AbilityCooldowns::default(),
        Transform::from_translation(position),
        GlobalTransform::default(),
    ));

    if !archetype.boss_phases.is_empty() {
        entity_commands.insert(BossEncounterState::new(
            difficulty.damage_multiplier(),
            archetype.boss_phases.clone(),
        ));
    }

    if let Some(member) = encounter_member {
        entity_commands.insert(member);
    }

    Ok(entity_commands.id())
}
