use std::collections::HashSet;

use bevy::prelude::*;

use crate::character::CharacterBuild;
use crate::combat::CombatEffectSubscriptions;
use crate::content::{AbilityActivation, ContentDatabase, ContentId};

use super::state::{AppliedPassiveSubscriptions, KnownAbilities};
use super::validation::validate_known_and_requirements;

pub(in crate::combat) fn sync_passive_ability_subscriptions_system(
    mut commands: Commands,
    database: Option<Res<ContentDatabase>>,
    mut query: Query<(
        Entity,
        &KnownAbilities,
        Option<&CharacterBuild>,
        Option<&mut CombatEffectSubscriptions>,
        Option<&mut AppliedPassiveSubscriptions>,
    )>,
) {
    let Some(database) = database.as_deref() else {
        return;
    };

    for (entity, known, build, subscriptions, applied) in &mut query {
        let desired = collect_desired_passive_effects(database, known, build);

        match (subscriptions, applied) {
            (Some(mut subscriptions), Some(mut applied)) => {
                if applied.effects() == desired.as_slice() {
                    continue;
                }
                reconcile_subscriptions(&mut subscriptions, &mut applied, desired);
            }
            (Some(mut subscriptions), None) => {
                let mut new_applied = AppliedPassiveSubscriptions::default();
                reconcile_subscriptions(&mut subscriptions, &mut new_applied, desired);
                commands.entity(entity).insert(new_applied);
            }
            (None, existing_applied) => {
                if desired.is_empty() && existing_applied.is_none() {
                    continue;
                }
                let mut subscriptions = CombatEffectSubscriptions::default();
                let mut new_applied = AppliedPassiveSubscriptions::default();
                reconcile_subscriptions(&mut subscriptions, &mut new_applied, desired);
                commands.entity(entity).insert((subscriptions, new_applied));
            }
        }
    }
}

fn collect_desired_passive_effects(
    database: &ContentDatabase,
    known: &KnownAbilities,
    build: Option<&CharacterBuild>,
) -> Vec<ContentId> {
    let mut desired = Vec::new();
    let mut seen = HashSet::new();

    for ability_id in known.iter() {
        let Some(ability) = database.ability(ability_id) else {
            continue;
        };
        if !matches!(ability.activation, AbilityActivation::Passive) {
            continue;
        }
        if validate_known_and_requirements(ability, Some(known), build, true).is_err() {
            continue;
        }
        for effect_id in &ability.effects {
            if database.effect(effect_id).is_some() && seen.insert(effect_id.clone()) {
                desired.push(effect_id.clone());
            }
        }
    }

    desired
}

fn reconcile_subscriptions(
    subscriptions: &mut CombatEffectSubscriptions,
    applied: &mut AppliedPassiveSubscriptions,
    desired: Vec<ContentId>,
) {
    let desired_set: HashSet<&ContentId> = desired.iter().collect();
    for previous in applied.effects() {
        if !desired_set.contains(previous) {
            subscriptions.unsubscribe(previous);
        }
    }
    for effect in &desired {
        subscriptions.subscribe(effect.clone());
    }
    applied.replace(desired);
}
