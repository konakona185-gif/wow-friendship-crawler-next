use super::{
    AbilityDefinition, AuraDefinition, ClassDefinition, CombatAttributeDefinition, ContentDatabase,
    ContentDatabaseError, ContentId, ContentMetadata, ContentOverrideRecord, ContentPackManifest,
    CreatureDefinition, DamageSchoolDefinition, DungeonDefinition, EffectDefinition,
    EnemyArchetypeDefinition, FormulaDefinition, ItemDefinition, LootTableDefinition,
    ResourceDefinition, SpecializationDefinition, TalentDefinition, TalentTreeDefinition,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ContentSlotKind {
    Effect,
    Aura,
    Creature,
    DamageSchool,
    CombatAttribute,
    Resource,
    Ability,
    TalentTree,
    Talent,
    EnemyArchetype,
    Dungeon,
    Item,
    LootTable,
    Class,
    Specialization,
    Formula,
}

impl ContentDatabase {
    pub fn register_pack(
        &mut self,
        manifest: ContentPackManifest,
    ) -> Result<(), ContentDatabaseError> {
        self.packs
            .register(manifest)
            .map_err(ContentDatabaseError::InvalidPackRegistry)
    }

    pub fn register_effect(
        &mut self,
        effect: EffectDefinition,
    ) -> Result<(), ContentDatabaseError> {
        effect
            .validate()
            .map_err(ContentDatabaseError::InvalidEffect)?;

        self.validate_content_slot(&effect.metadata, ContentSlotKind::Effect)?;

        let id = effect.metadata.id.clone();
        self.effects.insert(id, effect);

        Ok(())
    }

    pub fn register_aura(&mut self, aura: AuraDefinition) -> Result<(), ContentDatabaseError> {
        aura.validate().map_err(ContentDatabaseError::InvalidAura)?;

        self.validate_content_slot(&aura.metadata, ContentSlotKind::Aura)?;

        let id = aura.metadata.id.clone();
        self.auras.insert(id, aura);

        Ok(())
    }

    pub fn register_creature(
        &mut self,
        creature: CreatureDefinition,
    ) -> Result<(), ContentDatabaseError> {
        creature
            .validate()
            .map_err(ContentDatabaseError::InvalidCreature)?;

        self.validate_content_slot(&creature.metadata, ContentSlotKind::Creature)?;

        let id = creature.metadata.id.clone();
        self.creatures.insert(id, creature);

        Ok(())
    }

    pub fn register_damage_school(
        &mut self,
        school: DamageSchoolDefinition,
    ) -> Result<(), ContentDatabaseError> {
        school
            .validate()
            .map_err(ContentDatabaseError::InvalidDamageSchool)?;

        self.validate_content_slot(&school.metadata, ContentSlotKind::DamageSchool)?;

        let id = school.metadata.id.clone();
        self.damage_schools.insert(id, school);

        Ok(())
    }

    pub fn register_combat_attribute(
        &mut self,
        attribute: CombatAttributeDefinition,
    ) -> Result<(), ContentDatabaseError> {
        attribute
            .validate()
            .map_err(ContentDatabaseError::InvalidCombatAttribute)?;

        self.validate_content_slot(&attribute.metadata, ContentSlotKind::CombatAttribute)?;

        let id = attribute.metadata.id.clone();
        self.combat_attributes.insert(id, attribute);

        Ok(())
    }

    pub fn register_resource(
        &mut self,
        resource: ResourceDefinition,
    ) -> Result<(), ContentDatabaseError> {
        resource
            .validate()
            .map_err(ContentDatabaseError::InvalidResource)?;

        self.validate_content_slot(&resource.metadata, ContentSlotKind::Resource)?;

        let id = resource.metadata.id.clone();
        self.resources.insert(id, resource);

        Ok(())
    }

    pub fn register_ability(
        &mut self,
        ability: AbilityDefinition,
    ) -> Result<(), ContentDatabaseError> {
        ability
            .validate()
            .map_err(ContentDatabaseError::InvalidAbility)?;

        self.validate_content_slot(&ability.metadata, ContentSlotKind::Ability)?;

        let id = ability.metadata.id.clone();
        self.abilities.insert(id, ability);

        Ok(())
    }

    pub fn register_talent_tree(
        &mut self,
        tree: TalentTreeDefinition,
    ) -> Result<(), ContentDatabaseError> {
        tree.validate()
            .map_err(ContentDatabaseError::InvalidTalentTree)?;

        self.validate_content_slot(&tree.metadata, ContentSlotKind::TalentTree)?;

        let id = tree.metadata.id.clone();
        self.talent_trees.insert(id, tree);

        Ok(())
    }

    pub fn register_talent(
        &mut self,
        talent: TalentDefinition,
    ) -> Result<(), ContentDatabaseError> {
        talent
            .validate()
            .map_err(ContentDatabaseError::InvalidTalent)?;

        self.validate_content_slot(&talent.metadata, ContentSlotKind::Talent)?;

        let id = talent.metadata.id.clone();
        self.talents.insert(id, talent);

        Ok(())
    }

    pub fn register_enemy_archetype(
        &mut self,
        archetype: EnemyArchetypeDefinition,
    ) -> Result<(), ContentDatabaseError> {
        archetype
            .validate()
            .map_err(ContentDatabaseError::InvalidEnemyArchetype)?;

        self.validate_content_slot(&archetype.metadata, ContentSlotKind::EnemyArchetype)?;

        let id = archetype.metadata.id.clone();
        self.enemy_archetypes.insert(id, archetype);

        Ok(())
    }

    pub fn register_dungeon(
        &mut self,
        dungeon: DungeonDefinition,
    ) -> Result<(), ContentDatabaseError> {
        dungeon
            .validate()
            .map_err(ContentDatabaseError::InvalidDungeon)?;

        self.validate_content_slot(&dungeon.metadata, ContentSlotKind::Dungeon)?;

        let id = dungeon.metadata.id.clone();
        self.dungeons.insert(id, dungeon);

        Ok(())
    }

    pub fn register_item(&mut self, item: ItemDefinition) -> Result<(), ContentDatabaseError> {
        item.validate().map_err(ContentDatabaseError::InvalidItem)?;

        self.validate_content_slot(&item.metadata, ContentSlotKind::Item)?;

        let id = item.metadata.id.clone();
        self.items.insert(id, item);

        Ok(())
    }

    pub fn register_loot_table(
        &mut self,
        loot_table: LootTableDefinition,
    ) -> Result<(), ContentDatabaseError> {
        loot_table
            .validate()
            .map_err(ContentDatabaseError::InvalidLootTable)?;

        self.validate_content_slot(&loot_table.metadata, ContentSlotKind::LootTable)?;

        let id = loot_table.metadata.id.clone();
        self.loot_tables.insert(id, loot_table);

        Ok(())
    }

    pub fn register_class(
        &mut self,
        class_def: ClassDefinition,
    ) -> Result<(), ContentDatabaseError> {
        class_def
            .validate()
            .map_err(ContentDatabaseError::InvalidExpansionDefinition)?;

        self.validate_content_slot(&class_def.metadata, ContentSlotKind::Class)?;

        let id = class_def.metadata.id.clone();
        self.classes.insert(id, class_def);

        Ok(())
    }

    pub fn register_specialization(
        &mut self,
        spec: SpecializationDefinition,
    ) -> Result<(), ContentDatabaseError> {
        spec.validate()
            .map_err(ContentDatabaseError::InvalidExpansionDefinition)?;

        self.validate_content_slot(&spec.metadata, ContentSlotKind::Specialization)?;

        let id = spec.metadata.id.clone();
        self.specializations.insert(id, spec);

        Ok(())
    }

    pub fn register_formula(
        &mut self,
        formula: FormulaDefinition,
    ) -> Result<(), ContentDatabaseError> {
        formula
            .validate()
            .map_err(ContentDatabaseError::InvalidExpansionDefinition)?;

        self.validate_content_slot(&formula.metadata, ContentSlotKind::Formula)?;

        let id = formula.metadata.id.clone();
        self.formulas.insert(id, formula);

        Ok(())
    }

    fn validate_content_slot(
        &mut self,
        metadata: &ContentMetadata,
        target_kind: ContentSlotKind,
    ) -> Result<(), ContentDatabaseError> {
        let Some(manifest) = self.packs.get(&metadata.pack_id) else {
            return Err(ContentDatabaseError::UnknownPack(metadata.pack_id.clone()));
        };
        let overriding_priority = manifest.priority;

        let id = &metadata.id;
        let existing = self.find_existing_content(id);

        let Some((existing_kind, existing_pack)) = existing else {
            return Ok(());
        };

        if existing_kind != target_kind {
            return Err(ContentDatabaseError::CrossKindOverride(id.clone()));
        }

        if !self.packs.can_override(&metadata.pack_id, &existing_pack) {
            return Err(ContentDatabaseError::DuplicateContent(id.clone()));
        }

        self.overrides.push(ContentOverrideRecord {
            content_id: id.clone(),
            replaced_pack: existing_pack,
            overriding_pack: metadata.pack_id.clone(),
            overriding_priority,
        });

        Ok(())
    }

    fn find_existing_content(&self, id: &ContentId) -> Option<(ContentSlotKind, ContentId)> {
        if let Some(entry) = self.effects.get(id) {
            return Some((ContentSlotKind::Effect, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.auras.get(id) {
            return Some((ContentSlotKind::Aura, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.creatures.get(id) {
            return Some((ContentSlotKind::Creature, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.damage_schools.get(id) {
            return Some((
                ContentSlotKind::DamageSchool,
                entry.metadata.pack_id.clone(),
            ));
        }
        if let Some(entry) = self.combat_attributes.get(id) {
            return Some((
                ContentSlotKind::CombatAttribute,
                entry.metadata.pack_id.clone(),
            ));
        }
        if let Some(entry) = self.resources.get(id) {
            return Some((ContentSlotKind::Resource, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.abilities.get(id) {
            return Some((ContentSlotKind::Ability, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.talent_trees.get(id) {
            return Some((ContentSlotKind::TalentTree, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.talents.get(id) {
            return Some((ContentSlotKind::Talent, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.enemy_archetypes.get(id) {
            return Some((
                ContentSlotKind::EnemyArchetype,
                entry.metadata.pack_id.clone(),
            ));
        }
        if let Some(entry) = self.dungeons.get(id) {
            return Some((ContentSlotKind::Dungeon, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.items.get(id) {
            return Some((ContentSlotKind::Item, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.loot_tables.get(id) {
            return Some((ContentSlotKind::LootTable, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.classes.get(id) {
            return Some((ContentSlotKind::Class, entry.metadata.pack_id.clone()));
        }
        if let Some(entry) = self.specializations.get(id) {
            return Some((
                ContentSlotKind::Specialization,
                entry.metadata.pack_id.clone(),
            ));
        }
        if let Some(entry) = self.formulas.get(id) {
            return Some((ContentSlotKind::Formula, entry.metadata.pack_id.clone()));
        }
        None
    }
}
