use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::character::CharacterBuild;
use crate::player::{Character, FellowshipRole, PlayerId};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FellowshipLootMode {
    #[default]
    FreeForAll,
    RoundRobin,
    NeedBeforeGreed,
    MasterLooter {
        master: PlayerId,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FellowshipPartySummary {
    pub total_members: usize,
    pub tanks: usize,
    pub healers: usize,
    pub dps: usize,
    pub all_ready: bool,
    pub is_solo: bool,
}

#[derive(Resource, Default)]
pub struct Fellowship {
    pub(super) members: HashMap<PlayerId, Entity>,
    pub(super) roles: HashMap<PlayerId, FellowshipRole>,
    pub(super) ready_states: HashMap<PlayerId, bool>,
    pub(super) duplicate_ids: HashSet<PlayerId>,
    pub(super) leader: Option<PlayerId>,
    pub(super) loot_mode: FellowshipLootMode,
}

impl Fellowship {
    pub fn get_member(&self, player_id: PlayerId) -> Option<Entity> {
        self.members.get(&player_id).copied()
    }

    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    pub fn contains(&self, player_id: PlayerId) -> bool {
        self.members.contains_key(&player_id)
    }

    pub fn members(&self) -> impl Iterator<Item = (PlayerId, Entity)> + '_ {
        self.members
            .iter()
            .map(|(player_id, entity)| (*player_id, *entity))
    }

    pub fn has_duplicate_ids(&self) -> bool {
        !self.duplicate_ids.is_empty()
    }

    pub fn leader(&self) -> Option<PlayerId> {
        self.leader
    }

    pub fn loot_mode(&self) -> FellowshipLootMode {
        self.loot_mode
    }

    pub fn role_of(&self, player_id: PlayerId) -> Option<FellowshipRole> {
        self.roles.get(&player_id).copied()
    }

    pub fn is_ready(&self, player_id: PlayerId) -> bool {
        self.ready_states.get(&player_id).copied().unwrap_or(false)
    }

    pub fn party_summary(&self) -> FellowshipPartySummary {
        let mut tanks = 0;
        let mut healers = 0;
        let mut dps = 0;
        for player_id in self.members.keys() {
            match self.roles.get(player_id) {
                Some(FellowshipRole::Tank) => tanks += 1,
                Some(FellowshipRole::Healer) => healers += 1,
                Some(FellowshipRole::Dps) | None => dps += 1,
            }
        }
        let all_ready = !self.members.is_empty()
            && self
                .members
                .keys()
                .all(|id| self.ready_states.get(id).copied().unwrap_or(false));
        FellowshipPartySummary {
            total_members: self.members.len(),
            tanks,
            healers,
            dps,
            all_ready,
            is_solo: self.members.len() <= 1,
        }
    }

    pub(super) fn ensure_leader(&mut self) {
        if let Some(leader) = self.leader {
            if self.members.contains_key(&leader) {
                return;
            }
        }
        self.leader = self.members.keys().min_by_key(|id| id.0).copied();
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct JoinFellowship {
    pub player_id: PlayerId,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeaveFellowship {
    pub player_id: PlayerId,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetFellowshipLeader {
    pub player_id: PlayerId,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetFellowshipLootMode {
    pub requester: PlayerId,
    pub mode: FellowshipLootMode,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetPlayerRoleRequest {
    pub player_id: PlayerId,
    pub role: FellowshipRole,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StartReadyCheck;

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetReadyState {
    pub player_id: PlayerId,
    pub ready: bool,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadyCheckOutcome {
    pub all_ready: bool,
    pub ready_count: usize,
    pub total_members: usize,
}

pub(super) fn register_new_members(
    new_players: Query<
        (Entity, &PlayerId, &CharacterBuild, Option<&FellowshipRole>),
        (
            With<Character>,
            Or<(
                Added<Character>,
                Added<PlayerId>,
                Added<CharacterBuild>,
                Added<FellowshipRole>,
            )>,
        ),
    >,
    all_players: Query<(Entity, &PlayerId, &CharacterBuild), With<Character>>,
    mut fellowship: ResMut<Fellowship>,
) {
    for (entity, player_id, build, role) in &new_players {
        if !build.is_valid() {
            fellowship.members.remove(player_id);
            fellowship.roles.remove(player_id);
            fellowship.ready_states.remove(player_id);

            warn!(
                "PlayerId {:?} non registrato: configurazione razza-classe non valida.",
                player_id
            );

            continue;
        }

        let matching_entities: Vec<Entity> = all_players
            .iter()
            .filter(|(_, active_id, _)| **active_id == *player_id)
            .map(|(active_entity, _, _)| active_entity)
            .take(2)
            .collect();

        if matching_entities.len() == 1 {
            if !fellowship.duplicate_ids.contains(player_id) {
                fellowship.members.insert(*player_id, entity);
                if let Some(role) = role {
                    fellowship.roles.insert(*player_id, *role);
                }
                fellowship.ready_states.entry(*player_id).or_insert(false);
                fellowship.ensure_leader();
            }
        } else {
            fellowship.members.remove(player_id);
            fellowship.roles.remove(player_id);
            fellowship.ready_states.remove(player_id);
            fellowship.duplicate_ids.insert(*player_id);

            warn!(
                "PlayerId duplicato rilevato: {:?}. Registrazione rifiutata.",
                player_id
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn process_membership_requests(
    mut join_messages: MessageReader<JoinFellowship>,
    mut leave_messages: MessageReader<LeaveFellowship>,
    mut leader_messages: MessageReader<SetFellowshipLeader>,
    mut loot_mode_messages: MessageReader<SetFellowshipLootMode>,
    mut role_messages: MessageReader<SetPlayerRoleRequest>,
    mut start_ready_messages: MessageReader<StartReadyCheck>,
    mut set_ready_messages: MessageReader<SetReadyState>,
    mut ready_outcomes: MessageWriter<ReadyCheckOutcome>,
    mut player_query: Query<
        (
            Entity,
            &PlayerId,
            &CharacterBuild,
            Option<&mut FellowshipRole>,
        ),
        With<Character>,
    >,
    mut fellowship: ResMut<Fellowship>,
) {
    for message in join_messages.read() {
        let matching_players: Vec<(Entity, CharacterBuild, Option<FellowshipRole>)> = player_query
            .iter()
            .filter(|(_, player_id, _, _)| **player_id == message.player_id)
            .map(|(entity, _, build, role)| (entity, *build, role.copied()))
            .take(2)
            .collect();

        if matching_players.len() != 1 {
            if matching_players.len() > 1 {
                fellowship.members.remove(&message.player_id);
                fellowship.duplicate_ids.insert(message.player_id);
            }

            warn!(
                "Impossibile aggiungere PlayerId {:?}: personaggio inesistente o identificativo duplicato.",
                message.player_id
            );

            continue;
        }

        if fellowship.duplicate_ids.contains(&message.player_id) {
            warn!(
                "Impossibile aggiungere PlayerId {:?}: identificativo in conflitto.",
                message.player_id
            );

            continue;
        }

        let (entity, build, role) = matching_players[0];

        if !build.is_valid() {
            warn!(
                "Impossibile aggiungere PlayerId {:?}: configurazione razza-classe non valida.",
                message.player_id
            );

            continue;
        }

        fellowship.members.insert(message.player_id, entity);
        if let Some(role) = role {
            fellowship.roles.insert(message.player_id, role);
        }
        fellowship
            .ready_states
            .entry(message.player_id)
            .or_insert(false);
        fellowship.ensure_leader();

        info!("PlayerId {:?} aggiunto alla Fellowship.", message.player_id);
    }

    for message in leave_messages.read() {
        if fellowship.members.remove(&message.player_id).is_some() {
            fellowship.roles.remove(&message.player_id);
            fellowship.ready_states.remove(&message.player_id);
            fellowship.ensure_leader();
            info!("PlayerId {:?} uscito dalla Fellowship.", message.player_id);
        }
    }

    for message in leader_messages.read() {
        if fellowship.members.contains_key(&message.player_id) {
            fellowship.leader = Some(message.player_id);
        }
    }

    for message in loot_mode_messages.read() {
        if fellowship.leader == Some(message.requester) {
            fellowship.loot_mode = message.mode;
        }
    }

    for message in role_messages.read() {
        if let Some(&entity) = fellowship.members.get(&message.player_id) {
            fellowship.roles.insert(message.player_id, message.role);
            if let Ok((_, _, _, Some(mut role_comp))) = player_query.get_mut(entity) {
                *role_comp = message.role;
            }
        }
    }

    if start_ready_messages.read().next().is_some() {
        let member_ids: Vec<PlayerId> = fellowship.members.keys().copied().collect();
        for id in member_ids {
            fellowship.ready_states.insert(id, false);
        }
    }

    let mut ready_changed = false;
    for message in set_ready_messages.read() {
        if fellowship.members.contains_key(&message.player_id) {
            fellowship
                .ready_states
                .insert(message.player_id, message.ready);
            ready_changed = true;
        }
    }

    if ready_changed && !fellowship.members.is_empty() {
        let ready_count = fellowship
            .members
            .keys()
            .filter(|id| fellowship.ready_states.get(id).copied().unwrap_or(false))
            .count();
        let total = fellowship.members.len();
        ready_outcomes.write(ReadyCheckOutcome {
            all_ready: ready_count == total,
            ready_count,
            total_members: total,
        });
    }
}

pub(super) fn cleanup_fellowship(
    player_query: Query<
        (Entity, &PlayerId, &CharacterBuild, Option<&FellowshipRole>),
        With<Character>,
    >,
    mut fellowship: ResMut<Fellowship>,
) {
    let mut active_players: HashMap<PlayerId, Vec<(Entity, bool, Option<FellowshipRole>)>> =
        HashMap::new();

    for (entity, player_id, build, role) in &player_query {
        active_players.entry(*player_id).or_default().push((
            entity,
            build.is_valid(),
            role.copied(),
        ));
    }

    let mut duplicate_ids = HashSet::new();

    for (player_id, entities) in &active_players {
        if entities.len() > 1 {
            duplicate_ids.insert(*player_id);
        }
    }

    for player_id in duplicate_ids.difference(&fellowship.duplicate_ids) {
        warn!(
            "PlayerId duplicato rilevato: {:?}. I personaggi con questo identificativo non saranno registrati nella Fellowship.",
            player_id
        );
    }

    fellowship.members.retain(|player_id, entity| {
        active_players
            .get(player_id)
            .map(|entities| entities.len() == 1 && entities[0].0 == *entity && entities[0].1)
            .unwrap_or(false)
    });

    for player_id in &duplicate_ids {
        fellowship.members.remove(player_id);
    }

    let valid_member_ids: HashSet<PlayerId> = fellowship.members.keys().copied().collect();
    fellowship
        .roles
        .retain(|player_id, _| valid_member_ids.contains(player_id));
    for (player_id, entities) in &active_players {
        if valid_member_ids.contains(player_id) {
            if let Some(role) = entities[0].2 {
                fellowship.roles.insert(*player_id, role);
            }
        }
    }
    fellowship
        .ready_states
        .retain(|player_id, _| valid_member_ids.contains(player_id));
    fellowship.ensure_leader();
    fellowship.duplicate_ids = duplicate_ids;
}
