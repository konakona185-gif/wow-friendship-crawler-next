mod execution;
mod passives;
mod state;
mod systems;
mod validation;

#[cfg(test)]
mod tests;

pub use state::{
    AbilityActivationFailure, AbilityActivationOutcome, AbilityActivationStage, AbilityCompleted,
    AbilityCooldownError, AbilityCooldowns, AbilityInterruptReason, AbilityInterrupted,
    AbilitySlots, ActivateAbilityRequest, ActiveCast, ActiveCastError, AppliedPassiveSubscriptions,
    CancelCastRequest, CastAdvanceOutcome, CastState, KnownAbilities,
};
pub use validation::class_content_id;

pub(super) use passives::sync_passive_ability_subscriptions_system;
pub(super) use systems::{
    activate_abilities_system, collect_player_ability_slot_requests_system,
    process_active_casts_system, tick_ability_cooldowns_system,
};
