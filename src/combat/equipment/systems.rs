use std::collections::HashMap;

use bevy::prelude::*;

use crate::character::CharacterBuild;
use crate::combat::{
    CombatAttributes, CombatEffectSubscriptions, CombatLevel, DungeonRunEvent, KnownAbilities,
};
use crate::content::{ContentDatabase, ContentId, DungeonDifficulty, LootTableDefinition};
use crate::player::Character;

use super::state::{
    EquipItemRequest, Equipment, EquipmentError, EquipmentOutcome, Inventory, LootAwarded,
    RollLootRequest, UnequipItemRequest,
};

fn next_random_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn difficulty_rank(difficulty: DungeonDifficulty) -> u32 {
    match difficulty {
        DungeonDifficulty::Normal => 1,
        DungeonDifficulty::Heroic => 2,
        DungeonDifficulty::Mythic => 3,
        DungeonDifficulty::MythicPlus { keystone_level } => 3 + u32::from(keystone_level),
        DungeonDifficulty::Ascended => 100,
    }
}

pub fn roll_loot_table(
    table: &LootTableDefinition,
    difficulty: DungeonDifficulty,
    seed: u64,
) -> Vec<(ContentId, u16)> {
    let mut awards: Vec<(ContentId, u16)> = Vec::new();
    for guaranteed in &table.guaranteed_drops {
        awards.push((guaranteed.clone(), 1));
    }

    let current_rank = difficulty_rank(difficulty);
    let eligible: Vec<_> = table
        .entries
        .iter()
        .filter(|entry| {
            entry
                .min_difficulty
                .is_none_or(|min_diff| current_rank >= difficulty_rank(min_diff))
        })
        .collect();

    if eligible.is_empty() {
        return awards;
    }

    let total_weight: f32 = eligible.iter().map(|entry| entry.weight).sum();
    if !total_weight.is_finite() || total_weight <= 0.0 {
        return awards;
    }

    let mut rng_state = seed;
    for _ in 0..table.roll_count {
        let roll_unit = (next_random_u64(&mut rng_state) >> 11) as f64 / ((1_u64 << 53) as f64);
        let mut cursor = (roll_unit as f32) * total_weight;
        let mut chosen = eligible[eligible.len() - 1];
        for candidate in &eligible {
            if cursor <= candidate.weight {
                chosen = candidate;
                break;
            }
            cursor -= candidate.weight;
        }

        let span = chosen.max_quantity.saturating_sub(chosen.min_quantity);
        let quantity = if span == 0 {
            chosen.min_quantity
        } else {
            let offset = (next_random_u64(&mut rng_state) % u64::from(span + 1)) as u16;
            chosen.min_quantity + offset
        };
        awards.push((chosen.item.clone(), quantity));
    }

    awards
}

pub(in crate::combat) fn process_equipment_requests_system(
    database: Option<Res<ContentDatabase>>,
    mut equip_requests: MessageReader<EquipItemRequest>,
    mut unequip_requests: MessageReader<UnequipItemRequest>,
    mut outcomes: MessageWriter<EquipmentOutcome>,
    mut entities: Query<(
        &mut Equipment,
        Option<&mut Inventory>,
        Option<&CombatLevel>,
        Option<&CharacterBuild>,
    )>,
) {
    let equip_batch: Vec<EquipItemRequest> = equip_requests.read().cloned().collect();
    let unequip_batch: Vec<UnequipItemRequest> = unequip_requests.read().copied().collect();

    for req in equip_batch {
        let Some(database) = database.as_deref() else {
            outcomes.write(EquipmentOutcome {
                entity: req.entity,
                slot: req.slot,
                result: Err(EquipmentError::MissingContentDatabase),
            });
            continue;
        };

        let Ok((mut equipment, mut inventory, level, build)) = entities.get_mut(req.entity) else {
            outcomes.write(EquipmentOutcome {
                entity: req.entity,
                slot: req.slot,
                result: Err(EquipmentError::EntityNotFound),
            });
            continue;
        };

        if let Some(inv) = inventory.as_deref() {
            if inv.count_of(&req.item) == 0 {
                outcomes.write(EquipmentOutcome {
                    entity: req.entity,
                    slot: req.slot,
                    result: Err(EquipmentError::NotInInventory),
                });
                continue;
            }
        }

        let level_val = level.map_or(1, CombatLevel::value);
        match equipment.equip(req.slot, req.item.clone(), database, level_val, build) {
            Ok(previous_item) => {
                if let Some(inv) = inventory.as_deref_mut() {
                    let _ = inv.remove_item(&req.item, 1);
                    if let Some(prev) = &previous_item {
                        let _ = inv.add_item(prev.clone(), 1, database);
                    }
                }
                outcomes.write(EquipmentOutcome {
                    entity: req.entity,
                    slot: req.slot,
                    result: Ok(previous_item),
                });
            }
            Err(error) => {
                outcomes.write(EquipmentOutcome {
                    entity: req.entity,
                    slot: req.slot,
                    result: Err(error),
                });
            }
        }
    }

    for req in unequip_batch {
        let Ok((mut equipment, mut inventory, _, _)) = entities.get_mut(req.entity) else {
            outcomes.write(EquipmentOutcome {
                entity: req.entity,
                slot: req.slot,
                result: Err(EquipmentError::EntityNotFound),
            });
            continue;
        };

        let removed = equipment.unequip(req.slot);
        if let (Some(item), Some(inv), Some(database)) = (
            removed.as_ref(),
            inventory.as_deref_mut(),
            database.as_deref(),
        ) {
            let _ = inv.add_item(item.clone(), 1, database);
        }
        outcomes.write(EquipmentOutcome {
            entity: req.entity,
            slot: req.slot,
            result: Ok(removed),
        });
    }
}

