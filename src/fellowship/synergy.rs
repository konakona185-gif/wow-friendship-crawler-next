use std::collections::HashMap;

use bevy::prelude::*;

use crate::combat::{CombatAttributes, CombatStats, HealthPool, StartDungeonRunRequest};
use crate::content::{ContentDatabase, ContentId, DungeonDifficulty};
use crate::player::{Character, FellowshipRole, PlayerId};

use super::party::Fellowship;

pub const FELLOWSHIP_SYNERGY_RANGE: f32 = 40.0;

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct FellowshipSynergyBonus {
    applied_modifiers: HashMap<ContentId, f32>,
}

impl FellowshipSynergyBonus {
    pub fn bonus(&self, stat: &ContentId) -> f32 {
        self.applied_modifiers.get(stat).copied().unwrap_or(0.0)
    }
}

#[derive(Message, Clone, Debug, PartialEq)]
pub struct QueueSharedDungeonRequest {
    pub initiator: PlayerId,
    pub dungeon_id: ContentId,
    pub difficulty: DungeonDifficulty,
    pub origin: Vec3,
    pub require_ready_check: bool,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum SharedDungeonOutcome {
    Launched {
        dungeon_id: ContentId,
        difficulty: DungeonDifficulty,
        party_size: usize,
    },
    Rejected {
        dungeon_id: ContentId,
        reason: String,
    },
}

#[allow(clippy::type_complexity)]
pub(super) fn sync_fellowship_synergy_system(
    mut commands: Commands,
    database: Option<Res<ContentDatabase>>,
    fellowship: Res<Fellowship>,
    mut members: Query<
        (
            Entity,
            &PlayerId,
            &Transform,
            Option<&FellowshipRole>,
            Option<&HealthPool>,
            Option<&CombatStats>,
            Option<&mut CombatAttributes>,
            Option<&mut FellowshipSynergyBonus>,
        ),
        With<Character>,
    >,
) {
    let Ok(armor_id) = ContentId::new("classic_1_12_1:stat.armor") else {
        return;
    };
    let Ok(attack_power_id) = ContentId::new("classic_1_12_1:stat.attack_power") else {
        return;
    };
    let Ok(healing_power_id) = ContentId::new("classic_1_12_1:stat.healing_power") else {
        return;
    };

    let has_registered_stats = database.as_deref().is_some_and(|db| {
        db.combat_attribute(&armor_id).is_some()
            && db.combat_attribute(&attack_power_id).is_some()
            && db.combat_attribute(&healing_power_id).is_some()
    });

    if (!has_registered_stats || fellowship.member_count() < 2)
        && members
            .iter()
            .all(|(_, _, _, _, _, _, _, bonus)| bonus.is_none())
    {
        return;
    }

    let snapshots: Vec<(Entity, Vec3, FellowshipRole)> =
        if has_registered_stats && fellowship.member_count() >= 2 {
            members
                .iter()
                .filter_map(|(entity, player_id, transform, role, pool, stats, _, _)| {
                    if !fellowship.contains(*player_id) {
                        return None;
                    }
                    let alive = pool
                        .map(HealthPool::current)
                        .or_else(|| stats.map(|s| s.current_health))
                        .is_some_and(|hp| hp > 0.0);
                    if !alive {
                        return None;
                    }
                    Some((
                        entity,
                        transform.translation,
                        role.copied().unwrap_or(FellowshipRole::Dps),
                    ))
                })
                .collect()
        } else {
            Vec::new()
        };

    let range_sq = FELLOWSHIP_SYNERGY_RANGE * FELLOWSHIP_SYNERGY_RANGE;

    for (entity, player_id, transform, _, _, _, mut attributes, synergy_comp) in &mut members {
        let mut desired: HashMap<ContentId, f32> = HashMap::new();

        if !snapshots.is_empty() && fellowship.contains(*player_id) {
            let mut nearby_tank = false;
            let mut nearby_healer = false;
            let mut nearby_dps_count = 0_u32;

            for (other_entity, other_pos, other_role) in &snapshots {
                if *other_entity == entity {
                    continue;
                }
                if transform.translation.distance_squared(*other_pos) <= range_sq {
                    match other_role {
                        FellowshipRole::Tank => nearby_tank = true,
                        FellowshipRole::Healer => nearby_healer = true,
                        FellowshipRole::Dps => nearby_dps_count += 1,
                    }
                }
            }

            if nearby_tank {
                desired.insert(armor_id.clone(), 50.0);
            }
            if nearby_healer {
                desired.insert(healing_power_id.clone(), 15.0);
            }
            if nearby_dps_count > 0 {
                let capped = (nearby_dps_count.min(3) as f32) * 10.0;
                desired.insert(attack_power_id.clone(), capped);
            }
        }

        let Some(mut synergy_bonus) = synergy_comp else {
            if !desired.is_empty() {
                if let Some(attributes) = attributes.as_deref_mut() {
                    for (stat, amount) in &desired {
                        let updated = attributes.value(stat) + *amount;
                        let _ = attributes.set(stat.clone(), updated);
                    }
                }
                commands.entity(entity).insert(FellowshipSynergyBonus {
                    applied_modifiers: desired,
                });
            }
            continue;
        };

        if let Some(attributes) = attributes.as_deref_mut() {
            let mut all_stats: Vec<ContentId> =
                synergy_bonus.applied_modifiers.keys().cloned().collect();
            for stat in desired.keys() {
                if !all_stats.contains(stat) {
                    all_stats.push(stat.clone());
                }
            }
            for stat in all_stats {
                let prev = synergy_bonus
                    .applied_modifiers
                    .get(&stat)
                    .copied()
                    .unwrap_or(0.0);
                let next = desired.get(&stat).copied().unwrap_or(0.0);
                let delta = next - prev;
                if delta != 0.0 {
                    let next_value = attributes.value(&stat) + delta;
                    let _ = attributes.set(stat, next_value);
                }
            }
        }

        synergy_bonus.applied_modifiers = desired;
    }
}

pub(super) fn process_shared_dungeon_requests(
    database: Option<Res<ContentDatabase>>,
    fellowship: Res<Fellowship>,
    mut requests: MessageReader<QueueSharedDungeonRequest>,
    mut outcomes: MessageWriter<SharedDungeonOutcome>,
    mut start_dungeon_writer: MessageWriter<StartDungeonRunRequest>,
) {
    for req in requests.read() {
        let Some(database) = database.as_deref() else {
            outcomes.write(SharedDungeonOutcome::Rejected {
                dungeon_id: req.dungeon_id.clone(),
                reason: "ContentDatabase non disponibile".to_string(),
            });
            continue;
        };

        let Some(dungeon) = database.dungeon(&req.dungeon_id) else {
            outcomes.write(SharedDungeonOutcome::Rejected {
                dungeon_id: req.dungeon_id.clone(),
                reason: "Dungeon non registrato nel database".to_string(),
            });
            continue;
        };

        if !dungeon.supported_difficulties.contains(&req.difficulty) {
            outcomes.write(SharedDungeonOutcome::Rejected {
                dungeon_id: req.dungeon_id.clone(),
                reason: "Difficoltà non supportata dal dungeon".to_string(),
            });
            continue;
        }

        let summary = fellowship.party_summary();
        let party_size = summary.total_members.max(1);

        if party_size < usize::from(dungeon.min_players)
            || party_size > usize::from(dungeon.max_players)
        {
            outcomes.write(SharedDungeonOutcome::Rejected {
                dungeon_id: req.dungeon_id.clone(),
                reason: format!(
                    "Dimensione gruppo ({party_size}) fuori dall'intervallo consentito ({}..={})",
                    dungeon.min_players, dungeon.max_players
                ),
            });
            continue;
        }

        if !summary.is_solo && fellowship.leader() != Some(req.initiator) {
            outcomes.write(SharedDungeonOutcome::Rejected {
                dungeon_id: req.dungeon_id.clone(),
                reason: "Solo il leader della Fellowship può avviare un dungeon condiviso"
                    .to_string(),
            });
            continue;
        }

        if req.require_ready_check && !summary.is_solo && !summary.all_ready {
            outcomes.write(SharedDungeonOutcome::Rejected {
                dungeon_id: req.dungeon_id.clone(),
                reason: "Non tutti i membri della Fellowship sono pronti".to_string(),
            });
            continue;
        }

        start_dungeon_writer.write(StartDungeonRunRequest {
            dungeon_id: req.dungeon_id.clone(),
            difficulty: req.difficulty,
            origin: req.origin,
        });

        outcomes.write(SharedDungeonOutcome::Launched {
            dungeon_id: req.dungeon_id.clone(),
            difficulty: req.difficulty,
            party_size,
        });
    }
}
