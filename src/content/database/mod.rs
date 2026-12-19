mod lookup;
mod registration;
mod validation;

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use bevy::prelude::Resource;

use super::{
    AbilityDefinition, AuraDefinition, ClassDefinition, CombatAttributeDefinition, ContentId,
    ContentMetadata, ContentPackManifest, ContentPackRegistry, CreatureDefinition,
    DamageSchoolDefinition, DungeonDefinition, EffectDefinition, EnemyArchetypeDefinition,
    FormulaDefinition, ItemDefinition, LootTableDefinition, ResourceDefinition,
    SpecializationDefinition, TalentDefinition, TalentTreeDefinition,
};

pub use validation::ContentDatabaseError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentOverrideRecord {
    pub content_id: ContentId,
    pub replaced_pack: ContentId,
    pub overriding_pack: ContentId,
    pub overriding_priority: i32,
}

#[derive(Clone, Debug, Default, Resource)]
pub struct ContentDatabase {
    packs: ContentPackRegistry,
    effects: HashMap<ContentId, EffectDefinition>,
    auras: HashMap<ContentId, AuraDefinition>,
    creatures: HashMap<ContentId, CreatureDefinition>,
    damage_schools: HashMap<ContentId, DamageSchoolDefinition>,
    combat_attributes: HashMap<ContentId, CombatAttributeDefinition>,
    resources: HashMap<ContentId, ResourceDefinition>,
    abilities: HashMap<ContentId, AbilityDefinition>,
    talent_trees: HashMap<ContentId, TalentTreeDefinition>,
    talents: HashMap<ContentId, TalentDefinition>,
    enemy_archetypes: HashMap<ContentId, EnemyArchetypeDefinition>,
    dungeons: HashMap<ContentId, DungeonDefinition>,
    items: HashMap<ContentId, ItemDefinition>,
    loot_tables: HashMap<ContentId, LootTableDefinition>,
    classes: HashMap<ContentId, ClassDefinition>,
    specializations: HashMap<ContentId, SpecializationDefinition>,
    formulas: HashMap<ContentId, FormulaDefinition>,
    overrides: Vec<ContentOverrideRecord>,
}

impl ContentDatabase {
    pub fn new() -> Self {
        Self::default()
    }
}
