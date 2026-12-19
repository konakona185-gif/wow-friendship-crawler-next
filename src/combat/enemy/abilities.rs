use std::collections::HashMap;

use bevy::prelude::*;

use crate::combat::dungeon::BossEncounterState;
use crate::combat::{
    AbilityCooldowns, ActivateAbilityRequest, ActiveCast, AllySummon, Character, CombatResources,
    CombatStats, Enemy, EnemyAi, HealthPool, KnownAbilities,
};
use crate::content::{
    AbilityTargeting, ContentDatabase, ContentId, EnemyAbilityEntry, EnemyArchetypeRole,
    EnemyBehaviorProfile,
};

#[derive(Component, Clone, Debug, PartialEq)]
pub struct EnemyCombatProfile {
    pub archetype: Option<ContentId>,
    pub role: EnemyArchetypeRole,
    pub behavior: EnemyBehaviorProfile,
    pub attack_damage: f32,
    pub attack_interval_seconds: f32,
    pub melee_range: f32,
    pub aggro_range: f32,
    pub leash_range: f32,
    pub movement_speed: f32,
    pub damage_multiplier: f32,
}

impl EnemyCombatProfile {
    pub fn effective_attack_damage(&self) -> f32 {
        (self.attack_damage * self.damage_multiplier).max(0.0)
    }
}

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct EnemyAbilityPlan {
    pub entries: Vec<EnemyAbilityEntry>,
    cooldowns_remaining: HashMap<ContentId, f32>,
}

impl EnemyAbilityPlan {
    pub fn new(mut entries: Vec<EnemyAbilityEntry>) -> Self {
        entries.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.ability.as_str().cmp(b.ability.as_str()))
        });
        Self {
            entries,
            cooldowns_remaining: HashMap::new(),
        }
    }

    pub fn advance(&mut self, delta_seconds: f32) {
        if !delta_seconds.is_finite() || delta_seconds <= 0.0 {
            return;
        }
        self.cooldowns_remaining.retain(|_, remaining| {
            *remaining -= delta_seconds;
            *remaining > 0.0
        });
    }

    pub fn is_ready(&self, ability: &ContentId) -> bool {
        self.cooldowns_remaining
            .get(ability)
            .is_none_or(|remaining| *remaining <= 0.0)
    }

    pub fn start_cooldown(&mut self, ability: ContentId, seconds: f32) {
        if seconds.is_finite() && seconds > 0.0 {
            self.cooldowns_remaining.insert(ability, seconds);
        }
    }

    pub fn reset_cooldowns(&mut self) {
        self.cooldowns_remaining.clear();
    }
}

fn combatant_health_ratio(
    health_pool: Option<&HealthPool>,
    stats: Option<&CombatStats>,
) -> Option<f32> {
    if let Some(pool) = health_pool {
        if pool.maximum() > 0.0 && pool.current() > 0.0 {
            return Some((pool.current() / pool.maximum()).clamp(0.0, 1.0));
        }
        return None;
    }
    stats.and_then(|s| {
        (s.max_health > 0.0 && s.current_health > 0.0)
            .then_some((s.current_health / s.max_health).clamp(0.0, 1.0))
    })
}

