use super::{
    AbilityDefinition, AuraDefinition, ClassDefinition, CombatAttributeDefinition, ContentDatabase,
    ContentDatabaseError, ContentId, ContentOverrideRecord, ContentPackManifest,
    ContentPackRegistry, CreatureDefinition, DamageSchoolDefinition, DungeonDefinition,
    EffectDefinition, EnemyArchetypeDefinition, FormulaDefinition, ItemDefinition,
    LootTableDefinition, ResourceDefinition, SpecializationDefinition, TalentDefinition,
    TalentTreeDefinition,
};

impl ContentDatabase {
    pub fn effect(&self, id: &ContentId) -> Option<&EffectDefinition> {
        self.effects.get(id)
    }

    pub fn aura(&self, id: &ContentId) -> Option<&AuraDefinition> {
        self.auras.get(id)
    }

    pub fn creature(&self, id: &ContentId) -> Option<&CreatureDefinition> {
        self.creatures.get(id)
    }

    pub fn damage_school(&self, id: &ContentId) -> Option<&DamageSchoolDefinition> {
        self.damage_schools.get(id)
    }

    pub fn combat_attribute(&self, id: &ContentId) -> Option<&CombatAttributeDefinition> {
        self.combat_attributes.get(id)
    }

    pub fn resource(&self, id: &ContentId) -> Option<&ResourceDefinition> {
        self.resources.get(id)
    }

    pub fn ability(&self, id: &ContentId) -> Option<&AbilityDefinition> {
        self.abilities.get(id)
    }

    pub fn talent_tree(&self, id: &ContentId) -> Option<&TalentTreeDefinition> {
        self.talent_trees.get(id)
    }

    pub fn talent(&self, id: &ContentId) -> Option<&TalentDefinition> {
        self.talents.get(id)
    }

    pub fn enemy_archetype(&self, id: &ContentId) -> Option<&EnemyArchetypeDefinition> {
        self.enemy_archetypes.get(id)
    }

    pub fn dungeon(&self, id: &ContentId) -> Option<&DungeonDefinition> {
        self.dungeons.get(id)
    }

    pub fn item(&self, id: &ContentId) -> Option<&ItemDefinition> {
        self.items.get(id)
    }

    pub fn loot_table(&self, id: &ContentId) -> Option<&LootTableDefinition> {
        self.loot_tables.get(id)
    }

    pub fn loot_tables(&self) -> impl Iterator<Item = &LootTableDefinition> {
        self.loot_tables.values()
    }

    pub fn class_definition(&self, id: &ContentId) -> Option<&ClassDefinition> {
        self.classes.get(id)
    }

    pub fn specialization(&self, id: &ContentId) -> Option<&SpecializationDefinition> {
        self.specializations.get(id)
    }

    pub fn formula(&self, id: &ContentId) -> Option<&FormulaDefinition> {
        self.formulas.get(id)
    }

    pub fn overrides(&self) -> &[ContentOverrideRecord] {
        &self.overrides
    }

    pub fn packs(&self) -> &ContentPackRegistry {
        &self.packs
    }

    pub fn effect_count(&self) -> usize {
        self.effects.len()
    }

    pub fn aura_count(&self) -> usize {
        self.auras.len()
    }

    pub fn creature_count(&self) -> usize {
        self.creatures.len()
    }

    pub fn damage_school_count(&self) -> usize {
        self.damage_schools.len()
    }

    pub fn combat_attribute_count(&self) -> usize {
        self.combat_attributes.len()
    }

    pub fn resource_count(&self) -> usize {
        self.resources.len()
    }

    pub fn ability_count(&self) -> usize {
        self.abilities.len()
    }

    pub fn talent_tree_count(&self) -> usize {
        self.talent_trees.len()
    }

    pub fn talent_count(&self) -> usize {
        self.talents.len()
    }

    pub fn enemy_archetype_count(&self) -> usize {
        self.enemy_archetypes.len()
    }

    pub fn dungeon_count(&self) -> usize {
        self.dungeons.len()
    }

    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    pub fn loot_table_count(&self) -> usize {
        self.loot_tables.len()
    }

    pub fn class_count(&self) -> usize {
        self.classes.len()
    }

    pub fn specialization_count(&self) -> usize {
        self.specializations.len()
    }

    pub fn formula_count(&self) -> usize {
        self.formulas.len()
    }

    pub fn content_count(&self) -> usize {
        self.effect_count()
            + self.aura_count()
            + self.creature_count()
            + self.damage_school_count()
            + self.combat_attribute_count()
            + self.resource_count()
            + self.ability_count()
            + self.talent_tree_count()
            + self.talent_count()
            + self.enemy_archetype_count()
            + self.dungeon_count()
            + self.item_count()
            + self.loot_table_count()
            + self.class_count()
            + self.specialization_count()
            + self.formula_count()
    }

    pub fn pack_load_order(&self) -> Result<Vec<&ContentPackManifest>, ContentDatabaseError> {
        self.packs
            .load_order()
            .map_err(ContentDatabaseError::InvalidPackRegistry)
    }
}
