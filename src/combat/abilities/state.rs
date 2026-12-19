use std::collections::HashMap;
use std::fmt::{Display, Formatter};

use bevy::prelude::*;

use crate::content::ContentId;

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownAbilities {
    abilities: Vec<ContentId>,
}

impl KnownAbilities {
    pub fn learn(&mut self, ability: ContentId) -> bool {
        if self.abilities.contains(&ability) {
            return false;
        }
        self.abilities.push(ability);
        true
    }

    pub fn forget(&mut self, ability: &ContentId) -> bool {
        let Some(index) = self.abilities.iter().position(|known| known == ability) else {
            return false;
        };
        self.abilities.remove(index);
        true
    }

    pub fn contains(&self, ability: &ContentId) -> bool {
        self.abilities.contains(ability)
    }

    pub fn iter(&self) -> impl Iterator<Item = &ContentId> {
        self.abilities.iter()
    }

    pub fn len(&self) -> usize {
        self.abilities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.abilities.is_empty()
    }
}

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct AbilitySlots {
    slots: HashMap<u8, ContentId>,
}

impl AbilitySlots {
    pub fn bind(&mut self, slot: u8, ability: ContentId) -> Option<ContentId> {
        self.slots.insert(slot, ability)
    }

    pub fn unbind(&mut self, slot: u8) -> Option<ContentId> {
        self.slots.remove(&slot)
    }

