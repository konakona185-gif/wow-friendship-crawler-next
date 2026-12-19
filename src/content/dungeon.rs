use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt::{Display, Formatter};

use super::{ContentId, ContentMetadata, ContentMetadataError};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "parameters", rename_all = "snake_case")]
pub enum DungeonDifficulty {
    #[default]
    Normal,
    Heroic,
    Mythic,
    MythicPlus {
        keystone_level: u8,
    },
    Ascended,
}

impl DungeonDifficulty {
    pub fn validate(&self) -> Result<(), DungeonValidationError> {
        if let Self::MythicPlus { keystone_level } = self {
            if *keystone_level < 2 {
                return Err(DungeonValidationError::InvalidKeystoneLevel);
            }
        }
        Ok(())
    }

    pub fn health_multiplier(&self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Heroic => 1.6,
            Self::Mythic => 2.4,
            Self::MythicPlus { keystone_level } => {
                let extra_levels = f32::from(keystone_level.saturating_sub(1));
                2.4 * 1.1_f32.powf(extra_levels)
            }
            Self::Ascended => 4.0,
        }
    }

    pub fn damage_multiplier(&self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Heroic => 1.35,
            Self::Mythic => 1.85,
            Self::MythicPlus { keystone_level } => {
                let extra_levels = f32::from(keystone_level.saturating_sub(1));
                1.85 * 1.08_f32.powf(extra_levels)
            }
            Self::Ascended => 2.75,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnemyArchetypeRole {
    Trash,
    Caster,
    Healer,
    Miniboss,
    Boss,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "parameters", rename_all = "snake_case")]
pub enum EnemyBehaviorProfile {
    MeleeAggressive,
    RangedCaster { preferred_range: f32 },
    SupportHealer { heal_threshold: f32 },
    BossController,
}

