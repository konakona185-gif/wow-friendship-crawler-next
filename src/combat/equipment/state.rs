use std::collections::HashMap;
use std::fmt::{Display, Formatter};

use bevy::prelude::*;

use crate::character::CharacterBuild;
use crate::combat::class_content_id;
use crate::content::{ContentDatabase, ContentId, DungeonDifficulty, EquipmentSlot};

pub const DEFAULT_INVENTORY_SLOTS: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EquipmentSlotKey {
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
    Finger1,
    Finger2,
    Trinket1,
    Trinket2,
    MainHand,
    OffHand,
    Ranged,
}

impl EquipmentSlotKey {
    pub fn slot_type(self) -> EquipmentSlot {
        match self {
            Self::Head => EquipmentSlot::Head,
            Self::Neck => EquipmentSlot::Neck,
            Self::Shoulders => EquipmentSlot::Shoulders,
            Self::Back => EquipmentSlot::Back,
            Self::Chest => EquipmentSlot::Chest,
            Self::Wrist => EquipmentSlot::Wrist,
            Self::Hands => EquipmentSlot::Hands,
            Self::Waist => EquipmentSlot::Waist,
            Self::Legs => EquipmentSlot::Legs,
            Self::Feet => EquipmentSlot::Feet,
            Self::Finger1 | Self::Finger2 => EquipmentSlot::Finger,
            Self::Trinket1 | Self::Trinket2 => EquipmentSlot::Trinket,
            Self::MainHand => EquipmentSlot::MainHand,
            Self::OffHand => EquipmentSlot::OffHand,
            Self::Ranged => EquipmentSlot::Ranged,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InventoryItemStack {
    pub item: ContentId,
    pub quantity: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryError {
    ZeroQuantity,
    UnknownItem,
    InventoryFull,
    InsufficientQuantity,
}

impl Display for InventoryError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroQuantity => formatter.write_str("La quantità deve essere almeno 1"),
            Self::UnknownItem => formatter.write_str("Oggetto non registrato nel database"),
            Self::InventoryFull => formatter.write_str("Inventario pieno"),
            Self::InsufficientQuantity => {
                formatter.write_str("Quantità insufficiente nell'inventario")
            }
        }
    }
}

impl std::error::Error for InventoryError {}

#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Inventory {
    capacity: usize,
    stacks: Vec<InventoryItemStack>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new(DEFAULT_INVENTORY_SLOTS)
    }
}

impl Inventory {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            stacks: Vec::new(),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn slots_used(&self) -> usize {
        self.stacks.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &InventoryItemStack> {
        self.stacks.iter()
    }

    pub fn count_of(&self, item: &ContentId) -> u32 {
        self.stacks
            .iter()
            .filter(|stack| &stack.item == item)
            .map(|stack| u32::from(stack.quantity))
            .sum()
    }

    pub fn add_item(
        &mut self,
        item: ContentId,
        mut quantity: u16,
        database: &ContentDatabase,
    ) -> Result<(), InventoryError> {
        if quantity == 0 {
            return Err(InventoryError::ZeroQuantity);
        }
        let item_def = database.item(&item).ok_or(InventoryError::UnknownItem)?;
        let max_stack = item_def.max_stack.max(1);

        let mut staged = self.stacks.clone();
        for stack in &mut staged {
            if stack.item == item && stack.quantity < max_stack {
                let space = max_stack - stack.quantity;
                let added = quantity.min(space);
                stack.quantity += added;
                quantity -= added;
                if quantity == 0 {
                    break;
                }
            }
        }

        while quantity > 0 {
            if staged.len() >= self.capacity {
                return Err(InventoryError::InventoryFull);
            }
            let added = quantity.min(max_stack);
            staged.push(InventoryItemStack {
                item: item.clone(),
                quantity: added,
            });
            quantity -= added;
        }

        self.stacks = staged;
        Ok(())
    }

