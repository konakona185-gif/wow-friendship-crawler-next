mod activation_tests;
mod cast_channel_tests;
mod classic_pack_abilities_tests;
mod passive_slot_tests;

use bevy::prelude::*;

use crate::character::{CharacterBuild, CharacterClass, CharacterRace};
use crate::combat::{
    AbilityActivationOutcome, AbilityCompleted, AbilityCooldowns, AbilityInterrupted,
    CombatAttributes, CombatLevel, CombatPlugin, CombatResources, CombatStats, EffectTrigger,
    Enemy, EnemyAi, HealthPool, KnownAbilities, ResourcePool, Target,
};
use crate::content::{
    AbilityActivation, AbilityDefinition, AbilityRange, AbilityTargeting, ContentDatabase,
    ContentId, ContentMetadata, ContentPackLoader, EffectDefinition, EffectKind, EffectMagnitude,
    EffectTarget, ResourceCost,
};
use crate::player::{Character, CharacterCommand, FellowshipRole};

pub(super) fn id(value: &str) -> ContentId {
    ContentId::new(format!("classic_1_12_1:{value}")).unwrap()
}

pub(super) fn pack_id() -> ContentId {
    ContentId::new("pack:classic_1_12_1").unwrap()
}

pub(super) fn metadata(content_id: ContentId, name: &str) -> ContentMetadata {
    ContentMetadata {
        id: content_id,
        pack_id: pack_id(),
        name: name.to_string(),
        description: String::new(),
        icon: None,
        tags: Vec::new(),
    }
}

pub(super) fn base_database() -> ContentDatabase {
    let mut database = ContentDatabase::new();
    ContentPackLoader::load_ron(
        &mut database,
        include_str!("../../../../content/packs/classic_1_12_1.ron"),
    )
    .unwrap();
    database
}

#[allow(clippy::too_many_arguments)]
pub(super) fn register_damage_ability(
    database: &mut ContentDatabase,
    ability_name: &str,
    effect_name: &str,
    activation: AbilityActivation,
    targeting: AbilityTargeting,
    range: AbilityRange,
    cooldown_seconds: f32,
    costs: Vec<ResourceCost>,
    class_restrictions: Vec<ContentId>,
    prerequisites: Vec<ContentId>,
) -> ContentId {
    let effect_id = id(effect_name);
    let effect_target = match targeting {
        AbilityTargeting::None | AbilityTargeting::SelfOnly => EffectTarget::Caster,
        AbilityTargeting::GroundLocation => EffectTarget::EnemiesInRadius { radius: 8.0 },
        AbilityTargeting::FriendlyUnit
        | AbilityTargeting::HostileUnit
        | AbilityTargeting::AnyUnit => EffectTarget::SelectedTarget,
    };

    database
        .register_effect(EffectDefinition {
            metadata: metadata(effect_id.clone(), effect_name),
            trigger: EffectTrigger::OnCast,
            target: effect_target,
            kind: EffectKind::Damage {
                amount: EffectMagnitude {
                    base: 25.0,
                    scaling: Vec::new(),
                },
                school: id("school.physical"),
            },
        })
        .unwrap();

    let ability_id = id(ability_name);
    database
        .register_ability(AbilityDefinition {
            metadata: metadata(ability_id.clone(), ability_name),
            activation,
            targeting,
            range,
            cooldown_seconds,
            costs,
            effects: vec![effect_id],
            class_restrictions,
            prerequisites,
        })
        .unwrap();

    ability_id
}

pub(super) fn setup_app(database: ContentDatabase) -> App {
    let mut app = App::new();
    app.insert_resource(database)
        .insert_resource(Time::<()>::default())
        .add_message::<crate::interaction::WorldObjectClicked>()
        .add_plugins(CombatPlugin);
    app
}

pub(super) fn single_resource(resource: &str, current: f32, maximum: f32) -> CombatResources {
    let mut resources = CombatResources::default();
    resources.insert(id(resource), ResourcePool::new(current, maximum).unwrap());
    resources
}

pub(super) fn spawn_player(
    app: &mut App,
    class: CharacterClass,
    position: Vec3,
    target: Option<Entity>,
    mana: f32,
) -> Entity {
    spawn_player_with_resource(app, class, position, target, "resource.mana", mana, 1000.0)
}

pub(super) fn spawn_player_with_resource(
    app: &mut App,
    class: CharacterClass,
    position: Vec3,
    target: Option<Entity>,
    resource_id: &str,
    amount: f32,
    maximum: f32,
) -> Entity {
    let race = match class {
        CharacterClass::Druid => CharacterRace::NightElf,
        CharacterClass::Hunter => CharacterRace::NightElf,
        CharacterClass::Shaman => CharacterRace::Orc,
        _ => CharacterRace::Human,
    };

    app.world_mut()
        .spawn((
            Character,
            FellowshipRole::Dps,
            CharacterBuild::new(race, class).unwrap(),
            CharacterCommand::default(),
            KnownAbilities::default(),
            AbilityCooldowns::default(),
            CombatLevel::new(60).unwrap(),
            CombatAttributes::default(),
            CombatStats {
                current_health: 2000.0,
                max_health: 2000.0,
                resource: amount,
            },
            HealthPool::new(2000.0, 2000.0).unwrap(),
            single_resource(resource_id, amount, maximum),
            Target { entity: target },
            Transform::from_translation(position),
        ))
        .id()
}

pub(super) fn spawn_enemy(app: &mut App, position: Vec3, health: f32) -> Entity {
    app.world_mut()
        .spawn((
            Enemy,
            EnemyAi::default(),
            CombatLevel::new(60).unwrap(),
            CombatAttributes::default(),
            CombatStats {
                current_health: health,
                max_health: health,
                resource: 0.0,
            },
            HealthPool::new(health, health).unwrap(),
            Transform::from_translation(position),
        ))
        .id()
}

pub(super) fn read_outcomes(app: &mut App) -> Vec<AbilityActivationOutcome> {
    let mut reader = app
        .world_mut()
        .resource_mut::<Messages<AbilityActivationOutcome>>();
    reader.drain().collect()
}

pub(super) fn read_completed(app: &mut App) -> Vec<AbilityCompleted> {
    let mut reader = app.world_mut().resource_mut::<Messages<AbilityCompleted>>();
    reader.drain().collect()
}

pub(super) fn read_interrupts(app: &mut App) -> Vec<AbilityInterrupted> {
    let mut reader = app
        .world_mut()
        .resource_mut::<Messages<AbilityInterrupted>>();
    reader.drain().collect()
}
