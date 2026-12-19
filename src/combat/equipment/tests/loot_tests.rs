use super::*;
use crate::character::CharacterClass;
use crate::combat::{
    roll_loot_table, ActiveDungeonRun, HealthPool, Inventory, LootAwarded, RollLootRequest,
    StartDungeonRunRequest,
};
use crate::content::DungeonDifficulty;

fn drain_loot(app: &mut App) -> Vec<LootAwarded> {
    let mut reader = app.world_mut().resource_mut::<Messages<LootAwarded>>();
    reader.drain().collect()
}

#[test]
fn loot_table_respects_difficulty_filter_and_guaranteed_drops() {
    let database = classic_database();
    let table = database.loot_table(&id("loot.deadmines_boss")).unwrap();

    let normal_drops = roll_loot_table(table, DungeonDifficulty::Normal, 42);
    assert!(normal_drops
        .iter()
        .any(|(item, _)| item == &id("item.cruel_barb")));
    assert!(!normal_drops
        .iter()
        .any(|(item, _)| item == &id("item.vancleef_signet")));

    let heroic_drops = roll_loot_table(table, DungeonDifficulty::Heroic, 99);
    assert!(heroic_drops
        .iter()
        .any(|(item, _)| item == &id("item.cruel_barb")));
}

#[test]
fn completing_deadmines_awards_dungeon_loot_to_inventory() {
    let database = classic_database();
    let mut app = setup_app(database);
    let player = spawn_character(&mut app, CharacterClass::Warrior, 60);

    app.world_mut().write_message(RollLootRequest {
        loot_table: id("loot.deadmines_boss"),
        recipient: player,
        difficulty: DungeonDifficulty::Mythic,
        seed: 7,
    });
    app.update();

    let awarded = drain_loot(&mut app);
    assert_eq!(awarded.len(), 1);
    assert!(
        app.world()
            .get::<Inventory>(player)
            .unwrap()
            .count_of(&id("item.cruel_barb"))
            >= 1
    );

    app.world_mut().write_message(StartDungeonRunRequest {
        dungeon_id: id("dungeon.deadmines"),
        difficulty: DungeonDifficulty::Normal,
        origin: Vec3::new(0.0, 0.0, 50.0),
    });
    app.update();

    for _ in 0..2 {
        let enemies = app
            .world()
            .resource::<ActiveDungeonRun>()
            .spawned_enemies
            .clone();
        for enemy in enemies {
            app.world_mut()
                .get_mut::<HealthPool>(enemy)
                .unwrap()
                .set_current(0.0)
                .unwrap();
        }
        app.update();
        app.update();
    }

    assert!(app.world().resource::<ActiveDungeonRun>().completed);
    let awarded = drain_loot(&mut app);
    assert!(!awarded.is_empty());
    assert!(
        app.world()
            .get::<Inventory>(player)
            .unwrap()
            .count_of(&id("item.cruel_barb"))
            >= 2
    );
}
