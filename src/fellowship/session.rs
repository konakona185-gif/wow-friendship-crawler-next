use std::collections::HashMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::character::CharacterBuild;
use crate::combat::{ActiveDungeonRun, CombatStats, HealthPool};
use crate::content::{ContentId, DungeonDifficulty};
use crate::player::{Character, FellowshipRole, PlayerId};

use super::party::{Fellowship, FellowshipLootMode, JoinFellowship, LeaveFellowship};

pub const DEFAULT_DISCONNECT_GRACE_SECONDS: f32 = 120.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NetworkAuthorityRole {
    #[default]
    SinglePlayer,
    HostServer,
    Client,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ConnectionState {
    Connected,
    Disconnected { grace_remaining_seconds: f32 },
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct FellowshipNetworkSession {
    pub authority: NetworkAuthorityRole,
    pub tick: u64,
    pub grace_period_seconds: f32,
    connections: HashMap<PlayerId, ConnectionState>,
}

impl Default for FellowshipNetworkSession {
    fn default() -> Self {
        Self {
            authority: NetworkAuthorityRole::SinglePlayer,
            tick: 0,
            grace_period_seconds: DEFAULT_DISCONNECT_GRACE_SECONDS,
            connections: HashMap::new(),
        }
    }
}

impl FellowshipNetworkSession {
    pub fn with_authority(mut self, authority: NetworkAuthorityRole) -> Self {
        self.authority = authority;
        self
    }

    pub fn is_authoritative(&self) -> bool {
        !matches!(self.authority, NetworkAuthorityRole::Client)
    }

    pub fn connection_state(&self, player_id: PlayerId) -> Option<ConnectionState> {
        self.connections.get(&player_id).copied()
    }

    pub fn connected_count(&self) -> usize {
        self.connections
            .values()
            .filter(|state| matches!(state, ConnectionState::Connected))
            .count()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemberSyncSnapshot {
    pub player_id: PlayerId,
    pub role: FellowshipRole,
    pub build: CharacterBuild,
    pub health_current: f32,
    pub health_max: f32,
    pub position: [f32; 3],
    pub ready: bool,
    pub connected: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FellowshipSyncSnapshot {
    pub tick: u64,
    pub leader: Option<PlayerId>,
    pub loot_mode: FellowshipLootMode,
    pub dungeon_id: Option<ContentId>,
    pub difficulty: DungeonDifficulty,
    pub active_encounter_id: Option<String>,
    pub dungeon_completed: bool,
    pub members: Vec<MemberSyncSnapshot>,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectPlayerRequest {
    pub player_id: PlayerId,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisconnectPlayerRequest {
    pub player_id: PlayerId,
    pub graceful: bool,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReconnectPlayerRequest {
    pub player_id: PlayerId,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RequestSyncSnapshot;

#[derive(Message, Clone, Debug, PartialEq)]
pub struct SnapshotBroadcasted {
    pub snapshot: FellowshipSyncSnapshot,
}

#[derive(Message, Clone, Debug, PartialEq)]
pub struct ApplyAuthoritativeSnapshot {
    pub snapshot: FellowshipSyncSnapshot,
}

#[derive(Message, Clone, Debug, PartialEq)]
pub enum SessionNetworkEvent {
    PlayerConnected(PlayerId),
    PlayerDisconnected {
        player_id: PlayerId,
        grace_seconds: f32,
    },
    PlayerReconnected(PlayerId),
    PlayerTimedOut(PlayerId),
    AuthorityRejected {
        reason: String,
    },
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn process_network_session_system(
    time: Option<Res<Time>>,
    fellowship: Res<Fellowship>,
    active_dungeon: Option<Res<ActiveDungeonRun>>,
    mut session: ResMut<FellowshipNetworkSession>,
    mut connect_requests: MessageReader<ConnectPlayerRequest>,
    mut disconnect_requests: MessageReader<DisconnectPlayerRequest>,
    mut reconnect_requests: MessageReader<ReconnectPlayerRequest>,
    mut snapshot_requests: MessageReader<RequestSyncSnapshot>,
    mut apply_snapshots: MessageReader<ApplyAuthoritativeSnapshot>,
    mut join_writer: MessageWriter<JoinFellowship>,
    mut leave_writer: MessageWriter<LeaveFellowship>,
    mut snapshot_writer: MessageWriter<SnapshotBroadcasted>,
    mut session_events: MessageWriter<SessionNetworkEvent>,
    mut players: Query<
        (
            &PlayerId,
            &CharacterBuild,
            Option<&FellowshipRole>,
            Option<&mut HealthPool>,
            Option<&mut CombatStats>,
            Option<&mut Transform>,
        ),
        With<Character>,
    >,
) {
    let delta_seconds = time.as_deref().map_or(0.0, Time::delta_secs);

    for (player_id, _, _, _, _, _) in &players {
        if fellowship.contains(*player_id) {
            session
                .connections
                .entry(*player_id)
                .or_insert(ConnectionState::Connected);
        }
    }

    for req in connect_requests.read() {
        session
            .connections
            .insert(req.player_id, ConnectionState::Connected);
        join_writer.write(JoinFellowship {
            player_id: req.player_id,
        });
        session_events.write(SessionNetworkEvent::PlayerConnected(req.player_id));
    }

    for req in disconnect_requests.read() {
        if req.graceful {
            session.connections.remove(&req.player_id);
            leave_writer.write(LeaveFellowship {
                player_id: req.player_id,
            });
            session_events.write(SessionNetworkEvent::PlayerDisconnected {
                player_id: req.player_id,
                grace_seconds: 0.0,
            });
        } else {
            let grace = session.grace_period_seconds;
            session.connections.insert(
                req.player_id,
                ConnectionState::Disconnected {
                    grace_remaining_seconds: grace,
                },
            );
            session_events.write(SessionNetworkEvent::PlayerDisconnected {
                player_id: req.player_id,
                grace_seconds: grace,
            });
        }
    }

    for req in reconnect_requests.read() {
        if session.connections.contains_key(&req.player_id) {
            session
                .connections
                .insert(req.player_id, ConnectionState::Connected);
            session_events.write(SessionNetworkEvent::PlayerReconnected(req.player_id));
        }
    }

    if delta_seconds > 0.0 {
        let mut timed_out = Vec::new();
        for (player_id, state) in &mut session.connections {
            if let ConnectionState::Disconnected {
                grace_remaining_seconds,
            } = state
            {
                *grace_remaining_seconds -= delta_seconds;
                if *grace_remaining_seconds <= 0.0 {
                    timed_out.push(*player_id);
                }
            }
        }
        for player_id in timed_out {
            session.connections.remove(&player_id);
            leave_writer.write(LeaveFellowship { player_id });
            session_events.write(SessionNetworkEvent::PlayerTimedOut(player_id));
        }
    }

    for req in apply_snapshots.read() {
        if session.is_authoritative() {
            session_events.write(SessionNetworkEvent::AuthorityRejected {
                reason: "Un host autorevole non accetta snapshot remoti".to_string(),
            });
            continue;
        }
        session.tick = req.snapshot.tick;
        let grace = session.grace_period_seconds;
        for member_snap in &req.snapshot.members {
            session.connections.insert(
                member_snap.player_id,
                if member_snap.connected {
                    ConnectionState::Connected
                } else {
                    ConnectionState::Disconnected {
                        grace_remaining_seconds: grace,
                    }
                },
            );
            for (player_id, _, _, mut pool, mut stats, mut transform) in &mut players {
                if *player_id != member_snap.player_id {
                    continue;
                }
                if let Some(pool) = pool.as_deref_mut() {
                    let _ = pool.set_maximum(member_snap.health_max.max(1.0));
                    let _ = pool.set_current(member_snap.health_current.max(0.0));
                }
                if let Some(stats) = stats.as_deref_mut() {
                    stats.max_health = member_snap.health_max.max(1.0);
                    stats.current_health = member_snap.health_current.max(0.0);
                }
                if let Some(transform) = transform.as_deref_mut() {
                    transform.translation = Vec3::from_array(member_snap.position);
                }
            }
        }
    }

    if snapshot_requests.read().next().is_some() {
        if !session.is_authoritative() {
            session_events.write(SessionNetworkEvent::AuthorityRejected {
                reason: "Solo l'istanza autorevole può generare snapshot di sincronizzazione"
                    .to_string(),
            });
            return;
        }

        session.tick += 1;
        let mut member_snaps = Vec::new();
        for (player_id, build, role, pool, stats, transform) in &players {
            if !fellowship.contains(*player_id) {
                continue;
            }
            let (health_current, health_max) = pool
                .as_deref()
                .map(|p| (p.current(), p.maximum()))
                .or_else(|| stats.as_deref().map(|s| (s.current_health, s.max_health)))
                .unwrap_or((100.0, 100.0));
            let position = transform
                .as_deref()
                .map_or([0.0, 0.0, 0.0], |t| t.translation.to_array());
            let connected = session
                .connections
                .get(player_id)
                .is_none_or(|state| matches!(state, ConnectionState::Connected));
            member_snaps.push(MemberSyncSnapshot {
                player_id: *player_id,
                role: role.copied().unwrap_or(FellowshipRole::Dps),
                build: *build,
                health_current,
                health_max,
                position,
                ready: fellowship.is_ready(*player_id),
                connected,
            });
        }
        member_snaps.sort_by_key(|m| m.player_id.0);

        let (dungeon_id, difficulty, active_encounter_id, dungeon_completed) =
            if let Some(run) = active_dungeon.as_deref() {
                (
                    run.dungeon_id.clone(),
                    run.difficulty,
                    run.active_encounter_id.clone(),
                    run.completed,
                )
            } else {
                (None, DungeonDifficulty::Normal, None, false)
            };

        snapshot_writer.write(SnapshotBroadcasted {
            snapshot: FellowshipSyncSnapshot {
                tick: session.tick,
                leader: fellowship.leader(),
                loot_mode: fellowship.loot_mode(),
                dungeon_id,
                difficulty,
                active_encounter_id,
                dungeon_completed,
                members: member_snaps,
            },
        });
    }
}
