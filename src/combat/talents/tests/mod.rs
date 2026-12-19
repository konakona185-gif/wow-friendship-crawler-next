mod allocation_tests;
mod classic_builds_tests;

use bevy::prelude::*;

use crate::character::{CharacterBuild, CharacterClass, CharacterRace};
use crate::combat::{
    CombatAttributes, CombatLevel, CombatPlugin, CombatResources, CombatStats, HealthPool,
    KnownAbilities, ResourcePool, TalentAllocation, TalentAllocationOutcome, Target,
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

pub(super) fn spawn_character(
    app: &mut App,
    class: CharacterClass,
    resource_id: &str,
    resource_amount: f32,
) -> Entity {
    let race = match class {
        CharacterClass::Druid => CharacterRace::NightElf,
        CharacterClass::Shaman => CharacterRace::Orc,
        _ => CharacterRace::Human,
    };
    let mut resources = CombatResources::default();
    resources.insert(
        id(resource_id),
        ResourcePool::new(resource_amount, 1000.0).unwrap(),
    );

    app.world_mut()
        .spawn((
            Character,
            FellowshipRole::Dps,
            CharacterBuild::new(race, class).unwrap(),
            CharacterCommand::default(),
            KnownAbilities::default(),
            TalentAllocation::default(),
            CombatLevel::new(60).unwrap(),
            CombatAttributes::default(),
            CombatStats {
                current_health: 2000.0,
                max_health: 2000.0,
                resource: resource_amount,
            },
            HealthPool::new(2000.0, 2000.0).unwrap(),
            resources,
            Target { entity: None },
            Transform::from_xyz(0.0, 0.0, 0.0),
        ))
        .id()
}

pub(super) fn read_talent_outcomes(app: &mut App) -> Vec<TalentAllocationOutcome> {
    let mut reader = app
        .world_mut()
        .resource_mut::<Messages<TalentAllocationOutcome>>();
    reader.drain().collect()
}
