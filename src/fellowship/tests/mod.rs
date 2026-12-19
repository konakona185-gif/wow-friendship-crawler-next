mod network_sync_tests;
mod party_synergy_tests;

use std::time::Duration;

use bevy::prelude::*;

use crate::character::{CharacterBuild, CharacterClass, CharacterRace};
use crate::combat::{CombatAttributes, CombatLevel, CombatPlugin, CombatStats, HealthPool, Target};
use crate::content::{ContentDatabase, ContentId, ContentPackLoader};
use crate::fellowship::FellowshipPlugin;
use crate::player::{Character, CharacterCommand, FellowshipRole, PlayerId};

pub(super) fn id(value: &str) -> ContentId {
    ContentId::new(format!("classic_1_12_1:{value}")).unwrap()
}

pub(super) fn classic_database() -> ContentDatabase {
    let mut database = ContentDatabase::new();
    ContentPackLoader::load_ron(
        &mut database,
        include_str!("../../../content/packs/classic_1_12_1.ron"),
    )
    .unwrap();
    database
}

pub(super) fn setup_app() -> App {
    let mut app = App::new();
    app.insert_resource(classic_database())
        .insert_resource(Time::<()>::default())
        .add_message::<crate::interaction::WorldObjectClicked>()
        .add_plugins((CombatPlugin, FellowshipPlugin));
    app
}

pub(super) fn advance_seconds(app: &mut App, seconds: f32) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f32(seconds));
}

pub(super) fn spawn_member(
    app: &mut App,
    player_id: u64,
    class: CharacterClass,
    role: FellowshipRole,
    pos: Vec3,
) -> Entity {
    let race = match class {
        CharacterClass::Druid => CharacterRace::NightElf,
        CharacterClass::Shaman => CharacterRace::Orc,
        _ => CharacterRace::Human,
    };
    app.world_mut()
        .spawn((
            Character,
            PlayerId(player_id),
            role,
            CharacterBuild::new(race, class).unwrap(),
            CharacterCommand::default(),
            CombatLevel::new(60).unwrap(),
            CombatAttributes::default(),
            CombatStats {
                current_health: 1000.0,
                max_health: 1000.0,
                resource: 0.0,
            },
            HealthPool::new(1000.0, 1000.0).unwrap(),
            Target { entity: None },
            Transform::from_translation(pos),
            GlobalTransform::default(),
        ))
        .id()
}