fn has_sufficient_resources(
    costs: &[crate::content::ResourceCost],
    resources: Option<&CombatResources>,
) -> bool {
    if costs.is_empty() {
        return true;
    }
    let Some(resources) = resources else {
        return false;
    };
    costs.iter().all(|cost| {
        resources
            .pool(&cost.resource)
            .is_some_and(|pool| pool.current() >= cost.amount)
    })
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::combat) fn enemy_ability_ai_system(
    time: Option<Res<Time>>,
    database: Option<Res<ContentDatabase>>,
    mut requests: MessageWriter<ActivateAbilityRequest>,
    mut enemies: Query<
        (
            Entity,
            &Transform,
            &EnemyAi,
            &mut EnemyAbilityPlan,
            Option<&EnemyCombatProfile>,
            Option<&BossEncounterState>,
            Option<&KnownAbilities>,
            Option<&AbilityCooldowns>,
            Option<&ActiveCast>,
            Option<&CombatResources>,
            Option<&HealthPool>,
            Option<&CombatStats>,
        ),
        With<Enemy>,
    >,
    friendly_enemies: Query<
        (
            Entity,
            &Transform,
            Option<&HealthPool>,
            Option<&CombatStats>,
            Option<&EnemyAi>,
        ),
        With<Enemy>,
    >,
    hostile_targets: Query<
        (
            Entity,
            &Transform,
            Option<&HealthPool>,
            Option<&CombatStats>,
        ),
        (Or<(With<Character>, With<AllySummon>)>, Without<Enemy>),
    >,
) {
    let delta_seconds = time.as_deref().map_or(0.0, Time::delta_secs);

    for (
        enemy_entity,
        enemy_transform,
        enemy_ai,
        mut plan,
        profile,
        boss_state,
        known,
        cooldowns,
        active_cast,
        resources,
        health_pool,
        stats,
    ) in &mut enemies
    {
        plan.advance(delta_seconds);

        if combatant_health_ratio(health_pool, stats).is_none() || enemy_ai.returning_home {
            plan.reset_cooldowns();
            continue;
        }

        if active_cast.is_some() {
            continue;
        }

        let Some(database) = database.as_deref() else {
            continue;
        };

        let current_phase = boss_state.map_or(1, |state| state.current_phase);
        let heal_threshold = match profile.map(|p| p.behavior) {
            Some(EnemyBehaviorProfile::SupportHealer { heal_threshold }) => heal_threshold,
            _ => 0.8,
        };

        let mut chosen: Option<(ActivateAbilityRequest, ContentId, f32)> = None;

        for entry in &plan.entries {
            if let Some(required_phase) = entry.phase {
                if current_phase != required_phase {
                    continue;
                }
            }

            if !plan.is_ready(&entry.ability) {
                continue;
            }

            if cooldowns.is_some_and(|cd| cd.is_on_cooldown(&entry.ability)) {
                continue;
            }

            if known.is_some_and(|k| !k.contains(&entry.ability)) {
                continue;
            }

            let Some(ability) = database.ability(&entry.ability) else {
                continue;
            };

            if !has_sufficient_resources(&ability.costs, resources) {
                continue;
            }

            match ability.targeting {
                AbilityTargeting::None => {
                    chosen = Some((
                        ActivateAbilityRequest::new(enemy_entity, entry.ability.clone()),
                        entry.ability.clone(),
                        entry.cooldown_seconds,
                    ));
                    break;
                }
                AbilityTargeting::SelfOnly => {
                    if enemy_ai.target.is_some() {
                        chosen = Some((
                            ActivateAbilityRequest::new(enemy_entity, entry.ability.clone())
                                .with_target(enemy_entity),
                            entry.ability.clone(),
                            entry.cooldown_seconds,
                        ));
                        break;
                    }
                }
                AbilityTargeting::FriendlyUnit => {
                    let best_ally = friendly_enemies
                        .iter()
                        .filter(|(_, _, _, _, ally_ai)| {
                            ally_ai.is_none_or(|ai| !ai.returning_home)
                        })
                        .filter_map(|(ally_entity, ally_transform, ally_pool, ally_stats, _)| {
                            let ratio = combatant_health_ratio(ally_pool, ally_stats)?;
                            if ratio > heal_threshold {
                                return None;
                            }
                            let distance =
                                enemy_transform.translation.distance(ally_transform.translation);
                            (distance >= ability.range.min_range
                                && distance <= ability.range.max_range)
                                .then_some((ally_entity, ratio))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1));

                    if let Some((ally_entity, _)) = best_ally {
                        chosen = Some((
                            ActivateAbilityRequest::new(enemy_entity, entry.ability.clone())
                                .with_target(ally_entity),
                            entry.ability.clone(),
                            entry.cooldown_seconds,
                        ));
                        break;
                    }
                }
                AbilityTargeting::HostileUnit | AbilityTargeting::AnyUnit => {
                    let Some(target_entity) = enemy_ai.target else {
                        continue;
                    };
                    let Ok((_, target_transform, target_pool, target_stats)) =
                        hostile_targets.get(target_entity)
                    else {
                        continue;
                    };
                    if combatant_health_ratio(target_pool, target_stats).is_none() {
                        continue;
                    }
                    let distance = enemy_transform
                        .translation
                        .distance(target_transform.translation);
                    if distance >= ability.range.min_range && distance <= ability.range.max_range {
                        chosen = Some((
                            ActivateAbilityRequest::new(enemy_entity, entry.ability.clone())
                                .with_target(target_entity),
                            entry.ability.clone(),
                            entry.cooldown_seconds,
                        ));
                        break;
                    }
                }
                AbilityTargeting::GroundLocation => {
                    let Some(target_entity) = enemy_ai.target else {
                        continue;
                    };
                    let Ok((_, target_transform, target_pool, target_stats)) =
                        hostile_targets.get(target_entity)
                    else {
                        continue;
                    };
                    if combatant_health_ratio(target_pool, target_stats).is_none() {
                        continue;
                    }
                    let distance = enemy_transform
                        .translation
                        .distance(target_transform.translation);
                    if distance >= ability.range.min_range && distance <= ability.range.max_range {
                        chosen = Some((
                            ActivateAbilityRequest::new(enemy_entity, entry.ability.clone())
                                .with_location(target_transform.translation),
                            entry.ability.clone(),
                            entry.cooldown_seconds,
                        ));
                        break;
                    }
                }
            }
        }

        if let Some((request, ability_id, entry_cooldown)) = chosen {
            plan.start_cooldown(ability_id, entry_cooldown);
            requests.write(request);
        }
    }
}
