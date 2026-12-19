use std::collections::HashMap;

use bevy::prelude::*;

use crate::character::CharacterBuild;
use crate::combat::{
    AllySummon, Character, CombatAttributes, CombatEventQueue, CombatResources, CombatStats, Enemy,
    EnemyAi, HealthPool, PendingCombatEffects, Target,
};
use crate::content::{AbilityActivation, ContentDatabase, ContentId, EffectTrigger};
use crate::player::CharacterCommand;

use super::execution::{emit_ability_cast_events, enqueue_ability_effects, spend_ability_costs};
use super::state::{
    AbilityActivationFailure, AbilityActivationOutcome, AbilityActivationStage, AbilityCompleted,
    AbilityCooldowns, AbilityInterruptReason, AbilityInterrupted, AbilitySlots,
    ActivateAbilityRequest, ActiveCast, CancelCastRequest, CastState, KnownAbilities,
};
use super::validation::{
    combatant_is_alive, resolve_and_validate_target, snapshot_from_components, validate_cooldown,
    validate_known_and_requirements, validate_resource_costs, CombatantSnapshot,
    ResolvedAbilityTarget,
};

const MOVEMENT_INTERRUPT_THRESHOLD: f32 = 0.05;

struct PendingAbilityDispatch {
    caster: Entity,
    caster_position: Option<Vec3>,
    caster_attributes: CombatAttributes,
    ability_id: ContentId,
    resolved_target: ResolvedAbilityTarget,
    triggers: Vec<EffectTrigger>,
}

pub(in crate::combat) fn tick_ability_cooldowns_system(
    time: Option<Res<Time>>,
    mut query: Query<&mut AbilityCooldowns>,
) {
    let Some(time) = time else {
        return;
    };
    let delta_seconds = time.delta_secs();
    for mut cooldowns in &mut query {
        cooldowns.advance(delta_seconds);
    }
}

