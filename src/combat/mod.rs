use std::collections::HashMap;

use bevy::prelude::*;

use crate::interaction::WorldInteractionSet;
use crate::player::{Character, CharacterCommand, CharacterInputSet, FellowshipRole};

mod abilities;
mod aura;
mod core;
mod damage;
mod death;
mod displacement;
mod dungeon;
mod effects;
mod enemy;
mod equipment;
mod player;
mod summon;
mod talents;
mod targeting;

#[allow(unused_imports)]
pub use crate::content::EffectTrigger;
#[allow(unused_imports)]
pub use abilities::{
    class_content_id, AbilityActivationFailure, AbilityActivationOutcome, AbilityActivationStage,
    AbilityCompleted, AbilityCooldownError, AbilityCooldowns, AbilityInterruptReason,
    AbilityInterrupted, AbilitySlots, ActivateAbilityRequest, ActiveCast, ActiveCastError,
    AppliedPassiveSubscriptions, CancelCastRequest, CastAdvanceOutcome, CastState, KnownAbilities,
};
#[allow(unused_imports)]
pub use aura::{ActiveAura, ActiveAuras, AuraRuntimeError, ExpiredAura};
#[allow(unused_imports)]
pub use core::{
    CombatAttributeError, CombatAttributes, CombatEffectSubscriptions, CombatEventContext,
    CombatEventContextError, CombatEventOutcome, CombatEventQueue, CombatLevel, CombatLevelError,
    CombatResources, CombatStats, HealingRequest, HealingRequestError, HealingResolution,
    HealingResolutionError, HealthPool, HealthPoolError, ResourceApplicationError,
    ResourceOperation, ResourcePool, ResourcePoolError, ResourceRequest, ResourceRequestError,
    ResourceResolution, ResourceResolutionError, MAX_REACTIVE_EFFECT_GENERATIONS,
};
#[allow(unused_imports)]
pub use damage::{
    calculate_armor_mitigation, calculate_armor_mitigation_from_attributes,
    calculate_critical_strike, calculate_damage_mitigation, ArmorMitigationError,
    CriticalStrikeError, CriticalStrikeResult, DamageMitigationError, DamageMitigationResult,
    DamageRequest, DamageRequestError, DamageResolution, DamageResolutionError,
    DamageSchoolMitigationError,
};
#[allow(unused_imports)]
pub use displacement::{DisplacementError, PendingDisplacement};
#[allow(unused_imports)]
pub use dungeon::{
    ActiveDungeonRun, BossEncounterState, BossPhaseTransitioned, DungeonEncounterMember,
    DungeonRunEvent, ResetDungeonEncounterRequest, SpawnArchetypeError, StartDungeonRunRequest,
};
#[allow(unused_imports)]
pub use effects::{
    calculate_effect_magnitude, calculate_signed_effect_magnitude, execute_resolved_effect,
    resolve_effect, CustomEffectHandler, CustomEffectHandlers, CustomEffectRegistryError,
    EffectExecutionContext, EffectExecutionError, EffectExecutionResult, EffectMagnitudeError,
    EffectResolutionError, EffectTargetSelection, PendingCombatEffects, ResolvedEffect,
    ResolvedEffectOperation,
};
#[allow(unused_imports)]
pub use enemy::{EnemyAbilityPlan, EnemyCombatProfile};
#[allow(unused_imports)]
pub use equipment::{
    roll_loot_table, EquipItemRequest, Equipment, EquipmentError, EquipmentOutcome,
    EquipmentSlotKey, Inventory, InventoryError, InventoryItemStack, LootAwarded,
    RollLootRequest, UnequipItemRequest, DEFAULT_INVENTORY_SLOTS,
};
pub(crate) use summon::SummonCombatProfile;
#[allow(unused_imports)]
pub use summon::{AllySummon, AllySummonAi, SummonFaction, SummonedCreature};
#[allow(unused_imports)]
pub use talents::{
    talent_point_budget_for_level, AllocateTalentPointRequest, AppliedTalentState,
    DeallocateTalentPointRequest, ResetTalentsRequest, TalentAllocation, TalentAllocationError,
    TalentAllocationOutcome, CLASSIC_LEVEL_60_TALENT_POINTS,
};

