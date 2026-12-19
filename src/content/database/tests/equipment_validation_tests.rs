use super::*;
use crate::content::{
    EquipmentSlot, ItemAffix, ItemDefinition, ItemRarity, ItemStatModifier, LootDropEntry,
    LootTableDefinition,
};

fn test_item() -> ItemDefinition {
    ItemDefinition {
        metadata: metadata("classic:item.sword", "Sword"),
        slot: EquipmentSlot::MainHand,
        rarity: ItemRarity::Rare,
        item_level: 20,
        required_level: 10,
        class_restrictions: Vec::new(),
        modifiers: vec![ItemStatModifier {
            stat: ContentId::new("classic:stat.armor").unwrap(),
            amount: 15.0,
        }],
        affixes: vec![ItemAffix {
            id: "of_stone".to_string(),
            name: "of Stone".to_string(),
            modifiers: vec![ItemStatModifier {
                stat: ContentId::new("classic:stat.armor").unwrap(),
                amount: 5.0,
            }],
        }],
        passive_effects: Vec::new(),
        granted_abilities: Vec::new(),
        max_stack: 1,
    }
}

fn test_loot_table() -> LootTableDefinition {
    LootTableDefinition {
        metadata: metadata("classic:loot.chest", "Chest"),
        roll_count: 1,
        guaranteed_drops: vec![ContentId::new("classic:item.sword").unwrap()],
        entries: vec![LootDropEntry {
            item: ContentId::new("classic:item.sword").unwrap(),
            weight: 1.0,
            min_quantity: 1,
            max_quantity: 1,
            min_difficulty: None,
        }],
        dungeon_reward: None,
    }
}

#[test]
fn valid_item_and_loot_table_pass_database_validation() {
    let mut database = database_with_classic_pack();
    database
        .register_combat_attribute(combat_attribute())
        .unwrap();
    database.register_item(test_item()).unwrap();
    database.register_loot_table(test_loot_table()).unwrap();

    assert!(database.validate().is_ok());
}

#[test]
fn item_missing_stat_reference_fails_validation() {
    let mut database = database_with_classic_pack();
    database.register_item(test_item()).unwrap();

    assert_eq!(
        database.validate(),
        Err(ContentDatabaseError::MissingReference {
            owner: ContentId::new("classic:item.sword").unwrap(),
            reference: ContentId::new("classic:stat.armor").unwrap(),
        })
    );
}
