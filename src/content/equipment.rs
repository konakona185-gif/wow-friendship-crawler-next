use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt::{Display, Formatter};

use super::{ContentId, ContentMetadata, ContentMetadataError, DungeonDifficulty};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EquipmentSlot {
    Head,
    Neck,
    Shoulders,
    Back,
    Chest,
    Wrist,
    Hands,
    Waist,
    Legs,
    Feet,
    Finger,
    Trinket,
    MainHand,
    OffHand,
    Ranged,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemStatModifier {
    pub stat: ContentId,
    pub amount: f32,
}

impl ItemStatModifier {
    pub fn validate(&self) -> Result<(), EquipmentValidationError> {
        if !self.amount.is_finite() {
            return Err(EquipmentValidationError::InvalidModifierAmount);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemAffix {
    pub id: String,
    pub name: String,
    pub modifiers: Vec<ItemStatModifier>,
}

impl ItemAffix {
    pub fn validate(&self) -> Result<(), EquipmentValidationError> {
        if self.id.trim().is_empty() || self.name.trim().is_empty() {
            return Err(EquipmentValidationError::EmptyAffixIdentity);
        }
        if self.modifiers.is_empty() {
            return Err(EquipmentValidationError::EmptyAffixModifiers);
        }
        for modifier in &self.modifiers {
            modifier.validate()?;
        }
        Ok(())
    }
}

fn default_max_stack() -> u16 {
    1
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemDefinition {
    pub metadata: ContentMetadata,
    pub slot: EquipmentSlot,
    pub rarity: ItemRarity,
    pub item_level: u16,
    pub required_level: u32,
    #[serde(default)]
    pub class_restrictions: Vec<ContentId>,
    #[serde(default)]
    pub modifiers: Vec<ItemStatModifier>,
    #[serde(default)]
    pub affixes: Vec<ItemAffix>,
    #[serde(default)]
    pub passive_effects: Vec<ContentId>,
    #[serde(default)]
    pub granted_abilities: Vec<ContentId>,
    #[serde(default = "default_max_stack")]
    pub max_stack: u16,
}

impl ItemDefinition {
    pub fn validate(&self) -> Result<(), EquipmentValidationError> {
        self.metadata
            .validate()
            .map_err(EquipmentValidationError::InvalidMetadata)?;

        if self.item_level == 0 {
            return Err(EquipmentValidationError::InvalidItemLevel);
        }
        if self.required_level == 0 {
            return Err(EquipmentValidationError::InvalidRequiredLevel);
        }
        if self.max_stack == 0 {
            return Err(EquipmentValidationError::InvalidStackSize);
        }

        let mut unique_classes = HashSet::new();
        for class_id in &self.class_restrictions {
            if !unique_classes.insert(class_id) {
                return Err(EquipmentValidationError::DuplicateClassRestriction);
            }
        }

        for modifier in &self.modifiers {
            modifier.validate()?;
        }
        for affix in &self.affixes {
            affix.validate()?;
        }

        Ok(())
    }

    pub fn total_modifiers(&self) -> Vec<(ContentId, f32)> {
        let mut combined = Vec::new();
        for modifier in &self.modifiers {
            combined.push((modifier.stat.clone(), modifier.amount));
        }
        for affix in &self.affixes {
            for modifier in &affix.modifiers {
                combined.push((modifier.stat.clone(), modifier.amount));
            }
        }
        combined
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LootDropEntry {
    pub item: ContentId,
    pub weight: f32,
    pub min_quantity: u16,
    pub max_quantity: u16,
    #[serde(default)]
    pub min_difficulty: Option<DungeonDifficulty>,
}

impl LootDropEntry {
    pub fn validate(&self) -> Result<(), EquipmentValidationError> {
        if !self.weight.is_finite() || self.weight <= 0.0 {
            return Err(EquipmentValidationError::InvalidDropWeight);
        }
        if self.min_quantity == 0 || self.max_quantity < self.min_quantity {
            return Err(EquipmentValidationError::InvalidDropQuantity);
        }
        if let Some(difficulty) = &self.min_difficulty {
            difficulty
                .validate()
                .map_err(|_| EquipmentValidationError::InvalidDifficultyFilter)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LootTableDefinition {
    pub metadata: ContentMetadata,
    pub roll_count: u8,
    #[serde(default)]
    pub guaranteed_drops: Vec<ContentId>,
    #[serde(default)]
    pub entries: Vec<LootDropEntry>,
    #[serde(default)]
    pub dungeon_reward: Option<ContentId>,
}

impl LootTableDefinition {
    pub fn validate(&self) -> Result<(), EquipmentValidationError> {
        self.metadata
            .validate()
            .map_err(EquipmentValidationError::InvalidMetadata)?;

        if self.roll_count == 0 {
            return Err(EquipmentValidationError::ZeroRollCount);
        }
        if self.guaranteed_drops.is_empty() && self.entries.is_empty() {
            return Err(EquipmentValidationError::EmptyLootTable);
        }
        for entry in &self.entries {
            entry.validate()?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipmentValidationError {
    InvalidMetadata(ContentMetadataError),
    InvalidModifierAmount,
    EmptyAffixIdentity,
    EmptyAffixModifiers,
    InvalidItemLevel,
    InvalidRequiredLevel,
    InvalidStackSize,
    DuplicateClassRestriction,
    InvalidDropWeight,
    InvalidDropQuantity,
    InvalidDifficultyFilter,
    ZeroRollCount,
    EmptyLootTable,
}

impl Display for EquipmentValidationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMetadata(error) => {
                write!(formatter, "Metadati oggetto/loot non validi: {error}")
            }
            Self::InvalidModifierAmount => {
                formatter.write_str("Il valore del modificatore deve essere finito")
            }
            Self::EmptyAffixIdentity => {
                formatter.write_str("ID e nome dell'affisso non possono essere vuoti")
            }
            Self::EmptyAffixModifiers => {
                formatter.write_str("Un affisso deve contenere almeno un modificatore")
            }
            Self::InvalidItemLevel => formatter.write_str("L'item level deve essere almeno 1"),
            Self::InvalidRequiredLevel => {
                formatter.write_str("Il livello richiesto deve essere almeno 1")
            }
            Self::InvalidStackSize => {
                formatter.write_str("La dimensione massima dello stack deve essere almeno 1")
            }
            Self::DuplicateClassRestriction => {
                formatter.write_str("Restrizione di classe duplicata sull'oggetto")
            }
            Self::InvalidDropWeight => {
                formatter.write_str("Il peso del drop deve essere finito e positivo")
            }
            Self::InvalidDropQuantity => {
                formatter.write_str("Intervallo di quantità del drop non valido")
            }
            Self::InvalidDifficultyFilter => {
                formatter.write_str("Filtro di difficoltà del drop non valido")
            }
            Self::ZeroRollCount => formatter.write_str("Il numero di roll deve essere almeno 1"),
            Self::EmptyLootTable => {
                formatter.write_str("La loot table deve avere almeno un drop garantito o casuale")
            }
        }
    }
}

impl std::error::Error for EquipmentValidationError {}