const DEFAULT_ENEMY_AGGRO_RANGE: f32 = 20.0;
const DEFAULT_ENEMY_LEASH_RANGE: f32 = 40.0;
const ENEMY_HOME_ARRIVAL_DISTANCE: f32 = 1.0;
const DEFAULT_ENEMY_MELEE_RANGE: f32 = 2.5;
const DEFAULT_ENEMY_ATTACK_DAMAGE: f32 = 5.0;
const DEFAULT_ENEMY_ATTACK_INTERVAL: f32 = 2.0;
const DEFAULT_TANK_THREAT_MULTIPLIER: f32 = 3.0;

#[derive(Component)]
#[require(
    crate::combat::ActiveAuras,
    crate::combat::EnemyThreat,
    crate::combat::PendingDisplacement
)]
pub struct Enemy;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct EnemyAi {
    pub target: Option<Entity>,
    pub aggro_range: f32,
    pub leash_range: f32,
    pub returning_home: bool,
}

impl Default for EnemyAi {
    fn default() -> Self {
        Self {
            target: None,
            aggro_range: DEFAULT_ENEMY_AGGRO_RANGE,
            leash_range: DEFAULT_ENEMY_LEASH_RANGE,
            returning_home: false,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct EnemyHomePosition(pub Vec3);

#[derive(Component, Default)]
pub struct EnemyThreat {
    values: HashMap<Entity, f32>,
}

impl EnemyThreat {
    fn add_threat(&mut self, player: Entity, amount: f32) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }

        self.modify_threat(player, amount);
    }

    fn modify_threat(&mut self, player: Entity, amount: f32) {
        if !amount.is_finite() || amount == 0.0 {
            return;
        }

        let current = self
            .values
            .get(&player)
            .copied()
            .filter(|value| value.is_finite())
            .unwrap_or(0.0)
            .max(0.0);

        let updated = (current + amount).clamp(0.0, f32::MAX);

        if updated > 0.0 {
            self.values.insert(player, updated);
        } else {
            self.values.remove(&player);
        }
    }

    fn clear(&mut self) {
        self.values.clear();
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LastDamageSource(pub Entity);

#[derive(Component)]
pub struct Target {
    pub entity: Option<Entity>,
}

#[derive(Component)]
pub struct TargetIndicator {
    pub enemy: Entity,
}

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingCombatEffects>()
            .init_resource::<CombatEventQueue>()
            .init_resource::<CustomEffectHandlers>()
            .init_resource::<summon::PendingSummons>()
            .init_resource::<ActiveDungeonRun>()
            .add_message::<ActivateAbilityRequest>()
            .add_message::<CancelCastRequest>()
            .add_message::<AbilityActivationOutcome>()
            .add_message::<AbilityCompleted>()
            .add_message::<AbilityInterrupted>()
            .add_message::<AllocateTalentPointRequest>()
            .add_message::<DeallocateTalentPointRequest>()
            .add_message::<ResetTalentsRequest>()
            .add_message::<TalentAllocationOutcome>()
            .add_message::<BossPhaseTransitioned>()
            .add_message::<StartDungeonRunRequest>()
            .add_message::<ResetDungeonEncounterRequest>()
            .add_message::<DungeonRunEvent>()
            .add_message::<EquipItemRequest>()
            .add_message::<UnequipItemRequest>()
            .add_message::<EquipmentOutcome>()
            .add_message::<RollLootRequest>()
            .add_message::<LootAwarded>()
            .add_systems(
                Update,
                (
                    (
                        targeting::target_tab_system,
                        targeting::target_click_system,
                        talents::process_talent_requests_system,
                        talents::sync_talent_effects_and_unlocks_system,
                        equipment::process_equipment_requests_system,
                        equipment::sync_equipment_stats_and_abilities_system,
                        abilities::sync_passive_ability_subscriptions_system,
                        abilities::tick_ability_cooldowns_system,
                        abilities::collect_player_ability_slot_requests_system,
                        enemy::enemy_ability_ai_system,
                        abilities::activate_abilities_system,
                        abilities::process_active_casts_system,
                        player::player_cast_system,
                    )
                        .chain(),
                    (
                        death::enemy_death_system,
                        dungeon::boss_phase_system,
                        dungeon::dungeon_lifecycle_system,
                        equipment::process_loot_rolls_system,
                        summon::summon_lifecycle_system,
                        enemy::enemy_aggro_system,
                        summon::ally_summon_aggro_system,
                        enemy::enemy_attack_system,
                        summon::ally_summon_attack_system,
                        targeting::target_indicator_system,
                        aura::tick_active_auras,
                        effects::execute_pending_effects,
                        summon::spawn_pending_summons,
                        effects::dispatch_combat_events,
                    )
                        .chain(),
                )
                    .chain()
                    .after(CharacterInputSet::Collect)
                    .after(WorldInteractionSet),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threat_modification_adds_and_reduces_values() {
        let mut world = World::new();
        let player = world.spawn_empty().id();
        let mut threat = EnemyThreat::default();

        threat.modify_threat(player, 100.0);

        assert_eq!(threat.values.get(&player), Some(&100.0));

        threat.modify_threat(player, -35.0);

        assert_eq!(threat.values.get(&player), Some(&65.0));
    }

    #[test]
    fn threat_modification_never_goes_below_zero() {
        let mut world = World::new();
        let player = world.spawn_empty().id();
        let mut threat = EnemyThreat::default();

        threat.modify_threat(player, 25.0);
        threat.modify_threat(player, -50.0);

        assert!(!threat.values.contains_key(&player));
    }

    #[test]
    fn threat_modification_ignores_invalid_values() {
        let mut world = World::new();
        let player = world.spawn_empty().id();
        let mut threat = EnemyThreat::default();

        threat.modify_threat(player, 50.0);
        threat.modify_threat(player, f32::NAN);
        threat.modify_threat(player, f32::INFINITY);
        threat.modify_threat(player, 0.0);

        assert_eq!(threat.values.get(&player), Some(&50.0));
    }

    #[test]
    fn threat_modification_clamps_overflow() {
        let mut world = World::new();
        let player = world.spawn_empty().id();
        let mut threat = EnemyThreat::default();

        threat.modify_threat(player, f32::MAX);
        threat.modify_threat(player, f32::MAX);

        assert_eq!(threat.values.get(&player), Some(&f32::MAX));
    }

    #[test]
    fn add_threat_preserves_positive_only_behavior() {
        let mut world = World::new();
        let player = world.spawn_empty().id();
        let mut threat = EnemyThreat::default();

        threat.add_threat(player, 20.0);
        threat.add_threat(player, -10.0);

        assert_eq!(threat.values.get(&player), Some(&20.0));
    }

    #[test]
    fn enemy_requires_combat_runtime_components() {
        let mut world = World::new();

        let enemy = world.spawn(Enemy).id();

        assert!(world.get::<EnemyThreat>(enemy).is_some());
        assert!(world.get::<ActiveAuras>(enemy).is_some());
        assert!(world.get::<PendingDisplacement>(enemy).is_some());
    }

    #[test]
    fn combat_plugin_initializes_custom_effect_registry() {
        let mut app = App::new();

        app.add_plugins(CombatPlugin);

        assert!(app.world().contains_resource::<CustomEffectHandlers>());

        assert!(app.world().contains_resource::<summon::PendingSummons>());
    }
}