    pub fn get(&self, slot: u8) -> Option<&ContentId> {
        self.slots.get(&slot)
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct AbilityCooldowns {
    remaining_by_ability: HashMap<ContentId, f32>,
}

impl AbilityCooldowns {
    pub fn start(
        &mut self,
        ability: ContentId,
        duration_seconds: f32,
    ) -> Result<(), AbilityCooldownError> {
        if !duration_seconds.is_finite() || duration_seconds < 0.0 {
            return Err(AbilityCooldownError::InvalidDuration);
        }
        if duration_seconds == 0.0 {
            self.remaining_by_ability.remove(&ability);
            return Ok(());
        }
        self.remaining_by_ability.insert(ability, duration_seconds);
        Ok(())
    }

    pub fn remaining(&self, ability: &ContentId) -> f32 {
        self.remaining_by_ability
            .get(ability)
            .copied()
            .unwrap_or(0.0)
    }

    pub fn is_on_cooldown(&self, ability: &ContentId) -> bool {
        self.remaining(ability) > 0.0
    }

    pub fn clear(&mut self, ability: &ContentId) -> bool {
        self.remaining_by_ability.remove(ability).is_some()
    }

    pub fn advance(&mut self, delta_seconds: f32) {
        if !delta_seconds.is_finite() || delta_seconds <= 0.0 {
            return;
        }
        self.remaining_by_ability.retain(|_, remaining| {
            *remaining -= delta_seconds;
            *remaining > 0.0
        });
    }

    pub fn len(&self) -> usize {
        self.remaining_by_ability.len()
    }

    pub fn is_empty(&self) -> bool {
        self.remaining_by_ability.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityCooldownError {
    InvalidDuration,
}

impl Display for AbilityCooldownError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDuration => {
                formatter.write_str("La durata del cooldown deve essere finita e non negativa")
            }
        }
    }
}

impl std::error::Error for AbilityCooldownError {}

#[derive(Clone, Debug, PartialEq)]
pub enum CastState {
    Casting {
        ability: ContentId,
        target: Option<Entity>,
        target_location: Option<Vec3>,
        remaining_seconds: f32,
        total_seconds: f32,
    },
    Channeling {
        ability: ContentId,
        target: Option<Entity>,
        target_location: Option<Vec3>,
        remaining_seconds: f32,
        tick_interval_seconds: f32,
        tick_elapsed_seconds: f32,
        total_seconds: f32,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CastAdvanceOutcome {
    pub ticks_fired: u32,
    pub completed: bool,
}

#[derive(Component, Clone, Debug, PartialEq)]
pub struct ActiveCast {
    pub state: CastState,
    pub start_position: Option<Vec3>,
}

impl ActiveCast {
    pub fn new_cast(
        ability: ContentId,
        target: Option<Entity>,
        target_location: Option<Vec3>,
        cast_time_seconds: f32,
        start_position: Option<Vec3>,
    ) -> Result<Self, ActiveCastError> {
        if !cast_time_seconds.is_finite() || cast_time_seconds <= 0.0 {
            return Err(ActiveCastError::InvalidDuration);
        }
        Ok(Self {
            state: CastState::Casting {
                ability,
                target,
                target_location,
                remaining_seconds: cast_time_seconds,
                total_seconds: cast_time_seconds,
            },
            start_position,
        })
    }

    pub fn new_channel(
        ability: ContentId,
        target: Option<Entity>,
        target_location: Option<Vec3>,
        duration_seconds: f32,
        tick_interval_seconds: f32,
        start_position: Option<Vec3>,
    ) -> Result<Self, ActiveCastError> {
        if !duration_seconds.is_finite() || duration_seconds <= 0.0 {
            return Err(ActiveCastError::InvalidDuration);
        }
        if !tick_interval_seconds.is_finite()
            || tick_interval_seconds <= 0.0
            || tick_interval_seconds > duration_seconds
        {
            return Err(ActiveCastError::InvalidTickInterval);
        }
        Ok(Self {
            state: CastState::Channeling {
                ability,
                target,
                target_location,
                remaining_seconds: duration_seconds,
                tick_interval_seconds,
                tick_elapsed_seconds: 0.0,
                total_seconds: duration_seconds,
            },
            start_position,
        })
    }

    pub fn ability(&self) -> &ContentId {
        match &self.state {
            CastState::Casting { ability, .. } | CastState::Channeling { ability, .. } => ability,
        }
    }

    pub fn target(&self) -> Option<Entity> {
        match &self.state {
            CastState::Casting { target, .. } | CastState::Channeling { target, .. } => *target,
        }
    }

    pub fn target_location(&self) -> Option<Vec3> {
        match &self.state {
            CastState::Casting {
                target_location, ..
            }
            | CastState::Channeling {
                target_location, ..
            } => *target_location,
        }
    }

    pub fn is_casting(&self) -> bool {
        matches!(self.state, CastState::Casting { .. })
    }

    pub fn is_channeling(&self) -> bool {
        matches!(self.state, CastState::Channeling { .. })
    }

    pub fn remaining_seconds(&self) -> f32 {
        match &self.state {
            CastState::Casting {
                remaining_seconds, ..
            }
            | CastState::Channeling {
                remaining_seconds, ..
            } => *remaining_seconds,
        }
    }

    pub fn total_seconds(&self) -> f32 {
        match &self.state {
            CastState::Casting { total_seconds, .. }
            | CastState::Channeling { total_seconds, .. } => *total_seconds,
        }
    }

    pub fn progress(&self) -> f32 {
        let total = self.total_seconds();
        if total <= 0.0 {
            return 1.0;
        }
        ((total - self.remaining_seconds()) / total).clamp(0.0, 1.0)
    }

    pub fn advance(&mut self, delta_seconds: f32) -> CastAdvanceOutcome {
        if !delta_seconds.is_finite() || delta_seconds <= 0.0 {
            return CastAdvanceOutcome::default();
        }
        match &mut self.state {
            CastState::Casting {
                remaining_seconds, ..
            } => {
                *remaining_seconds = (*remaining_seconds - delta_seconds).max(0.0);
                CastAdvanceOutcome {
                    ticks_fired: 0,
                    completed: *remaining_seconds <= 0.0,
                }
            }
            CastState::Channeling {
                remaining_seconds,
                tick_interval_seconds,
                tick_elapsed_seconds,
                ..
            } => {
                let effective_delta = delta_seconds.min(*remaining_seconds);
                *remaining_seconds = (*remaining_seconds - effective_delta).max(0.0);
                *tick_elapsed_seconds += effective_delta;
                let mut ticks_fired = 0;
                while *tick_elapsed_seconds + f32::EPSILON >= *tick_interval_seconds {
                    *tick_elapsed_seconds -= *tick_interval_seconds;
                    if *tick_elapsed_seconds < 0.0 {
                        *tick_elapsed_seconds = 0.0;
                    }
                    ticks_fired += 1;
                }
                CastAdvanceOutcome {
                    ticks_fired,
                    completed: *remaining_seconds <= 0.0,
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveCastError {
    InvalidDuration,
    InvalidTickInterval,
}

impl Display for ActiveCastError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDuration => {
                formatter.write_str("La durata del cast deve essere finita e positiva")
            }
            Self::InvalidTickInterval => formatter
                .write_str("L'intervallo dei tick di canalizzazione deve essere positivo e valido"),
        }
    }
}

impl std::error::Error for ActiveCastError {}

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct AppliedPassiveSubscriptions {
    effects: Vec<ContentId>,
}

impl AppliedPassiveSubscriptions {
    pub fn effects(&self) -> &[ContentId] {
        &self.effects
    }

    pub fn replace(&mut self, effects: Vec<ContentId>) {
        self.effects = effects;
    }
}

#[derive(Message, Clone, Debug, PartialEq)]
pub struct ActivateAbilityRequest {
    pub caster: Entity,
    pub ability: ContentId,
    pub explicit_target: Option<Entity>,
    pub explicit_location: Option<Vec3>,
}

impl ActivateAbilityRequest {
    pub fn new(caster: Entity, ability: ContentId) -> Self {
        Self {
            caster,
            ability,
            explicit_target: None,
            explicit_location: None,
        }
    }

    pub fn with_target(mut self, target: Entity) -> Self {
        self.explicit_target = Some(target);
        self
    }

    pub fn with_location(mut self, location: Vec3) -> Self {
        self.explicit_location = Some(location);
        self
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CancelCastRequest {
    pub caster: Entity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityActivationStage {
    ExecutedInstant,
    StartedCast,
    StartedChannel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbilityActivationFailure {
    MissingContentDatabase,
    UnknownAbility(ContentId),
    CasterNotFound,
    CasterDefeated,
    NotLearned,
    PassiveAbility,
    AlreadyCasting,
    OnCooldown,
    ClassRestricted,
    MissingPrerequisite(ContentId),
    MissingTarget,
    InvalidTarget,
    TargetDefeated,
    TargetImmune,
    MissingTargetPosition,
    OutOfRange,
    MissingResources,
    InsufficientResource(ContentId),
    UnregisteredResource(ContentId),
    InvalidCastDefinition,
}

impl Display for AbilityActivationFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingContentDatabase => {
                formatter.write_str("Database dei contenuti non disponibile")
            }
            Self::UnknownAbility(id) => {
                write!(
                    formatter,
                    "Abilità non registrata nel database: {}",
                    id.as_str()
                )
            }
            Self::CasterNotFound => formatter.write_str("Incantatore non trovato nel mondo ECS"),
            Self::CasterDefeated => formatter.write_str("Un personaggio sconfitto non può agire"),
            Self::NotLearned => formatter.write_str("Abilità non appresa dal personaggio"),
            Self::PassiveAbility => {
                formatter.write_str("Le abilità passive non possono essere attivate manualmente")
            }
            Self::AlreadyCasting => {
                formatter.write_str("Un lancio o una canalizzazione è già in corso")
            }
            Self::OnCooldown => formatter.write_str("Abilità in tempo di recupero"),
            Self::ClassRestricted => {
                formatter.write_str("La classe del personaggio non può usare questa abilità")
            }
            Self::MissingPrerequisite(id) => {
                write!(formatter, "Prerequisito mancante: {}", id.as_str())
            }
            Self::MissingTarget => formatter.write_str("Bersaglio mancante per l'abilità"),
            Self::InvalidTarget => formatter.write_str("Bersaglio non valido per questa abilità"),
            Self::TargetDefeated => formatter.write_str("Il bersaglio è già stato sconfitto"),
            Self::TargetImmune => formatter.write_str("Il bersaglio è temporaneamente immune"),
            Self::MissingTargetPosition => {
                formatter.write_str("Posizione del bersaglio o dell'incantatore non valida")
            }
            Self::OutOfRange => formatter.write_str("Bersaglio fuori dalla portata dell'abilità"),
            Self::MissingResources => {
                formatter.write_str("Componente CombatResources mancante sull'incantatore")
            }
            Self::InsufficientResource(id) => {
                write!(formatter, "Risorsa insufficiente: {}", id.as_str())
            }
            Self::UnregisteredResource(id) => {
                write!(
                    formatter,
                    "Risorsa non registrata nel database: {}",
                    id.as_str()
                )
            }
            Self::InvalidCastDefinition => {
                formatter.write_str("Definizione dei tempi di lancio non valida")
            }
        }
    }
}

impl std::error::Error for AbilityActivationFailure {}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct AbilityActivationOutcome {
    pub caster: Entity,
    pub ability: ContentId,
    pub result: Result<AbilityActivationStage, AbilityActivationFailure>,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct AbilityCompleted {
    pub caster: Entity,
    pub ability: ContentId,
    pub target: Option<Entity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityInterruptReason {
    EffectInterrupt,
    Movement,
    CasterDefeated,
    TargetInvalid,
    Cancelled,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct AbilityInterrupted {
    pub caster: Entity,
    pub ability: ContentId,
    pub reason: AbilityInterruptReason,
}
