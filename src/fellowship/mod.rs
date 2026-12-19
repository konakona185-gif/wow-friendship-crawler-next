mod party;
mod session;
mod synergy;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

#[allow(unused_imports)]
pub use party::{
    Fellowship, FellowshipLootMode, FellowshipPartySummary, JoinFellowship, LeaveFellowship,
    ReadyCheckOutcome, SetFellowshipLeader, SetFellowshipLootMode, SetPlayerRoleRequest,
    SetReadyState, StartReadyCheck,
};
#[allow(unused_imports)]
pub use session::{
    ApplyAuthoritativeSnapshot, ConnectPlayerRequest, ConnectionState, DisconnectPlayerRequest,
    FellowshipNetworkSession, FellowshipSyncSnapshot, MemberSyncSnapshot, NetworkAuthorityRole,
    ReconnectPlayerRequest, RequestSyncSnapshot, SessionNetworkEvent, SnapshotBroadcasted,
    DEFAULT_DISCONNECT_GRACE_SECONDS,
};
#[allow(unused_imports)]
pub use synergy::{
    FellowshipSynergyBonus, QueueSharedDungeonRequest, SharedDungeonOutcome,
    FELLOWSHIP_SYNERGY_RANGE,
};

pub struct FellowshipPlugin;

impl Plugin for FellowshipPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fellowship>()
            .init_resource::<FellowshipNetworkSession>()
            .add_message::<JoinFellowship>()
            .add_message::<LeaveFellowship>()
            .add_message::<SetFellowshipLeader>()
            .add_message::<SetFellowshipLootMode>()
            .add_message::<SetPlayerRoleRequest>()
            .add_message::<StartReadyCheck>()
            .add_message::<SetReadyState>()
            .add_message::<ReadyCheckOutcome>()
            .add_message::<QueueSharedDungeonRequest>()
            .add_message::<SharedDungeonOutcome>()
            .add_message::<ConnectPlayerRequest>()
            .add_message::<DisconnectPlayerRequest>()
            .add_message::<ReconnectPlayerRequest>()
            .add_message::<RequestSyncSnapshot>()
            .add_message::<SnapshotBroadcasted>()
            .add_message::<ApplyAuthoritativeSnapshot>()
            .add_message::<SessionNetworkEvent>()
            .add_systems(
                Update,
                (
                    party::register_new_members,
                    party::process_membership_requests,
                    party::cleanup_fellowship,
                    synergy::sync_fellowship_synergy_system,
                    synergy::process_shared_dungeon_requests,
                    session::process_network_session_system,
                )
                    .chain(),
            );
    }
}
