mod state;
mod systems;

#[cfg(test)]
mod tests;

pub use state::{
    EquipItemRequest, Equipment, EquipmentError, EquipmentOutcome, EquipmentSlotKey, Inventory,
    InventoryError, InventoryItemStack, LootAwarded, RollLootRequest, UnequipItemRequest,
    DEFAULT_INVENTORY_SLOTS,
};
pub use systems::roll_loot_table;

pub(super) use systems::{
    process_equipment_requests_system, process_loot_rolls_system,
    sync_equipment_stats_and_abilities_system,
};
