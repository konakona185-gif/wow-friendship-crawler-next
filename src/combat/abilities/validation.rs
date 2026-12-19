use bevy::prelude::*;

use crate::character::{CharacterBuild, CharacterClass};
use crate::combat::{
    AllySummon, Character, CombatResources, CombatStats, Enemy, EnemyAi, HealthPool,
};
use crate::content::{
    AbilityActivation, AbilityDefinition, AbilityRange, AbilityTargeting, ContentDatabase,
    ContentId, ResourceCost,
};

use super::state::{AbilityActivationFailure, AbilityCooldowns, KnownAbilities};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CombatFactionSide {
    Characters,
    Enemies,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ResolvedAbilityTarget {
    pub entity: Option<Entity>,
    pub location: Option<Vec3>,
}

#[derive(Clone, Copy)]
pub(super) struct CombatantSnapshot {
    pub entity: Entity,
    pub position: Option<Vec3>,
    pub side: Option<CombatFactionSide>,
    pub alive: bool,
    pub returning_home: bool,
}

pub fn class_content_id(class: CharacterClass) -> ContentId {
    let suffix = match class {
        CharacterClass::Warrior => "warrior",
        CharacterClass::Paladin => "paladin",
        CharacterClass::Hunter => "hunter",
        CharacterClass::Rogue => "rogue",
        CharacterClass::Priest => "priest",
        CharacterClass::Shaman => "shaman",
        CharacterClass::Mage => "mage",
        CharacterClass::Warlock => "warlock",
        CharacterClass::Druid => "druid",
    };
    ContentId::new(format!("classic_1_12_1:class.{suffix}"))
        .expect("Gli identificativi canonici delle classi devono essere sempre validi.")
}

pub(super) fn combatant_is_alive(
    health_pool: Option<&HealthPool>,
    stats: Option<&CombatStats>,
) -> bool {
    let current_health = health_pool
        .map(HealthPool::current)
        .or_else(|| stats.map(|stats| stats.current_health));
    current_health.is_some_and(|health| health.is_finite() && health > 0.0)
}

pub(super) fn combatant_side(
    character: Option<&Character>,
    enemy: Option<&Enemy>,
    ally_summon: Option<&AllySummon>,
) -> Option<CombatFactionSide> {
    match (character.is_some(), enemy.is_some(), ally_summon.is_some()) {
        (true, false, false) | (false, false, true) => Some(CombatFactionSide::Characters),
        (false, true, false) => Some(CombatFactionSide::Enemies),
        _ => None,
    }
}

pub(super) fn validate_known_and_requirements(
    ability: &AbilityDefinition,
    known: Option<&KnownAbilities>,
    build: Option<&CharacterBuild>,
    allow_passive: bool,
) -> Result<(), AbilityActivationFailure> {
    let Some(known) = known else {
        return Err(AbilityActivationFailure::NotLearned);
    };
    if !known.contains(&ability.metadata.id) {
        return Err(AbilityActivationFailure::NotLearned);
    }
    if !allow_passive && matches!(ability.activation, AbilityActivation::Passive) {
        return Err(AbilityActivationFailure::PassiveAbility);
    }
    if !ability.class_restrictions.is_empty() {
        let Some(build) = build else {
            return Err(AbilityActivationFailure::ClassRestricted);
        };
        let class_id = class_content_id(build.class);
        if !ability
            .class_restrictions
            .iter()
            .any(|allowed| allowed == &class_id)
        {
            return Err(AbilityActivationFailure::ClassRestricted);
        }
    }
    for prerequisite in &ability.prerequisites {
        if !known.contains(prerequisite) {
            return Err(AbilityActivationFailure::MissingPrerequisite(
                prerequisite.clone(),
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_cooldown(
    ability_id: &ContentId,
    cooldowns: Option<&AbilityCooldowns>,
) -> Result<(), AbilityActivationFailure> {
    if cooldowns.is_some_and(|cooldowns| cooldowns.is_on_cooldown(ability_id)) {
        return Err(AbilityActivationFailure::OnCooldown);
    }
    Ok(())
}

pub(super) fn validate_resource_costs(
    costs: &[ResourceCost],
    database: &ContentDatabase,
    resources: Option<&CombatResources>,
) -> Result<(), AbilityActivationFailure> {
    if costs.is_empty() {
        return Ok(());
    }
    let Some(resources) = resources else {
        return Err(AbilityActivationFailure::MissingResources);
    };
    for cost in costs {
        if database.resource(&cost.resource).is_none() {
            return Err(AbilityActivationFailure::UnregisteredResource(
                cost.resource.clone(),
            ));
        }
        let available = resources
            .pool(&cost.resource)
            .map_or(0.0, |pool| pool.current());
        if !available.is_finite() || available < cost.amount {
            return Err(AbilityActivationFailure::InsufficientResource(
                cost.resource.clone(),
            ));
        }
    }
    Ok(())
}

pub(super) fn resolve_and_validate_target(
    ability: &AbilityDefinition,
    caster: CombatantSnapshot,
    selected_target: Option<CombatantSnapshot>,
    explicit_target: Option<Entity>,
    explicit_location: Option<Vec3>,
) -> Result<ResolvedAbilityTarget, AbilityActivationFailure> {
    match ability.targeting {
        AbilityTargeting::None => Ok(ResolvedAbilityTarget {
            entity: None,
            location: caster.position,
        }),
        AbilityTargeting::SelfOnly => {
            if explicit_target.is_some_and(|target| target != caster.entity) {
                return Err(AbilityActivationFailure::InvalidTarget);
            }
            Ok(ResolvedAbilityTarget {
                entity: Some(caster.entity),
                location: caster.position,
            })
        }
        AbilityTargeting::GroundLocation => {
            let location = explicit_location
                .or_else(|| selected_target.and_then(|target| target.position))
                .ok_or(AbilityActivationFailure::MissingTargetPosition)?;
            if !is_finite_vec3(location) {
                return Err(AbilityActivationFailure::MissingTargetPosition);
            }
            validate_range(ability.range, caster.position, Some(location))?;
            Ok(ResolvedAbilityTarget {
                entity: None,
                location: Some(location),
            })
        }
        AbilityTargeting::FriendlyUnit
        | AbilityTargeting::HostileUnit
        | AbilityTargeting::AnyUnit => {
            let Some(target) = selected_target else {
                return Err(AbilityActivationFailure::MissingTarget);
            };
            if !target.alive {
                return Err(AbilityActivationFailure::TargetDefeated);
            }
            let Some(caster_side) = caster.side else {
                return Err(AbilityActivationFailure::InvalidTarget);
            };
            let Some(target_side) = target.side else {
                return Err(AbilityActivationFailure::InvalidTarget);
            };
            match ability.targeting {
                AbilityTargeting::FriendlyUnit => {
                    if caster_side != target_side {
                        return Err(AbilityActivationFailure::InvalidTarget);
                    }
                }
                AbilityTargeting::HostileUnit => {
                    if caster_side == target_side {
                        return Err(AbilityActivationFailure::InvalidTarget);
                    }
                    if target.returning_home {
                        return Err(AbilityActivationFailure::TargetImmune);
                    }
                }
                AbilityTargeting::AnyUnit => {
                    if caster_side != target_side && target.returning_home {
                        return Err(AbilityActivationFailure::TargetImmune);
                    }
                }
                _ => {}
            }
            if target.entity != caster.entity {
                validate_range(ability.range, caster.position, target.position)?;
            } else if ability.range.min_range > 0.0 {
                return Err(AbilityActivationFailure::OutOfRange);
            }
            Ok(ResolvedAbilityTarget {
                entity: Some(target.entity),
                location: target.position,
            })
        }
    }
}

pub(super) fn validate_range(
    range: AbilityRange,
    caster_position: Option<Vec3>,
    target_position: Option<Vec3>,
) -> Result<(), AbilityActivationFailure> {
    let (Some(caster_pos), Some(target_pos)) = (caster_position, target_position) else {
        return Err(AbilityActivationFailure::MissingTargetPosition);
    };
    if !is_finite_vec3(caster_pos) || !is_finite_vec3(target_pos) {
        return Err(AbilityActivationFailure::MissingTargetPosition);
    }
    let distance = caster_pos.distance(target_pos);
    if !distance.is_finite() || distance < range.min_range || distance > range.max_range {
        return Err(AbilityActivationFailure::OutOfRange);
    }
    Ok(())
}

pub(super) fn snapshot_from_components(
    entity: Entity,
    transform: Option<&Transform>,
    health_pool: Option<&HealthPool>,
    stats: Option<&CombatStats>,
    character: Option<&Character>,
    enemy: Option<&Enemy>,
    enemy_ai: Option<&EnemyAi>,
    ally_summon: Option<&AllySummon>,
) -> CombatantSnapshot {
    CombatantSnapshot {
        entity,
        position: transform.map(|t| t.translation),
        side: combatant_side(character, enemy, ally_summon),
        alive: combatant_is_alive(health_pool, stats),
        returning_home: enemy_ai.is_some_and(|ai| ai.returning_home),
    }
}

fn is_finite_vec3(value: Vec3) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
