mod state;
mod systems;

#[cfg(test)]
mod tests;

pub use state::{
    talent_point_budget_for_level, AllocateTalentPointRequest, AppliedTalentState,
    DeallocateTalentPointRequest, ResetTalentsRequest, TalentAllocation, TalentAllocationError,
    TalentAllocationOutcome, CLASSIC_LEVEL_60_TALENT_POINTS,
};
pub(in crate::combat) use systems::{
    process_talent_requests_system, sync_talent_effects_and_unlocks_system,
};
