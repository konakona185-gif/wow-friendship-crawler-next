use bevy::prelude::*;

use crate::combat::{CombatStats, Enemy, HealthPool};
use crate::content::{ContentDatabase, ContentId, DungeonDefinition, DungeonDifficulty};
use crate::player::Character;

use super::spawner::{spawn_enemy_from_archetype, DungeonEncounterMember};

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct ActiveDungeonRun {
    pub dungeon_id: Option<ContentId>,
    pub difficulty: DungeonDifficulty,
    pub origin: Vec3,
    pub current_encounter_index: usize,
    pub active_encounter_id: Option<String>,
    pub spawned_enemies: Vec<Entity>,
    pub cleared_encounters: Vec<String>,
    pub completed: bool,
}

impl ActiveDungeonRun {
    pub fn is_active(&self) -> bool {
        self.dungeon_id.is_some() && !self.completed
    }
}

#[derive(Message, Clone, Debug, PartialEq)]
pub struct StartDungeonRunRequest {
    pub dungeon_id: ContentId,
    pub difficulty: DungeonDifficulty,
    pub origin: Vec3,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResetDungeonEncounterRequest;

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum DungeonRunEvent {
    Started {
        dungeon_id: ContentId,
        difficulty: DungeonDifficulty,
    },
    EncounterSpawned {
        encounter_id: String,
        enemy_count: usize,
    },
    EncounterCleared {
        encounter_id: String,
    },
    EncounterReset {
        encounter_id: String,
    },
    DungeonCompleted {
        dungeon_id: ContentId,
        difficulty: DungeonDifficulty,
    },
    StartFailed {
        dungeon_id: ContentId,
        reason: String,
    },
}

fn ordered_encounters(dungeon: &DungeonDefinition) -> Vec<&crate::content::DungeonEncounterGroup> {
    let mut encounters: Vec<_> = dungeon.encounters.iter().collect();
    encounters.sort_by(|a, b| {
        a.unlock_order
            .cmp(&b.unlock_order)
            .then_with(|| a.id.cmp(&b.id))
    });
    encounters
}

fn spawn_encounter_by_index(
    commands: &mut Commands,
    database: &ContentDatabase,
    dungeon: &DungeonDefinition,
    index: usize,
    difficulty: DungeonDifficulty,
    origin: Vec3,
) -> Option<(String, Vec<Entity>)> {
    let encounters = ordered_encounters(dungeon);
    let encounter = encounters.get(index)?;
    let mut spawned = Vec::with_capacity(encounter.enemy_spawns.len());
    for enemy_spawn in &encounter.enemy_spawns {
        let pos = origin + Vec3::from_array(enemy_spawn.offset);
        if let Ok(entity) = spawn_enemy_from_archetype(
            commands,
            database,
            &enemy_spawn.archetype,
            pos,
            difficulty,
            Some(DungeonEncounterMember {
                dungeon_id: dungeon.metadata.id.clone(),
                encounter_id: encounter.id.clone(),
            }),
        ) {
            spawned.push(entity);
        }
    }
    Some((encounter.id.clone(), spawned))
}

fn clear_active_enemies(commands: &mut Commands, active_run: &mut ActiveDungeonRun) {
    for enemy_entity in active_run.spawned_enemies.drain(..) {
        commands.entity(enemy_entity).despawn();
    }
}

#[allow(clippy::too_many_arguments)]
pub(in crate::combat) fn dungeon_lifecycle_system(
    mut commands: Commands,
    database: Option<Res<ContentDatabase>>,
    mut active_run: ResMut<ActiveDungeonRun>,
    mut start_requests: MessageReader<StartDungeonRunRequest>,
    mut reset_requests: MessageReader<ResetDungeonEncounterRequest>,
    mut events: MessageWriter<DungeonRunEvent>,
    living_enemies: Query<Entity, With<Enemy>>,
    players: Query<(Option<&HealthPool>, Option<&CombatStats>), With<Character>>,
) {
    let start_batch: Vec<StartDungeonRunRequest> = start_requests.read().cloned().collect();
    let should_reset = reset_requests.read().next().is_some();

    let Some(database) = database.as_deref() else {
        for req in start_batch {
            events.write(DungeonRunEvent::StartFailed {
                dungeon_id: req.dungeon_id,
                reason: "ContentDatabase non disponibile".to_string(),
            });
        }
        return;
    };

    if let Some(request) = start_batch.into_iter().last() {
        let Some(dungeon) = database.dungeon(&request.dungeon_id) else {
            events.write(DungeonRunEvent::StartFailed {
                dungeon_id: request.dungeon_id,
                reason: "Dungeon non registrato nel database".to_string(),
            });
            return;
        };

        if !dungeon.supported_difficulties.contains(&request.difficulty) {
            events.write(DungeonRunEvent::StartFailed {
                dungeon_id: request.dungeon_id,
                reason: "Difficoltà non supportata dal dungeon".to_string(),
            });
            return;
        }

        clear_active_enemies(&mut commands, &mut active_run);

        active_run.dungeon_id = Some(request.dungeon_id.clone());
        active_run.difficulty = request.difficulty;
        active_run.origin = request.origin;
        active_run.current_encounter_index = 0;
        active_run.active_encounter_id = None;
        active_run.cleared_encounters.clear();
        active_run.completed = false;

        events.write(DungeonRunEvent::Started {
            dungeon_id: request.dungeon_id,
            difficulty: request.difficulty,
        });

        if let Some((encounter_id, spawned)) = spawn_encounter_by_index(
            &mut commands,
            database,
            dungeon,
            0,
            request.difficulty,
            request.origin,
        ) {
            let count = spawned.len();
            active_run.active_encounter_id = Some(encounter_id.clone());
            active_run.spawned_enemies = spawned;
            events.write(DungeonRunEvent::EncounterSpawned {
                encounter_id,
                enemy_count: count,
            });
        }
        return;
    }

    let Some(dungeon_id) = active_run.dungeon_id.clone() else {
        return;
    };

    if active_run.completed {
        return;
    }

    let Some(dungeon) = database.dungeon(&dungeon_id) else {
        return;
    };

    let all_players_defeated = !players.is_empty()
        && players.iter().all(|(pool, stats)| {
            pool.map(HealthPool::current)
                .or_else(|| stats.map(|s| s.current_health))
                .is_some_and(|hp| hp <= 0.0)
        });

    if should_reset || all_players_defeated {
        let encounter_index = active_run.current_encounter_index;
        let difficulty = active_run.difficulty;
        let origin = active_run.origin;
        clear_active_enemies(&mut commands, &mut active_run);
        if let Some((encounter_id, spawned)) = spawn_encounter_by_index(
            &mut commands,
            database,
            dungeon,
            encounter_index,
            difficulty,
            origin,
        ) {
            active_run.active_encounter_id = Some(encounter_id.clone());
            active_run.spawned_enemies = spawned;
            events.write(DungeonRunEvent::EncounterReset { encounter_id });
        }
        return;
    }

    active_run
        .spawned_enemies
        .retain(|entity| living_enemies.get(*entity).is_ok());

    if active_run.spawned_enemies.is_empty() {
        if let Some(cleared_id) = active_run.active_encounter_id.take() {
            active_run.cleared_encounters.push(cleared_id.clone());
            events.write(DungeonRunEvent::EncounterCleared {
                encounter_id: cleared_id,
            });
        }

        let next_index = active_run.current_encounter_index + 1;
        let difficulty = active_run.difficulty;
        let origin = active_run.origin;
        if let Some((encounter_id, spawned)) = spawn_encounter_by_index(
            &mut commands,
            database,
            dungeon,
            next_index,
            difficulty,
            origin,
        ) {
            let count = spawned.len();
            active_run.current_encounter_index = next_index;
            active_run.active_encounter_id = Some(encounter_id.clone());
            active_run.spawned_enemies = spawned;
            events.write(DungeonRunEvent::EncounterSpawned {
                encounter_id,
                enemy_count: count,
            });
        } else {
            active_run.completed = true;
            events.write(DungeonRunEvent::DungeonCompleted {
                dungeon_id,
                difficulty,
            });
        }
    }
}