    pub fn remove_item(
        &mut self,
        item: &ContentId,
        mut quantity: u16,
    ) -> Result<(), InventoryError> {
        if quantity == 0 {
            return Err(InventoryError::ZeroQuantity);
        }
        if self.count_of(item) < u32::from(quantity) {
            return Err(InventoryError::InsufficientQuantity);
        }

        let mut index = self.stacks.len();
        while index > 0 && quantity > 0 {
            index -= 1;
            if &self.stacks[index].item == item {
                let taken = quantity.min(self.stacks[index].quantity);
                self.stacks[index].quantity -= taken;
                quantity -= taken;
                if self.stacks[index].quantity == 0 {
                    self.stacks.remove(index);
                }
            }
        }

        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EquipmentError {
    MissingContentDatabase,
    EntityNotFound,
    UnknownItem(ContentId),
    SlotMismatch {
        slot: EquipmentSlotKey,
        item_slot: EquipmentSlot,
    },
    LevelRequirementNotMet {
        required_level: u32,
        actual_level: u32,
    },
    ClassRestricted,
    NotInInventory,
}

impl Display for EquipmentError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingContentDatabase => {
                formatter.write_str("Database dei contenuti non disponibile")
            }
            Self::EntityNotFound => formatter.write_str("Entità non trovata nel mondo ECS"),
            Self::UnknownItem(id) => {
                write!(formatter, "Oggetto non registrato: {}", id.as_str())
            }
            Self::SlotMismatch { slot, item_slot } => {
                write!(
                    formatter,
                    "Slot {:?} incompatibile con l'oggetto di tipo {:?}",
                    slot, item_slot
                )
            }
            Self::LevelRequirementNotMet {
                required_level,
                actual_level,
            } => {
                write!(
                    formatter,
                    "Livello richiesto {required_level}, livello attuale {actual_level}"
                )
            }
            Self::ClassRestricted => {
                formatter.write_str("La classe del personaggio non può equipaggiare questo oggetto")
            }
            Self::NotInInventory => formatter.write_str("L'oggetto non è presente nell'inventario"),
        }
    }
}

impl std::error::Error for EquipmentError {}

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Equipment {
    equipped: HashMap<EquipmentSlotKey, ContentId>,
    pub(super) applied_modifiers: HashMap<ContentId, f32>,
    pub(super) applied_effects: Vec<ContentId>,
    pub(super) applied_abilities: Vec<ContentId>,
}

impl Equipment {
    pub fn get(&self, slot: EquipmentSlotKey) -> Option<&ContentId> {
        self.equipped.get(&slot)
    }

    pub fn iter(&self) -> impl Iterator<Item = (EquipmentSlotKey, &ContentId)> {
        self.equipped.iter().map(|(slot, id)| (*slot, id))
    }

    pub fn equipped_count(&self) -> usize {
        self.equipped.len()
    }

    pub fn equip(
        &mut self,
        slot: EquipmentSlotKey,
        item_id: ContentId,
        database: &ContentDatabase,
        level: u32,
        build: Option<&CharacterBuild>,
    ) -> Result<Option<ContentId>, EquipmentError> {
        let item = database
            .item(&item_id)
            .ok_or_else(|| EquipmentError::UnknownItem(item_id.clone()))?;

        if slot.slot_type() != item.slot {
            return Err(EquipmentError::SlotMismatch {
                slot,
                item_slot: item.slot,
            });
        }

        if level < item.required_level {
            return Err(EquipmentError::LevelRequirementNotMet {
                required_level: item.required_level,
                actual_level: level,
            });
        }

        if !item.class_restrictions.is_empty() {
            let Some(build) = build else {
                return Err(EquipmentError::ClassRestricted);
            };
            let class_id = class_content_id(build.class);
            if !item.class_restrictions.contains(&class_id) {
                return Err(EquipmentError::ClassRestricted);
            }
        }

        Ok(self.equipped.insert(slot, item_id))
    }

    pub fn unequip(&mut self, slot: EquipmentSlotKey) -> Option<ContentId> {
        self.equipped.remove(&slot)
    }
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct EquipItemRequest {
    pub entity: Entity,
    pub slot: EquipmentSlotKey,
    pub item: ContentId,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnequipItemRequest {
    pub entity: Entity,
    pub slot: EquipmentSlotKey,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct EquipmentOutcome {
    pub entity: Entity,
    pub slot: EquipmentSlotKey,
    pub result: Result<Option<ContentId>, EquipmentError>,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct RollLootRequest {
    pub loot_table: ContentId,
    pub recipient: Entity,
    pub difficulty: DungeonDifficulty,
    pub seed: u64,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct LootAwarded {
    pub recipient: Entity,
    pub loot_table: ContentId,
    pub items: Vec<(ContentId, u16)>,
}
