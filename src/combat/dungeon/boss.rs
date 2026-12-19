use bevy::prelude::*;

use crate::combat::effects::acquire_area_targets_from_world;
use crate::combat::{
    AllySummon, Character, CombatAttributes, CombatStats, EffectTargetSelection, Enemy, EnemyAi,
    HealthPool, PendingCombatEffects,
};
use crate::content::{BossPhaseDefinition, ContentDatabase, EffectTarget};

#[derive(Component, Clone, Debug, PartialEq)]
pub struct BossEncounterState {
    pub current_phase: u8,
    pub base_damage_multiplier: f32,
    pub phase_damage_multiplier: f32,
    pub phases: Vec<BossPhaseDefinition>,
    pub triggered_phases: Vec<u8>,
}

impl BossEncounterState {
    pub fn new(base_damage_multiplier: f32, mut phases: Vec<BossPhaseDefinition>) -> Self {
        phases.sort_by_key(|phase| phase.phase);
        Self {
            current_phase: 1,
            base_damage_multiplier: if base_damage_multiplier.is_finite()
                && base_damage_multiplier > 0.0
            {
                base_damage_multiplier
            } else {
                1.0
            },
            phase_damage_multiplier: 1.0,
            phases,
            triggered_phases: Vec::new(),
        }
    }

    pub fn current_damage_multiplier(&self) -> f32 {
        (self.base_damage_multiplier * self.phase_damage_multiplier).max(0.0)
    }

    pub fn reset(&mut self) {
        self.current_phase = 1;
        self.phase_damage_multiplier = 1.0;
        self.triggered_phases.clear();
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct BossPhaseTransitioned {
    pub boss: Entity,
    pub new_phase: u8,
    pub damage_multiplier: f32,
}

#[allow(clippy::type_complexity)]
pub(in crate::combat) fn boss_phase_system(
    database: Option<Res<ContentDatabase>>,
    mut pending_effects: ResMut<PendingCombatEffects>,
    mut phase_events: MessageWriter<BossPhaseTransitioned>,
    mut bosses: Query<
        (
            Entity,
            &mut BossEncounterState,
            Option<&HealthPool>,
            Option<&CombatStats>,
            Option<&EnemyAi>,
            Option<&CombatAttributes>,
        ),
        With<Enemy>,
    >,
    combatants: Query<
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
    let default_attributes = CombatAttributes::default();

    for (boss_entity, mut state, health_pool, stats, enemy_ai, attributes) in &mut bosses {
        if enemy_ai.is_some_and(|ai| ai.returning_home) {
            if state.current_phase != 1 || !state.triggered_phases.is_empty() {
                state.reset();
            }
            continue;
        }

        let (current, max) = if let Some(pool) = health_pool {
            (pool.current(), pool.maximum())
        } else if let Some(stats) = stats {
            (stats.current_health, stats.max_health)
        } else {
            continue;
        };

        if !current.is_finite() || !max.is_finite() || max <= 0.0 || current <= 0.0 {
            continue;
        }

        let health_percent = (current / max) * 100.0;
        let boss_target = enemy_ai.and_then(|ai| ai.target);
        let source_attributes = attributes.unwrap_or(&default_attributes);

        let triggered_indices: Vec<usize> = state
            .phases
            .iter()
            .enumerate()
            .filter(|(_, phase)| {
                !state.triggered_phases.contains(&phase.phase)
                    && health_percent <= phase.health_threshold_percent
            })
            .map(|(idx, _)| idx)
            .collect();

        for idx in triggered_indices {
            let phase_number = state.phases[idx].phase;
            let phase_multiplier = state.phases[idx].damage_multiplier;
            let trigger_effects = state.phases[idx].trigger_effects.clone();

            state.current_phase = phase_number;
            state.phase_damage_multiplier = phase_multiplier;
            state.triggered_phases.push(phase_number);

            if let Some(database) = database.as_deref() {
                for effect_id in &trigger_effects {
                    let Some(definition) = database.effect(effect_id) else {
                        continue;
                    };
                    let selection = match &definition.target {
                        EffectTarget::Caster => EffectTargetSelection::Caster,
                        EffectTarget::SelectedTarget => {
                            let Some(target) = boss_target else {
                                continue;
                            };
                            EffectTargetSelection::Selected(target)
                        }
                        EffectTarget::AlliesInRadius { .. }
                        | EffectTarget::EnemiesInRadius { .. }
                        | EffectTarget::UnitsInRadius { .. } => {
                            match acquire_area_targets_from_world(
                                &definition.target,
                                boss_entity,
                                &combatants,
                            ) {
                                Ok(selection) => selection,
                                Err(_) => continue,
                            }
                        }
                    };
                    if let Err(error) = pending_effects.resolve_and_enqueue_from_database(
                        database,
                        effect_id,
                        Some(boss_entity),
                        selection,
                        source_attributes,
                    ) {
                        warn!(
                            boss = ?boss_entity,
                            effect = %effect_id.as_str(),
                            %error,
                            "Impossibile accodare effetto di transizione fase boss."
                        );
                    }
                }
            }

            phase_events.write(BossPhaseTransitioned {
                boss: boss_entity,
                new_phase: phase_number,
                damage_multiplier: state.current_damage_multiplier(),
            });
        }
    }
}
