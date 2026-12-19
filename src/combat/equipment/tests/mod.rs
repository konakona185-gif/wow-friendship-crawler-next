mod equipment_tests;
mod loot_tests;

use bevy::prelude::*;

use crate::character::{CharacterBuild, CharacterClass, CharacterRace};
use crate::combat::{
    CombatAttributes, CombatEffectSubscriptions, CombatLevel, CombatPlugin, CombatStats, Equipment,
    HealthPool, Inventory, KnownAbilities, Target,
};
use crate::content::{ContentDatabase, ContentId, ContentPackLoader};
use crate::player::{Character, CharacterCommand, FellowshipRole};

pub(super) fn id(value: &str) -> ContentId {
    ContentId::new(format!("classic_1_12_1:{value}")).unwrap()
}

pub(super) fn classic_database() -> ContentDatabase {
    let mut database = ContentDatabase::new();
    ContentPackLoader::load_ron(
        &mut database,
        include_str!("../../../../content/packs/classic_1_12_1.ron"),
    )
    .unwrap();
    database
}

pub(super) fn setup_app(database: ContentDatabase) -> App {
    let mut app = App::new();
    app.insert_resource(database)
        .insert_resource(Time::<()>::default())
        .add_message::<crate::interaction::WorldObjectClicked>()
        .add_plugins(CombatPlugin);
    app
}

pub(super) fn spawn_character(app: &mut App, class: CharacterClass, level: u32) -> Entity {
    let race = match class {
        CharacterClass::Druid => CharacterRace::NightElf,
        CharacterClass::Shaman => CharacterRace::Orc,
        _ => CharacterRace::Human,
    };
    app.world_mut()
        .spawn((
            Character,
            FellowshipRole::Dps,
            CharacterBuild::new(race, class).unwrap(),
            CharacterCommand::default(),
            CombatLevel::new(level).unwrap(),
            CombatAttributes::default(),
            CombatEffectSubscriptions::default(),
            KnownAbilities::default(),
            Equipment::default(),
            Inventory::default(),
            CombatStats {
                current_health: 1000.0,
                max_health: 1000.0,
                resource: 0.0,
            },
            HealthPool::new(1000.0, 1000.0).unwrap(),
            Target { entity: None },
            Transform::default(),
        ))
        .id()
}
