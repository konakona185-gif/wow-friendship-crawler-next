use super::*;
use crate::character::CharacterClass;
use crate::combat::{
    CombatAttributes, CombatEffectSubscriptions, EquipItemRequest, Equipment, EquipmentError,
    EquipmentOutcome, EquipmentSlotKey, Inventory, UnequipItemRequest,
};

fn drain_outcomes(app: &mut App) -> Vec<EquipmentOutcome> {
    let mut reader = app.world_mut().resource_mut::<Messages<EquipmentOutcome>>();
    reader.drain().collect()
}

#[test]
fn equip_and_unequip_item_syncs_attributes_affixes_passives_and_inventory() {
    let database = classic_database();
    let mut app = setup_app(database);
    let player = spawn_character(&mut app, CharacterClass::Warrior, 60);

    {
        let db = app.world().resource::<ContentDatabase>().clone();
        let mut inv = app.world_mut().get_mut::<Inventory>(player).unwrap();
        inv.add_item(id("item.cruel_barb"), 1, &db).unwrap();
        inv.add_item(id("item.vancleef_signet"), 1, &db).unwrap();
    }

    app.world_mut().write_message(EquipItemRequest {
        entity: player,
        slot: EquipmentSlotKey::MainHand,
        item: id("item.cruel_barb"),
    });
    app.world_mut().write_message(EquipItemRequest {
        entity: player,
        slot: EquipmentSlotKey::Finger1,
        item: id("item.vancleef_signet"),
    });
    app.update();

    let outcomes = drain_outcomes(&mut app);
    assert_eq!(outcomes.len(), 2);
    assert!(outcomes.iter().all(|o| o.result.is_ok()));

    let attrs = app.world().get::<CombatAttributes>(player).unwrap();
    assert_eq!(attrs.value(&id("stat.attack_power")), 22.0);
    assert_eq!(attrs.value(&id("stat.spell_power")), 8.0);

    let subs = app
        .world()
        .get::<CombatEffectSubscriptions>(player)
        .unwrap();
    assert!(subs.contains(&id("effect.relentless_strikes_refund")));

    let inv = app.world().get::<Inventory>(player).unwrap();
    assert_eq!(inv.count_of(&id("item.cruel_barb")), 0);
    assert_eq!(inv.count_of(&id("item.vancleef_signet")), 0);

    app.world_mut().write_message(UnequipItemRequest {
        entity: player,
        slot: EquipmentSlotKey::MainHand,
    });
    app.update();

    let attrs = app.world().get::<CombatAttributes>(player).unwrap();
    assert_eq!(attrs.value(&id("stat.attack_power")), 6.0);
    let inv = app.world().get::<Inventory>(player).unwrap();
    assert_eq!(inv.count_of(&id("item.cruel_barb")), 1);
    assert_eq!(
        app.world()
            .get::<Equipment>(player)
            .unwrap()
            .equipped_count(),
        1
    );
}

#[test]
fn equipment_enforces_level_slot_and_class_restrictions() {
    let database = classic_database();
    let mut app = setup_app(database);
    let low_mage = spawn_character(&mut app, CharacterClass::Mage, 10);

    {
        let db = app.world().resource::<ContentDatabase>().clone();
        let mut inv = app.world_mut().get_mut::<Inventory>(low_mage).unwrap();
        inv.add_item(id("item.cruel_barb"), 1, &db).unwrap();
        inv.add_item(id("item.defias_rapier"), 1, &db).unwrap();
    }

    app.world_mut().write_message(EquipItemRequest {
        entity: low_mage,
        slot: EquipmentSlotKey::MainHand,
        item: id("item.cruel_barb"),
    });
    app.update();

    let outcomes = drain_outcomes(&mut app);
    assert!(matches!(
        outcomes[0].result,
        Err(EquipmentError::LevelRequirementNotMet {
            required_level: 18,
            actual_level: 10
        })
    ));

    let high_mage = spawn_character(&mut app, CharacterClass::Mage, 60);
    {
        let db = app.world().resource::<ContentDatabase>().clone();
        app.world_mut()
            .get_mut::<Inventory>(high_mage)
            .unwrap()
            .add_item(id("item.defias_rapier"), 1, &db)
            .unwrap();
    }

    app.world_mut().write_message(EquipItemRequest {
        entity: high_mage,
        slot: EquipmentSlotKey::OffHand,
        item: id("item.defias_rapier"),
    });
    app.update();

    let outcomes = drain_outcomes(&mut app);
    assert_eq!(outcomes[0].result, Err(EquipmentError::ClassRestricted));
}
