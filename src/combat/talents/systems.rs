use std::collections::HashSet;

use bevy::prelude::*;

use crate::character::CharacterBuild;
use crate::combat::{CombatEffectSubscriptions, CombatLevel, KnownAbilities};
use crate::content::{ContentDatabase, ContentId};

use super::state::{
    AllocateTalentPointRequest, AppliedTalentState, DeallocateTalentPointRequest,
    ResetTalentsRequest, TalentAllocation, TalentAllocationError, TalentAllocationOutcome,
};

#[allow(clippy::type_complexity)]
pub(in crate::combat) fn process_talent_requests_system(
    database: Option<Res<ContentDatabase>>,
    mut allocate_requests: MessageReader<AllocateTalentPointRequest>,
    mut deallocate_requests: MessageReader<DeallocateTalentPointRequest>,
    mut reset_requests: MessageReader<ResetTalentsRequest>,
    mut outcomes: MessageWriter<TalentAllocationOutcome>,
    mut query: Query<(
        &mut TalentAllocation,
        Option<&CharacterBuild>,
        Option<&CombatLevel>,
    )>,
) {
    let allocates: Vec<AllocateTalentPointRequest> = allocate_requests.read().cloned().collect();
    let deallocates: Vec<DeallocateTalentPointRequest> =
        deallocate_requests.read().cloned().collect();
    let resets: Vec<ResetTalentsRequest> = reset_requests.read().copied().collect();

    if allocates.is_empty() && deallocates.is_empty() && resets.is_empty() {
        return;
    }

    for reset in resets {
        if let Ok((mut allocation, _, _)) = query.get_mut(reset.entity) {
            allocation.reset_all();
        }
    }

    let Some(database) = database.as_deref() else {
        for req in allocates {
            outcomes.write(TalentAllocationOutcome {
                entity: req.entity,
                talent: req.talent,
                result: Err(TalentAllocationError::MissingContentDatabase),
            });
        }
        for req in deallocates {
            outcomes.write(TalentAllocationOutcome {
                entity: req.entity,
                talent: req.talent,
                result: Err(TalentAllocationError::MissingContentDatabase),
            });
        }
        return;
    };

    for req in deallocates {
        let Ok((mut allocation, _, _)) = query.get_mut(req.entity) else {
            outcomes.write(TalentAllocationOutcome {
                entity: req.entity,
                talent: req.talent,
                result: Err(TalentAllocationError::EntityNotFound),
            });
            continue;
        };
        let result = allocation.deallocate_point(&req.talent, database);
        outcomes.write(TalentAllocationOutcome {
            entity: req.entity,
            talent: req.talent,
            result,
        });
    }

    for req in allocates {
        let Ok((mut allocation, build, level)) = query.get_mut(req.entity) else {
            outcomes.write(TalentAllocationOutcome {
                entity: req.entity,
                talent: req.talent,
                result: Err(TalentAllocationError::EntityNotFound),
            });
            continue;
        };
        let result = allocation.allocate_point(
            &req.talent,
            database,
            build.map(|b| b.class),
            level.map(CombatLevel::value),
        );
        outcomes.write(TalentAllocationOutcome {
            entity: req.entity,
            talent: req.talent,
            result,
        });
    }
}

#[allow(clippy::type_complexity)]
pub(in crate::combat) fn sync_talent_effects_and_unlocks_system(
    mut commands: Commands,
    database: Option<Res<ContentDatabase>>,
    mut query: Query<(
        Entity,
        &TalentAllocation,
        Option<&mut CombatEffectSubscriptions>,
        Option<&mut KnownAbilities>,
        Option<&mut AppliedTalentState>,
    )>,
) {
    let Some(database) = database.as_deref() else {
        return;
    };

    for (entity, allocation, subscriptions, known_abilities, applied) in &mut query {
        let desired_effects = allocation.active_effects(database);
        let desired_unlocks = allocation.unlocked_abilities(database);

        if let Some(ref applied) = applied {
            if applied.effects() == desired_effects.as_slice()
                && applied.unlocked_abilities() == desired_unlocks.as_slice()
            {
                continue;
            }
        } else if desired_effects.is_empty() && desired_unlocks.is_empty() {
            continue;
        }

        let previous_effects = applied
            .as_deref()
            .map(AppliedTalentState::effects)
            .unwrap_or(&[]);
        let previous_unlocks = applied
            .as_deref()
            .map(AppliedTalentState::unlocked_abilities)
            .unwrap_or(&[]);

        match subscriptions {
            Some(mut subscriptions) => {
                reconcile_effect_subscriptions(
                    &mut subscriptions,
                    previous_effects,
                    &desired_effects,
                );
            }
            None if !desired_effects.is_empty() => {
                let mut subscriptions = CombatEffectSubscriptions::default();
                reconcile_effect_subscriptions(
                    &mut subscriptions,
                    previous_effects,
                    &desired_effects,
                );
                commands.entity(entity).insert(subscriptions);
            }
            _ => {}
        }

        match known_abilities {
            Some(mut known) => {
                reconcile_unlocked_abilities(&mut known, previous_unlocks, &desired_unlocks);
            }
            None if !desired_unlocks.is_empty() => {
                let mut known = KnownAbilities::default();
                reconcile_unlocked_abilities(&mut known, previous_unlocks, &desired_unlocks);
                commands.entity(entity).insert(known);
            }
            _ => {}
        }

        if let Some(mut applied) = applied {
            applied.replace(desired_effects, desired_unlocks);
        } else {
            let mut new_applied = AppliedTalentState::default();
            new_applied.replace(desired_effects, desired_unlocks);
            commands.entity(entity).insert(new_applied);
        }
    }
}

fn reconcile_effect_subscriptions(
    subscriptions: &mut CombatEffectSubscriptions,
    previous: &[ContentId],
    desired: &[ContentId],
) {
    let desired_set: HashSet<&ContentId> = desired.iter().collect();
    for old_effect in previous {
        if !desired_set.contains(old_effect) {
            subscriptions.unsubscribe(old_effect);
        }
    }
    for new_effect in desired {
        subscriptions.subscribe(new_effect.clone());
    }
}

fn reconcile_unlocked_abilities(
    known: &mut KnownAbilities,
    previous: &[ContentId],
    desired: &[ContentId],
) {
    let desired_set: HashSet<&ContentId> = desired.iter().collect();
    for old_ability in previous {
        if !desired_set.contains(old_ability) {
            known.forget(old_ability);
        }
    }
    for new_ability in desired {
        known.learn(new_ability.clone());
    }
}