pub(in crate::combat) fn collect_player_ability_slot_requests_system(
    mut players: Query<(Entity, &mut CharacterCommand, Option<&AbilitySlots>), With<Character>>,
    mut requests: MessageWriter<ActivateAbilityRequest>,
) {
    for (entity, mut command, slots) in &mut players {
        if !command.ability_1 {
            continue;
        }
        let Some(ability_id) = slots.and_then(|slots| slots.get(1)).cloned() else {
            continue;
        };
        command.ability_1 = false;
        requests.write(ActivateAbilityRequest::new(entity, ability_id));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::combat) fn activate_abilities_system(
    mut commands: Commands,
    database: Option<Res<ContentDatabase>>,
    mut requests: MessageReader<ActivateAbilityRequest>,
    mut outcomes: MessageWriter<AbilityActivationOutcome>,
    mut completed_events: MessageWriter<AbilityCompleted>,
    mut pending_effects: ResMut<PendingCombatEffects>,
    mut event_queue: ResMut<CombatEventQueue>,
    mut param_set: ParamSet<(
        Query<(
            Entity,
            Option<&Transform>,
            Option<&CharacterBuild>,
            Option<&KnownAbilities>,
            Option<&mut AbilityCooldowns>,
            Option<&ActiveCast>,
            Option<&Target>,
            Option<&HealthPool>,
            Option<&mut CombatStats>,
            Option<&mut CombatResources>,
            Option<&CombatAttributes>,
        )>,
        Query<
            (
                Entity,
                &Transform,
                Option<&CombatStats>,
                Option<&HealthPool>,
                Option<&Character>,
                Option<&Enemy>,
                Option<&AllySummon>,
            ),
            Or<(With<Character>, With<Enemy>, With<AllySummon>)>,
        >,
        Query<(
            Entity,
            Option<&Transform>,
            Option<&HealthPool>,
            Option<&CombatStats>,
            Option<&Character>,
            Option<&Enemy>,
            Option<&EnemyAi>,
            Option<&AllySummon>,
        )>,
    )>,
) {
    let incoming: Vec<ActivateAbilityRequest> = requests.read().cloned().collect();
    if incoming.is_empty() {
        return;
    }

    let Some(database) = database.as_deref() else {
        for request in incoming {
            outcomes.write(AbilityActivationOutcome {
                caster: request.caster,
                ability: request.ability,
                result: Err(AbilityActivationFailure::MissingContentDatabase),
            });
        }
        return;
    };

    let snapshots: HashMap<Entity, CombatantSnapshot> = param_set
        .p2()
        .iter()
        .map(
            |(entity, transform, health_pool, stats, character, enemy, enemy_ai, ally_summon)| {
                (
                    entity,
                    snapshot_from_components(
                        entity,
                        transform,
                        health_pool,
                        stats,
                        character,
                        enemy,
                        enemy_ai,
                        ally_summon,
                    ),
                )
            },
        )
        .collect();

    let mut dispatches = Vec::new();

    {
        let mut casters = param_set.p0();
        for request in incoming {
            let ability_id = request.ability.clone();
            let Some(ability) = database.ability(&ability_id) else {
                outcomes.write(AbilityActivationOutcome {
                    caster: request.caster,
                    ability: ability_id.clone(),
                    result: Err(AbilityActivationFailure::UnknownAbility(ability_id)),
                });
                continue;
            };

            let Ok((
                caster_entity,
                caster_transform,
                build,
                known,
                mut cooldowns,
                active_cast,
                default_target,
                health_pool,
                mut stats,
                mut resources,
                attributes,
            )) = casters.get_mut(request.caster)
            else {
                outcomes.write(AbilityActivationOutcome {
                    caster: request.caster,
                    ability: ability_id,
                    result: Err(AbilityActivationFailure::CasterNotFound),
                });
                continue;
            };

            if !combatant_is_alive(health_pool, stats.as_deref()) {
                outcomes.write(AbilityActivationOutcome {
                    caster: caster_entity,
                    ability: ability_id,
                    result: Err(AbilityActivationFailure::CasterDefeated),
                });
                continue;
            }

            if active_cast.is_some() {
                outcomes.write(AbilityActivationOutcome {
                    caster: caster_entity,
                    ability: ability_id,
                    result: Err(AbilityActivationFailure::AlreadyCasting),
                });
                continue;
            }

            if let Err(failure) = validate_known_and_requirements(ability, known, build, false) {
                outcomes.write(AbilityActivationOutcome {
                    caster: caster_entity,
                    ability: ability_id,
                    result: Err(failure),
                });
                continue;
            }

            if let Err(failure) = validate_cooldown(&ability_id, cooldowns.as_deref()) {
                outcomes.write(AbilityActivationOutcome {
                    caster: caster_entity,
                    ability: ability_id,
                    result: Err(failure),
                });
                continue;
            }

            let selected_target_entity = request
                .explicit_target
                .or_else(|| default_target.and_then(|target| target.entity));
            let caster_snapshot =
                snapshots
                    .get(&caster_entity)
                    .copied()
                    .unwrap_or_else(|| CombatantSnapshot {
                        entity: caster_entity,
                        position: caster_transform.map(|t| t.translation),
                        side: None,
                        alive: true,
                        returning_home: false,
                    });
            let target_snapshot =
                selected_target_entity.and_then(|entity| snapshots.get(&entity).copied());

            let resolved_target = match resolve_and_validate_target(
                ability,
                caster_snapshot,
                target_snapshot,
                request.explicit_target,
                request.explicit_location,
            ) {
                Ok(resolved) => resolved,
                Err(failure) => {
                    outcomes.write(AbilityActivationOutcome {
                        caster: caster_entity,
                        ability: ability_id,
                        result: Err(failure),
                    });
                    continue;
                }
            };

            if let Err(failure) =
                validate_resource_costs(&ability.costs, database, resources.as_deref())
            {
                outcomes.write(AbilityActivationOutcome {
                    caster: caster_entity,
                    ability: ability_id,
                    result: Err(failure),
                });
                continue;
            }

            let caster_position = caster_transform.map(|t| t.translation);
            let caster_attributes = attributes.cloned().unwrap_or_default();

            match ability.activation {
                AbilityActivation::Instant => {
                    if let Err(failure) = spend_ability_costs(
                        caster_entity,
                        ability,
                        &ability.costs,
                        resources.as_deref_mut(),
                        stats.as_deref_mut(),
                        &mut event_queue,
                    ) {
                        outcomes.write(AbilityActivationOutcome {
                            caster: caster_entity,
                            ability: ability_id,
                            result: Err(failure),
                        });
                        continue;
                    }

                    start_cooldown(
                        &mut commands,
                        caster_entity,
                        cooldowns.as_deref_mut(),
                        ability_id.clone(),
                        ability.cooldown_seconds,
                    );
                    emit_ability_cast_events(
                        caster_entity,
                        ability,
                        resolved_target,
                        &mut event_queue,
                    );

                    dispatches.push(PendingAbilityDispatch {
                        caster: caster_entity,
                        caster_position,
                        caster_attributes,
                        ability_id: ability_id.clone(),
                        resolved_target,
                        triggers: vec![EffectTrigger::OnCast, EffectTrigger::OnHit],
                    });

                    outcomes.write(AbilityActivationOutcome {
                        caster: caster_entity,
                        ability: ability_id.clone(),
                        result: Ok(AbilityActivationStage::ExecutedInstant),
                    });
                    completed_events.write(AbilityCompleted {
                        caster: caster_entity,
                        ability: ability_id,
                        target: resolved_target.entity,
                    });
                }
                AbilityActivation::Cast { cast_time_seconds } => {
                    let Ok(cast) = ActiveCast::new_cast(
                        ability_id.clone(),
                        resolved_target.entity,
                        resolved_target.location,
                        cast_time_seconds,
                        caster_position,
                    ) else {
                        outcomes.write(AbilityActivationOutcome {
                            caster: caster_entity,
                            ability: ability_id,
                            result: Err(AbilityActivationFailure::InvalidCastDefinition),
                        });
                        continue;
                    };
                    commands.entity(caster_entity).insert(cast);
                    outcomes.write(AbilityActivationOutcome {
                        caster: caster_entity,
                        ability: ability_id,
                        result: Ok(AbilityActivationStage::StartedCast),
                    });
                }
                AbilityActivation::Channeled {
                    duration_seconds,
                    tick_interval_seconds,
                } => {
                    let Ok(channel) = ActiveCast::new_channel(
                        ability_id.clone(),
                        resolved_target.entity,
                        resolved_target.location,
                        duration_seconds,
                        tick_interval_seconds,
                        caster_position,
                    ) else {
                        outcomes.write(AbilityActivationOutcome {
                            caster: caster_entity,
                            ability: ability_id,
                            result: Err(AbilityActivationFailure::InvalidCastDefinition),
                        });
                        continue;
                    };
                    if let Err(failure) = spend_ability_costs(
                        caster_entity,
                        ability,
                        &ability.costs,
                        resources.as_deref_mut(),
                        stats.as_deref_mut(),
                        &mut event_queue,
                    ) {
                        outcomes.write(AbilityActivationOutcome {
                            caster: caster_entity,
                            ability: ability_id,
                            result: Err(failure),
                        });
                        continue;
                    }
                    start_cooldown(
                        &mut commands,
                        caster_entity,
                        cooldowns.as_deref_mut(),
                        ability_id.clone(),
                        ability.cooldown_seconds,
                    );
                    emit_ability_cast_events(
                        caster_entity,
                        ability,
                        resolved_target,
                        &mut event_queue,
                    );
                    commands.entity(caster_entity).insert(channel);
                    outcomes.write(AbilityActivationOutcome {
                        caster: caster_entity,
                        ability: ability_id,
                        result: Ok(AbilityActivationStage::StartedChannel),
                    });
                }
                AbilityActivation::Passive => {
                    outcomes.write(AbilityActivationOutcome {
                        caster: caster_entity,
                        ability: ability_id,
                        result: Err(AbilityActivationFailure::PassiveAbility),
                    });
                }
            }
        }
    }

    let combatants = param_set.p1();
    for dispatch in dispatches {
        if let Some(ability) = database.ability(&dispatch.ability_id) {
            enqueue_ability_effects(
                dispatch.caster,
                dispatch.caster_position,
                &dispatch.caster_attributes,
                ability,
                dispatch.resolved_target,
                &dispatch.triggers,
                database,
                &mut pending_effects,
                &combatants,
            );
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::combat) fn process_active_casts_system(
    mut commands: Commands,
    time: Option<Res<Time>>,
    database: Option<Res<ContentDatabase>>,
    mut cancel_requests: MessageReader<CancelCastRequest>,
    mut interrupted_events: MessageWriter<AbilityInterrupted>,
    mut completed_events: MessageWriter<AbilityCompleted>,
    mut outcomes: MessageWriter<AbilityActivationOutcome>,
    mut pending_effects: ResMut<PendingCombatEffects>,
    mut event_queue: ResMut<CombatEventQueue>,
    mut param_set: ParamSet<(
        Query<(
            Entity,
            &mut ActiveCast,
            Option<&Transform>,
            Option<&CharacterCommand>,
            Option<&HealthPool>,
            Option<&mut CombatStats>,
            Option<&mut CombatResources>,
            Option<&mut AbilityCooldowns>,
            Option<&CombatAttributes>,
        )>,
        Query<
            (
                Entity,
                &Transform,
                Option<&CombatStats>,
                Option<&HealthPool>,
                Option<&Character>,
                Option<&Enemy>,
                Option<&AllySummon>,
            ),
            Or<(With<Character>, With<Enemy>, With<AllySummon>)>,
        >,
        Query<(
            Entity,
            Option<&Transform>,
            Option<&HealthPool>,
            Option<&CombatStats>,
            Option<&Character>,
            Option<&Enemy>,
            Option<&EnemyAi>,
            Option<&AllySummon>,
        )>,
    )>,
) {
    let delta_seconds = time.as_deref().map_or(0.0, Time::delta_secs);
    let cancelled_casters: Vec<Entity> = cancel_requests.read().map(|req| req.caster).collect();

    let snapshots: HashMap<Entity, CombatantSnapshot> = param_set
        .p2()
        .iter()
        .map(
            |(entity, transform, health_pool, stats, character, enemy, enemy_ai, ally_summon)| {
                (
                    entity,
                    snapshot_from_components(
                        entity,
                        transform,
                        health_pool,
                        stats,
                        character,
                        enemy,
                        enemy_ai,
                        ally_summon,
                    ),
                )
            },
        )
        .collect();

    let mut dispatches = Vec::new();

    {
        let mut active_casters = param_set.p0();
        for (
            caster_entity,
            mut active_cast,
            transform,
            command,
            health_pool,
            mut stats,
            mut resources,
            mut cooldowns,
            attributes,
        ) in &mut active_casters
        {
            let ability_id = active_cast.ability().clone();
            let current_position = transform.map(|t| t.translation);

            if cancelled_casters.contains(&caster_entity) {
                commands.entity(caster_entity).remove::<ActiveCast>();
                interrupted_events.write(AbilityInterrupted {
                    caster: caster_entity,
                    ability: ability_id,
                    reason: AbilityInterruptReason::Cancelled,
                });
                continue;
            }

            if !combatant_is_alive(health_pool, stats.as_deref()) {
                commands.entity(caster_entity).remove::<ActiveCast>();
                interrupted_events.write(AbilityInterrupted {
                    caster: caster_entity,
                    ability: ability_id,
                    reason: AbilityInterruptReason::CasterDefeated,
                });
                continue;
            }

            if has_moved_since_cast_start(&active_cast, current_position, command) {
                commands.entity(caster_entity).remove::<ActiveCast>();
                interrupted_events.write(AbilityInterrupted {
                    caster: caster_entity,
                    ability: ability_id,
                    reason: AbilityInterruptReason::Movement,
                });
                continue;
            }

            let Some(database) = database.as_deref() else {
                continue;
            };
            let Some(ability) = database.ability(&ability_id) else {
                commands.entity(caster_entity).remove::<ActiveCast>();
                interrupted_events.write(AbilityInterrupted {
                    caster: caster_entity,
                    ability: ability_id,
                    reason: AbilityInterruptReason::TargetInvalid,
                });
                continue;
            };

            let explicit_target = active_cast.target();
            let explicit_location = active_cast.target_location();
            let caster_snapshot =
                snapshots
                    .get(&caster_entity)
                    .copied()
                    .unwrap_or_else(|| CombatantSnapshot {
                        entity: caster_entity,
                        position: current_position,
                        side: None,
                        alive: true,
                        returning_home: false,
                    });
            let target_snapshot =
                explicit_target.and_then(|target| snapshots.get(&target).copied());

            let resolved_target = match resolve_and_validate_target(
                ability,
                caster_snapshot,
                target_snapshot,
                explicit_target,
                explicit_location,
            ) {
                Ok(resolved) => resolved,
                Err(_) => {
                    commands.entity(caster_entity).remove::<ActiveCast>();
                    interrupted_events.write(AbilityInterrupted {
                        caster: caster_entity,
                        ability: ability_id,
                        reason: AbilityInterruptReason::TargetInvalid,
                    });
                    continue;
                }
            };

            let advance = active_cast.advance(delta_seconds);
            let caster_attributes = attributes.cloned().unwrap_or_default();

            match &active_cast.state {
                CastState::Casting { .. } => {
                    if !advance.completed {
                        continue;
                    }
                    commands.entity(caster_entity).remove::<ActiveCast>();

                    if let Err(failure) =
                        validate_resource_costs(&ability.costs, database, resources.as_deref())
                            .and_then(|()| {
                                spend_ability_costs(
                                    caster_entity,
                                    ability,
                                    &ability.costs,
                                    resources.as_deref_mut(),
                                    stats.as_deref_mut(),
                                    &mut event_queue,
                                )
                            })
                    {
                        outcomes.write(AbilityActivationOutcome {
                            caster: caster_entity,
                            ability: ability_id,
                            result: Err(failure),
                        });
                        continue;
                    }

                    start_cooldown(
                        &mut commands,
                        caster_entity,
                        cooldowns.as_deref_mut(),
                        ability_id.clone(),
                        ability.cooldown_seconds,
                    );
                    emit_ability_cast_events(
                        caster_entity,
                        ability,
                        resolved_target,
                        &mut event_queue,
                    );

                    dispatches.push(PendingAbilityDispatch {
                        caster: caster_entity,
                        caster_position: current_position,
                        caster_attributes,
                        ability_id: ability_id.clone(),
                        resolved_target,
                        triggers: vec![EffectTrigger::OnCast, EffectTrigger::OnHit],
                    });
                    completed_events.write(AbilityCompleted {
                        caster: caster_entity,
                        ability: ability_id,
                        target: resolved_target.entity,
                    });
                }
                CastState::Channeling { .. } => {
                    for _ in 0..advance.ticks_fired {
                        dispatches.push(PendingAbilityDispatch {
                            caster: caster_entity,
                            caster_position: current_position,
                            caster_attributes: caster_attributes.clone(),
                            ability_id: ability_id.clone(),
                            resolved_target,
                            triggers: vec![
                                EffectTrigger::OnCast,
                                EffectTrigger::OnHit,
                                EffectTrigger::OnPeriodicTick,
                            ],
                        });
                    }
                    if advance.completed {
                        commands.entity(caster_entity).remove::<ActiveCast>();
                        completed_events.write(AbilityCompleted {
                            caster: caster_entity,
                            ability: ability_id,
                            target: resolved_target.entity,
                        });
                    }
                }
            }
        }
    }

    if let Some(database) = database.as_deref() {
        let combatants = param_set.p1();
        for dispatch in dispatches {
            if let Some(ability) = database.ability(&dispatch.ability_id) {
                enqueue_ability_effects(
                    dispatch.caster,
                    dispatch.caster_position,
                    &dispatch.caster_attributes,
                    ability,
                    dispatch.resolved_target,
                    &dispatch.triggers,
                    database,
                    &mut pending_effects,
                    &combatants,
                );
            }
        }
    }
}

fn start_cooldown(
    commands: &mut Commands,
    caster: Entity,
    cooldowns: Option<&mut AbilityCooldowns>,
    ability_id: ContentId,
    cooldown_seconds: f32,
) {
    if cooldown_seconds <= 0.0 || !cooldown_seconds.is_finite() {
        return;
    }
    if let Some(cooldowns) = cooldowns {
        let _ = cooldowns.start(ability_id, cooldown_seconds);
    } else {
        let mut new_cooldowns = AbilityCooldowns::default();
        if new_cooldowns.start(ability_id, cooldown_seconds).is_ok() {
            commands.entity(caster).insert(new_cooldowns);
        }
    }
}

fn has_moved_since_cast_start(
    active_cast: &ActiveCast,
    current_position: Option<Vec3>,
    command: Option<&CharacterCommand>,
) -> bool {
    if let Some(command) = command {
        if command.movement.length_squared() > f32::EPSILON || command.jump {
            return true;
        }
    }
    if let (Some(start), Some(current)) = (active_cast.start_position, current_position) {
        if start.distance(current) > MOVEMENT_INTERRUPT_THRESHOLD {
            return true;
        }
    }
    false
}
