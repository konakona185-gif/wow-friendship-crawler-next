use bevy::prelude::*;

use crate::combat::effects::acquire_area_targets_from_world_at_center;
use crate::combat::{
    AllySummon, Character, CombatAttributes, CombatEventContext, CombatEventOutcome,
    CombatEventQueue, CombatResources, CombatStats, EffectTargetSelection, Enemy, HealthPool,
    PendingCombatEffects, ResourceOperation, ResourceRequest,
};
use crate::content::{
    AbilityDefinition, ContentDatabase, EffectTarget, EffectTrigger, ResourceCost,
};

use super::state::AbilityActivationFailure;
use super::validation::ResolvedAbilityTarget;

pub(super) fn spend_ability_costs(
    caster: Entity,
    ability: &AbilityDefinition,
    costs: &[ResourceCost],
    resources: Option<&mut CombatResources>,
    stats: Option<&mut CombatStats>,
    event_queue: &mut CombatEventQueue,
) -> Result<(), AbilityActivationFailure> {
    if costs.is_empty() {
        return Ok(());
    }
    let Some(resources) = resources else {
        return Err(AbilityActivationFailure::MissingResources);
    };
    let mut spent_resolutions = Vec::with_capacity(costs.len());
    for cost in costs {
        let request = ResourceRequest {
            source: Some(caster),
            target: caster,
            resource: cost.resource.clone(),
            operation: ResourceOperation::Spend,
            base_amount: cost.amount,
        };
        let resolution = resources
            .apply_request(request)
            .map_err(|_| AbilityActivationFailure::InsufficientResource(cost.resource.clone()))?;
        spent_resolutions.push(resolution);
    }
    if let (Some(stats), Some(first_cost)) = (stats, costs.first()) {
        if let Some(pool) = resources.pool(&first_cost.resource) {
            stats.resource = pool.current();
        }
    }
    for resolution in spent_resolutions {
        if resolution.effective_amount <= 0.0 {
            continue;
        }
        let event = CombatEventContext {
            trigger: EffectTrigger::OnResourceSpent,
            source: Some(caster),
            target: Some(caster),
            ability: Some(ability.metadata.id.clone()),
            effect: None,
            outcome: Some(CombatEventOutcome::Resource(resolution)),
        };
        if let Err(error) = event_queue.enqueue(event) {
            warn!(
                ability = %ability.metadata.id.as_str(),
                %error,
                "Impossibile accodare l'evento di spesa risorsa dell'abilità."
            );
        }
    }
    Ok(())
}

pub(super) fn enqueue_ability_effects(
    caster: Entity,
    caster_position: Option<Vec3>,
    caster_attributes: &CombatAttributes,
    ability: &AbilityDefinition,
    resolved_target: ResolvedAbilityTarget,
    allowed_triggers: &[EffectTrigger],
    database: &ContentDatabase,
    pending_effects: &mut PendingCombatEffects,
    combatants: &Query<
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
) {
    for effect_id in &ability.effects {
        let Some(definition) = database.effect(effect_id) else {
            warn!(
                ability = %ability.metadata.id.as_str(),
                effect = %effect_id.as_str(),
                "Effetto collegato all'abilità non registrato nel database."
            );
            continue;
        };
        if !allowed_triggers.contains(&definition.trigger) {
            continue;
        }
        let selection = match &definition.target {
            EffectTarget::Caster => EffectTargetSelection::Caster,
            EffectTarget::SelectedTarget => {
                let Some(target_entity) = resolved_target.entity else {
                    warn!(
                        ability = %ability.metadata.id.as_str(),
                        effect = %effect_id.as_str(),
                        "Effetto SelectedTarget su abilità senza entità bersaglio."
                    );
                    continue;
                };
                EffectTargetSelection::Selected(target_entity)
            }
            EffectTarget::AlliesInRadius { .. }
            | EffectTarget::EnemiesInRadius { .. }
            | EffectTarget::UnitsInRadius { .. } => {
                let Some(center) = resolved_target.location.or(caster_position) else {
                    warn!(
                        ability = %ability.metadata.id.as_str(),
                        effect = %effect_id.as_str(),
                        "Centro dell'area mancante per l'effetto ad area dell'abilità."
                    );
                    continue;
                };
                match acquire_area_targets_from_world_at_center(
                    &definition.target,
                    caster,
                    center,
                    combatants,
                ) {
                    Ok(selection) => selection,
                    Err(error) => {
                        warn!(
                            ability = %ability.metadata.id.as_str(),
                            effect = %effect_id.as_str(),
                            error = ?error,
                            "Acquisizione bersagli ad area fallita per l'abilità."
                        );
                        continue;
                    }
                }
            }
        };
        if let Err(error) = pending_effects.resolve_and_enqueue_from_database(
            database,
            effect_id,
            Some(caster),
            selection,
            caster_attributes,
        ) {
            warn!(
                ability = %ability.metadata.id.as_str(),
                effect = %effect_id.as_str(),
                %error,
                "Impossibile risolvere e accodare l'effetto dell'abilità."
            );
        }
    }
}

pub(super) fn emit_ability_cast_events(
    caster: Entity,
    ability: &AbilityDefinition,
    resolved_target: ResolvedAbilityTarget,
    event_queue: &mut CombatEventQueue,
) {
    let cast_event = CombatEventContext {
        trigger: EffectTrigger::OnCast,
        source: Some(caster),
        target: resolved_target.entity,
        ability: Some(ability.metadata.id.clone()),
        effect: None,
        outcome: None,
    };
    if let Err(error) = event_queue.enqueue(cast_event) {
        warn!(
            ability = %ability.metadata.id.as_str(),
            %error,
            "Impossibile accodare l'evento OnCast dell'abilità."
        );
    }

    if let Some(target_entity) = resolved_target.entity {
        let hit_event = CombatEventContext {
            trigger: EffectTrigger::OnHit,
            source: Some(caster),
            target: Some(target_entity),
            ability: Some(ability.metadata.id.clone()),
            effect: None,
            outcome: None,
        };
        if let Err(error) = event_queue.enqueue(hit_event) {
            warn!(
                ability = %ability.metadata.id.as_str(),
                %error,
                "Impossibile accodare l'evento OnHit dell'abilità."
            );
        }
    }
}