#[allow(clippy::type_complexity)]
pub(in crate::combat) fn sync_equipment_stats_and_abilities_system(
    database: Option<Res<ContentDatabase>>,
    mut query: Query<(
        &mut Equipment,
        Option<&mut CombatAttributes>,
        Option<&mut CombatEffectSubscriptions>,
        Option<&mut KnownAbilities>,
    )>,
) {
    let Some(database) = database.as_deref() else {
        return;
    };

    for (mut equipment, mut attributes, mut subscriptions, mut known_abilities) in &mut query {
        let mut desired_modifiers: HashMap<ContentId, f32> = HashMap::new();
        let mut desired_effects: Vec<ContentId> = Vec::new();
        let mut desired_abilities: Vec<ContentId> = Vec::new();

        for (_, item_id) in equipment.iter() {
            let Some(item) = database.item(item_id) else {
                continue;
            };
            for (stat, amount) in item.total_modifiers() {
                *desired_modifiers.entry(stat).or_insert(0.0) += amount;
            }
            for effect in &item.passive_effects {
                if !desired_effects.contains(effect) {
                    desired_effects.push(effect.clone());
                }
            }
            for ability in &item.granted_abilities {
                if !desired_abilities.contains(ability) {
                    desired_abilities.push(ability.clone());
                }
            }
        }

        if let Some(attributes) = attributes.as_deref_mut() {
            let mut all_stats: Vec<ContentId> =
                equipment.applied_modifiers.keys().cloned().collect();
            for stat in desired_modifiers.keys() {
                if !all_stats.contains(stat) {
                    all_stats.push(stat.clone());
                }
            }
            for stat in all_stats {
                let prev = equipment
                    .applied_modifiers
                    .get(&stat)
                    .copied()
                    .unwrap_or(0.0);
                let next = desired_modifiers.get(&stat).copied().unwrap_or(0.0);
                let delta = next - prev;
                if delta != 0.0 {
                    let current = attributes.value(&stat);
                    let updated = current + delta;
                    let _ = attributes.set(stat, updated);
                }
            }
        }
        equipment.applied_modifiers = desired_modifiers;

        if let Some(subscriptions) = subscriptions.as_deref_mut() {
            let previous_effects = std::mem::take(&mut equipment.applied_effects);
            for old_effect in previous_effects {
                if !desired_effects.contains(&old_effect) {
                    subscriptions.unsubscribe(&old_effect);
                }
            }
            for effect in &desired_effects {
                subscriptions.subscribe(effect.clone());
            }
        }
        equipment.applied_effects = desired_effects;

        if let Some(known) = known_abilities.as_deref_mut() {
            let previous_abilities = std::mem::take(&mut equipment.applied_abilities);
            for old_ability in previous_abilities {
                if !desired_abilities.contains(&old_ability) {
                    known.forget(&old_ability);
                }
            }
            for ability in &desired_abilities {
                known.learn(ability.clone());
            }
        }
        equipment.applied_abilities = desired_abilities;
    }
}

pub(in crate::combat) fn process_loot_rolls_system(
    database: Option<Res<ContentDatabase>>,
    mut roll_requests: MessageReader<RollLootRequest>,
    mut dungeon_events: MessageReader<DungeonRunEvent>,
    mut awarded_events: MessageWriter<LootAwarded>,
    mut inventories: Query<(Entity, Option<&mut Inventory>), With<Character>>,
) {
    let Some(database) = database.as_deref() else {
        roll_requests.clear();
        dungeon_events.clear();
        return;
    };

    for req in roll_requests.read() {
        let Some(table) = database.loot_table(&req.loot_table) else {
            continue;
        };
        let rolled = roll_loot_table(table, req.difficulty, req.seed);
        if let Ok((_, Some(mut inventory))) = inventories.get_mut(req.recipient) {
            for (item, qty) in &rolled {
                let _ = inventory.add_item(item.clone(), *qty, database);
            }
        }
        awarded_events.write(LootAwarded {
            recipient: req.recipient,
            loot_table: req.loot_table.clone(),
            items: rolled,
        });
    }

    let completed_dungeons: Vec<(ContentId, DungeonDifficulty)> = dungeon_events
        .read()
        .filter_map(|event| match event {
            DungeonRunEvent::DungeonCompleted {
                dungeon_id,
                difficulty,
            } => Some((dungeon_id.clone(), *difficulty)),
            _ => None,
        })
        .collect();

    for (index, (dungeon_id, difficulty)) in completed_dungeons.iter().enumerate() {
        for table in database
            .loot_tables()
            .filter(|table| table.dungeon_reward.as_ref() == Some(dungeon_id))
        {
            for (player_index, (player_entity, mut inventory)) in inventories.iter_mut().enumerate()
            {
                let seed = ((index as u64 + 1) * 0x9E37_79B9) ^ (player_index as u64 + 17);
                let rolled = roll_loot_table(table, *difficulty, seed);
                if let Some(inv) = inventory.as_deref_mut() {
                    for (item, qty) in &rolled {
                        let _ = inv.add_item(item.clone(), *qty, database);
                    }
                }
                awarded_events.write(LootAwarded {
                    recipient: player_entity,
                    loot_table: table.metadata.id.clone(),
                    items: rolled,
                });
            }
        }
    }
}