impl EnemyBehaviorProfile {
    pub fn validate(&self) -> Result<(), DungeonValidationError> {
        match self {
            Self::RangedCaster { preferred_range } => {
                if !preferred_range.is_finite() || *preferred_range <= 0.0 {
                    return Err(DungeonValidationError::InvalidBehaviorParameter);
                }
            }
            Self::SupportHealer { heal_threshold } => {
                if !heal_threshold.is_finite() || *heal_threshold <= 0.0 || *heal_threshold > 1.0 {
                    return Err(DungeonValidationError::InvalidBehaviorParameter);
                }
            }
            Self::MeleeAggressive | Self::BossController => {}
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnemyAbilityEntry {
    pub ability: ContentId,
    pub cooldown_seconds: f32,
    #[serde(default)]
    pub phase: Option<u8>,
    #[serde(default)]
    pub priority: u8,
}

impl EnemyAbilityEntry {
    pub fn validate(&self) -> Result<(), DungeonValidationError> {
        if !self.cooldown_seconds.is_finite() || self.cooldown_seconds < 0.0 {
            return Err(DungeonValidationError::InvalidAbilityCooldown);
        }
        if self.phase == Some(0) {
            return Err(DungeonValidationError::InvalidBossPhaseNumber);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BossPhaseDefinition {
    pub phase: u8,
    pub health_threshold_percent: f32,
    pub damage_multiplier: f32,
    #[serde(default)]
    pub trigger_effects: Vec<ContentId>,
}

impl BossPhaseDefinition {
    pub fn validate(&self) -> Result<(), DungeonValidationError> {
        if self.phase < 2 {
            return Err(DungeonValidationError::InvalidBossPhaseNumber);
        }
        if !self.health_threshold_percent.is_finite()
            || self.health_threshold_percent <= 0.0
            || self.health_threshold_percent >= 100.0
        {
            return Err(DungeonValidationError::InvalidBossPhaseThreshold);
        }
        if !self.damage_multiplier.is_finite() || self.damage_multiplier <= 0.0 {
            return Err(DungeonValidationError::InvalidPhaseMultiplier);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnemyArchetypeDefinition {
    pub metadata: ContentMetadata,
    pub creature: ContentId,
    pub role: EnemyArchetypeRole,
    pub behavior: EnemyBehaviorProfile,
    #[serde(default)]
    pub abilities: Vec<EnemyAbilityEntry>,
    #[serde(default)]
    pub boss_phases: Vec<BossPhaseDefinition>,
}

impl EnemyArchetypeDefinition {
    pub fn validate(&self) -> Result<(), DungeonValidationError> {
        self.metadata
            .validate()
            .map_err(DungeonValidationError::InvalidMetadata)?;
        self.behavior.validate()?;

        for ability in &self.abilities {
            ability.validate()?;
        }

        let mut seen_phases = HashSet::new();
        let mut last_threshold = 100.0_f32;
        for phase in &self.boss_phases {
            phase.validate()?;
            if !seen_phases.insert(phase.phase) {
                return Err(DungeonValidationError::DuplicateBossPhase);
            }
            if phase.health_threshold_percent >= last_threshold {
                return Err(DungeonValidationError::NonDescendingBossPhases);
            }
            last_threshold = phase.health_threshold_percent;
        }

        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DungeonEnemySpawn {
    pub archetype: ContentId,
    pub offset: [f32; 3],
    #[serde(default)]
    pub patrol_radius: f32,
}

impl DungeonEnemySpawn {
    pub fn validate(&self) -> Result<(), DungeonValidationError> {
        if self.offset.iter().any(|coord| !coord.is_finite()) {
            return Err(DungeonValidationError::InvalidSpawnOffset);
        }
        if !self.patrol_radius.is_finite() || self.patrol_radius < 0.0 {
            return Err(DungeonValidationError::InvalidSpawnOffset);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DungeonEncounterGroup {
    pub id: String,
    pub unlock_order: u16,
    #[serde(default)]
    pub is_boss_encounter: bool,
    pub enemy_spawns: Vec<DungeonEnemySpawn>,
}

impl DungeonEncounterGroup {
    pub fn validate(&self) -> Result<(), DungeonValidationError> {
        if self.id.trim().is_empty() {
            return Err(DungeonValidationError::EmptyEncounterId);
        }
        if self.enemy_spawns.is_empty() {
            return Err(DungeonValidationError::EmptyEncounterGroup);
        }
        for spawn in &self.enemy_spawns {
            spawn.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DungeonDefinition {
    pub metadata: ContentMetadata,
    pub min_players: u8,
    pub max_players: u8,
    pub supported_difficulties: Vec<DungeonDifficulty>,
    pub encounters: Vec<DungeonEncounterGroup>,
}

impl DungeonDefinition {
    pub fn validate(&self) -> Result<(), DungeonValidationError> {
        self.metadata
            .validate()
            .map_err(DungeonValidationError::InvalidMetadata)?;
        if self.min_players == 0 || self.max_players < self.min_players {
            return Err(DungeonValidationError::InvalidPlayerRange);
        }
        if self.supported_difficulties.is_empty() {
            return Err(DungeonValidationError::MissingDifficulties);
        }
        for difficulty in &self.supported_difficulties {
            difficulty.validate()?;
        }
        if self.encounters.is_empty() {
            return Err(DungeonValidationError::EmptyDungeon);
        }
        let mut encounter_ids = HashSet::new();
        for encounter in &self.encounters {
            encounter.validate()?;
            if !encounter_ids.insert(&encounter.id) {
                return Err(DungeonValidationError::DuplicateEncounterId);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DungeonValidationError {
    InvalidMetadata(ContentMetadataError),
    InvalidKeystoneLevel,
    InvalidBehaviorParameter,
    InvalidAbilityCooldown,
    InvalidBossPhaseNumber,
    InvalidBossPhaseThreshold,
    InvalidPhaseMultiplier,
    DuplicateBossPhase,
    NonDescendingBossPhases,
    InvalidSpawnOffset,
    EmptyEncounterId,
    EmptyEncounterGroup,
    DuplicateEncounterId,
    InvalidPlayerRange,
    MissingDifficulties,
    EmptyDungeon,
}

impl Display for DungeonValidationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMetadata(error) => {
                write!(formatter, "Metadati dungeon/archetipo non validi: {error}")
            }
            Self::InvalidKeystoneLevel => {
                formatter.write_str("Il livello Mythic+ deve essere almeno 2")
            }
            Self::InvalidBehaviorParameter => {
                formatter.write_str("Parametro di comportamento nemico non valido")
            }
            Self::InvalidAbilityCooldown => {
                formatter.write_str("Cooldown abilità ostile non valido")
            }
            Self::InvalidBossPhaseNumber => {
                formatter.write_str("Le fasi di transizione del boss devono iniziare da 2")
            }
            Self::InvalidBossPhaseThreshold => {
                formatter.write_str("La soglia salute della fase deve essere tra 0 e 100")
            }
            Self::InvalidPhaseMultiplier => {
                formatter.write_str("Il moltiplicatore di danno fase deve essere positivo")
            }
            Self::DuplicateBossPhase => formatter.write_str("Numero di fase boss duplicato"),
            Self::NonDescendingBossPhases => {
                formatter.write_str("Le soglie delle fasi boss devono essere decrescenti")
            }
            Self::InvalidSpawnOffset => formatter.write_str("Offset o raggio di spawn non validi"),
            Self::EmptyEncounterId => {
                formatter.write_str("L'ID dell'incontro non può essere vuoto")
            }
            Self::EmptyEncounterGroup => {
                formatter.write_str("Ogni gruppo d'incontro deve contenere almeno un nemico")
            }
            Self::DuplicateEncounterId => formatter.write_str("ID incontro duplicato nel dungeon"),
            Self::InvalidPlayerRange => formatter.write_str("Intervallo giocatori non valido"),
            Self::MissingDifficulties => {
                formatter.write_str("Il dungeon deve supportare almeno una difficoltà")
            }
            Self::EmptyDungeon => {
                formatter.write_str("Il dungeon deve contenere almeno un gruppo d'incontro")
            }
        }
    }
}

impl std::error::Error for DungeonValidationError {}
