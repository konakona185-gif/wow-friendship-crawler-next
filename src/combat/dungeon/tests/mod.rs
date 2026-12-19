mod boss_dungeon_tests;
mod enemy_abilities_tests;

use std::time::Duration;

use bevy::prelude::*;

use crate::character::{CharacterBuild, CharacterClass, CharacterRace};
use crate::combat::{CombatAttributes, CombatLevel, CombatPlugin, CombatStats, HealthPool, Target};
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

pub(super) fn advance_and_update(app: &mut App, seconds: f32) {
    if seconds > 0.0 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
    }
    app.update();
}

pub(super) fn spawn_player(app: &mut App, position: Vec3, health: f32) -> Entity {
    app.world_mut()
        .spawn((
            Character,
            FellowshipRole::Tank,
            CharacterBuild::new(CharacterRace::Human, CharacterClass::Warrior).unwrap(),
            CharacterCommand::default(),
            CombatLevel::new(60).unwrap(),
            CombatAttributes::default(),
            CombatStats {
                current_health: health,
                max_health: health,
                resource: 0.0,
            },
            HealthPool::new(health, health).unwrap(),
            Target { entity: None },
            Transform::from_translation(position),
            GlobalTransform::default(),
        ))
        .id()
}
