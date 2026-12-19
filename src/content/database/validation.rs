use super::super::{
    AbilityValidationError, AuraValidationError, CombatAttributeValidationError,
    ContentPackRegistryError, CreatureValidationError, DamageSchoolMitigation,
    DamageSchoolValidationError, DungeonValidationError, EffectKind, EffectMagnitude,
    EffectValidationError, EquipmentValidationError, ExpansionValidationError,
    ResourceValidationError, TalentValidationError,
};
use super::{ContentDatabase, ContentId, TalentDefinition};
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};

impl ContentDatabase {
    pub fn validate(&self) -> Result<(), ContentDatabaseError> {
        self.pack_load_order()?;

        self.validate_damage_school_references()?;
        self.validate_creature_definitions()?;
        self.validate_aura_definitions()?;
        self.validate_effect_references()?;
        self.validate_ability_references()?;
        self.validate_talent_references()?;
        self.validate_talent_prerequisite_cycles()?;
        self.validate_enemy_archetype_references()?;
        self.validate_dungeon_references()?;
        self.validate_item_references()?;
        self.validate_loot_table_references()?;
        self.validate_expansion_references()?;

        Ok(())
    }

    fn validate_damage_school_references(&self) -> Result<(), ContentDatabaseError> {
        for (id, school) in &self.damage_schools {
            let components = match &school.mitigation {
                DamageSchoolMitigation::Composite { components } => components.as_slice(),
                mitigation => std::slice::from_ref(mitigation),
            };

            for component in components {
                if let DamageSchoolMitigation::Resistance { stat } = component {
                    if !self.combat_attributes.contains_key(stat) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: id.clone(),
                            reference: stat.clone(),
                        });
                    }
                }
            }
        }

        Ok(())
    }

    fn validate_creature_definitions(&self) -> Result<(), ContentDatabaseError> {
        for creature in self.creatures.values() {
            creature
                .validate()
                .map_err(ContentDatabaseError::InvalidCreature)?;
        }

        Ok(())
    }

    fn validate_aura_definitions(&self) -> Result<(), ContentDatabaseError> {
        for aura in self.auras.values() {
            aura.validate().map_err(ContentDatabaseError::InvalidAura)?;

            for periodic_effect in &aura.periodic_effects {
                if !self.effects.contains_key(&periodic_effect.effect) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: aura.metadata.id.clone(),
                        reference: periodic_effect.effect.clone(),
                    });
                }
            }
        }

        Ok(())
    }

    fn validate_effect_references(&self) -> Result<(), ContentDatabaseError> {
        for (id, effect) in &self.effects {
            match &effect.kind {
                EffectKind::Damage { amount, school } => {
                    if !self.damage_schools.contains_key(school) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: id.clone(),
                            reference: school.clone(),
                        });
                    }

                    self.validate_effect_magnitude_references(id, amount)?;
                }
                EffectKind::GainResource { resource, amount }
                | EffectKind::SpendResource { resource, amount } => {
                    if !self.resources.contains_key(resource) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: id.clone(),
                            reference: resource.clone(),
                        });
                    }

                    self.validate_effect_magnitude_references(id, amount)?;
                }
                EffectKind::Heal { amount } | EffectKind::ModifyThreat { amount } => {
                    self.validate_effect_magnitude_references(id, amount)?;
                }
                EffectKind::ApplyAura { aura, .. } | EffectKind::RemoveAura { aura, .. } => {
                    if !self.auras.contains_key(aura) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: id.clone(),
                            reference: aura.clone(),
                        });
                    }
                }
                EffectKind::Summon { creature, .. } => {
                    if !self.creatures.contains_key(creature) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: id.clone(),
                            reference: creature.clone(),
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn validate_effect_magnitude_references(
        &self,
        owner: &ContentId,
        magnitude: &EffectMagnitude,
    ) -> Result<(), ContentDatabaseError> {
        for scaling in &magnitude.scaling {
            if !self.combat_attributes.contains_key(&scaling.stat) {
                return Err(ContentDatabaseError::MissingReference {
                    owner: owner.clone(),
                    reference: scaling.stat.clone(),
                });
            }
        }

        Ok(())
    }

    fn validate_ability_references(&self) -> Result<(), ContentDatabaseError> {
        for (id, ability) in &self.abilities {
            for cost in &ability.costs {
                if !self.resources.contains_key(&cost.resource) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: id.clone(),
                        reference: cost.resource.clone(),
                    });
                }
            }

            for effect in &ability.effects {
                if !self.effects.contains_key(effect) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: id.clone(),
                        reference: effect.clone(),
                    });
                }
            }

            for prerequisite in &ability.prerequisites {
                if !self.abilities.contains_key(prerequisite) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: id.clone(),
                        reference: prerequisite.clone(),
                    });
                }
            }
        }

        Ok(())
    }

    fn validate_talent_references(&self) -> Result<(), ContentDatabaseError> {
        for (tree_id, tree) in &self.talent_trees {
            for talent_id in &tree.talents {
                let talent = self.talents.get(talent_id).ok_or_else(|| {
                    ContentDatabaseError::MissingReference {
                        owner: tree_id.clone(),
                        reference: talent_id.clone(),
                    }
                })?;

                if talent.tree != *tree_id {
                    return Err(ContentDatabaseError::TalentTreeMismatch {
                        talent: talent_id.clone(),
                        tree: tree_id.clone(),
                    });
                }
            }
        }

        for (talent_id, talent) in &self.talents {
            let tree = self.talent_trees.get(&talent.tree).ok_or_else(|| {
                ContentDatabaseError::MissingReference {
                    owner: talent_id.clone(),
                    reference: talent.tree.clone(),
                }
            })?;

            if !tree.talents.contains(talent_id) {
                return Err(ContentDatabaseError::TalentTreeMismatch {
                    talent: talent_id.clone(),
                    tree: talent.tree.clone(),
                });
            }

            for prerequisite in &talent.prerequisites {
                let required_talent = self.talents.get(&prerequisite.talent).ok_or_else(|| {
                    ContentDatabaseError::MissingReference {
                        owner: talent_id.clone(),
                        reference: prerequisite.talent.clone(),
                    }
                })?;

                if prerequisite.required_rank > required_talent.max_rank() {
                    return Err(ContentDatabaseError::PrerequisiteRankOutOfRange {
                        talent: talent_id.clone(),
                        prerequisite: prerequisite.talent.clone(),
                        required_rank: prerequisite.required_rank,
                        max_rank: required_talent.max_rank(),
                    });
                }
            }

            for rank in &talent.ranks {
                for effect in &rank.effects {
                    if !self.effects.contains_key(effect) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: talent_id.clone(),
                            reference: effect.clone(),
                        });
                    }
                }

                for ability in &rank.unlocks {
                    if !self.abilities.contains_key(ability) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: talent_id.clone(),
                            reference: ability.clone(),
                        });
                    }
                }
            }
        }

        Ok(())
    }

    fn validate_talent_prerequisite_cycles(&self) -> Result<(), ContentDatabaseError> {
        let mut visiting = HashSet::new();
        let mut visited = HashSet::new();

        for id in self.talents.keys() {
            visit_talent(&self.talents, id, &mut visiting, &mut visited)?;
        }

        Ok(())
    }

    fn validate_enemy_archetype_references(&self) -> Result<(), ContentDatabaseError> {
        for (archetype_id, archetype) in &self.enemy_archetypes {
            archetype
                .validate()
                .map_err(ContentDatabaseError::InvalidEnemyArchetype)?;

            if !self.creatures.contains_key(&archetype.creature) {
                return Err(ContentDatabaseError::MissingReference {
                    owner: archetype_id.clone(),
                    reference: archetype.creature.clone(),
                });
            }

            for entry in &archetype.abilities {
                if !self.abilities.contains_key(&entry.ability) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: archetype_id.clone(),
                        reference: entry.ability.clone(),
                    });
                }
            }

            for phase in &archetype.boss_phases {
                for effect in &phase.trigger_effects {
                    if !self.effects.contains_key(effect) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: archetype_id.clone(),
                            reference: effect.clone(),
                        });
                    }
                }
            }
        }

        Ok(())
    }

    fn validate_dungeon_references(&self) -> Result<(), ContentDatabaseError> {
        for (dungeon_id, dungeon) in &self.dungeons {
            dungeon
                .validate()
                .map_err(ContentDatabaseError::InvalidDungeon)?;

            for encounter in &dungeon.encounters {
                for spawn in &encounter.enemy_spawns {
                    if !self.enemy_archetypes.contains_key(&spawn.archetype) {
                        return Err(ContentDatabaseError::MissingReference {
                            owner: dungeon_id.clone(),
                            reference: spawn.archetype.clone(),
                        });
                    }
                }
            }
        }

        Ok(())
    }

    fn validate_item_references(&self) -> Result<(), ContentDatabaseError> {
        for (item_id, item) in &self.items {
            item.validate().map_err(ContentDatabaseError::InvalidItem)?;

            for (stat, _) in item.total_modifiers() {
                if !self.combat_attributes.contains_key(&stat) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: item_id.clone(),
                        reference: stat,
                    });
                }
            }

            for effect in &item.passive_effects {
                if !self.effects.contains_key(effect) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: item_id.clone(),
                        reference: effect.clone(),
                    });
                }
            }

            for ability in &item.granted_abilities {
                if !self.abilities.contains_key(ability) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: item_id.clone(),
                        reference: ability.clone(),
                    });
                }
            }
        }

        Ok(())
    }

    fn validate_loot_table_references(&self) -> Result<(), ContentDatabaseError> {
        for (table_id, table) in &self.loot_tables {
            table
                .validate()
                .map_err(ContentDatabaseError::InvalidLootTable)?;

            for item in &table.guaranteed_drops {
                if !self.items.contains_key(item) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: table_id.clone(),
                        reference: item.clone(),
                    });
                }
            }

            for entry in &table.entries {
                if !self.items.contains_key(&entry.item) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: table_id.clone(),
                        reference: entry.item.clone(),
                    });
                }
            }

            if let Some(dungeon_id) = &table.dungeon_reward {
                if !self.dungeons.contains_key(dungeon_id) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: table_id.clone(),
                        reference: dungeon_id.clone(),
                    });
                }
            }
        }

        Ok(())
    }

    fn validate_expansion_references(&self) -> Result<(), ContentDatabaseError> {
        for (class_id, class_def) in &self.classes {
            class_def
                .validate()
                .map_err(ContentDatabaseError::InvalidExpansionDefinition)?;

            if !self.resources.contains_key(&class_def.primary_resource) {
                return Err(ContentDatabaseError::MissingReference {
                    owner: class_id.clone(),
                    reference: class_def.primary_resource.clone(),
                });
            }

            for resource in &class_def.secondary_resources {
                if !self.resources.contains_key(resource) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: class_id.clone(),
                        reference: resource.clone(),
                    });
                }
            }

            for ability in &class_def.base_abilities {
                if !self.abilities.contains_key(ability) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: class_id.clone(),
                        reference: ability.clone(),
                    });
                }
            }

            for tree in &class_def.talent_trees {
                if !self.talent_trees.contains_key(tree) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: class_id.clone(),
                        reference: tree.clone(),
                    });
                }
            }
        }

        for (spec_id, spec) in &self.specializations {
            spec.validate()
                .map_err(ContentDatabaseError::InvalidExpansionDefinition)?;

            if !self.classes.is_empty()
                && !self.classes.contains_key(&spec.class_id)
                && spec.class_id.namespace() != "classic_1_12_1"
            {
                return Err(ContentDatabaseError::MissingReference {
                    owner: spec_id.clone(),
                    reference: spec.class_id.clone(),
                });
            }

            if !self.talent_trees.contains_key(&spec.talent_tree) {
                return Err(ContentDatabaseError::MissingReference {
                    owner: spec_id.clone(),
                    reference: spec.talent_tree.clone(),
                });
            }

            for ability in &spec.keystone_abilities {
                if !self.abilities.contains_key(ability) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: spec_id.clone(),
                        reference: ability.clone(),
                    });
                }
            }

            for effect in &spec.passive_effects {
                if !self.effects.contains_key(effect) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: spec_id.clone(),
                        reference: effect.clone(),
                    });
                }
            }
        }

        for (formula_id, formula) in &self.formulas {
            formula
                .validate()
                .map_err(ContentDatabaseError::InvalidExpansionDefinition)?;

            for term in &formula.stat_terms {
                if !self.combat_attributes.contains_key(&term.stat) {
                    return Err(ContentDatabaseError::MissingReference {
                        owner: formula_id.clone(),
                        reference: term.stat.clone(),
                    });
                }
            }
        }

        Ok(())
    }
}

fn visit_talent(
    talents: &HashMap<ContentId, TalentDefinition>,
    id: &ContentId,
    visiting: &mut HashSet<ContentId>,
    visited: &mut HashSet<ContentId>,
) -> Result<(), ContentDatabaseError> {
    if visited.contains(id) {
        return Ok(());
    }

    if !visiting.insert(id.clone()) {
        return Err(ContentDatabaseError::TalentPrerequisiteCycle(id.clone()));
    }

    let talent = talents
        .get(id)
        .ok_or_else(|| ContentDatabaseError::MissingReference {
            owner: id.clone(),
            reference: id.clone(),
        })?;

    for prerequisite in &talent.prerequisites {
        visit_talent(talents, &prerequisite.talent, visiting, visited)?;
    }

    visiting.remove(id);
    visited.insert(id.clone());

    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentDatabaseError {
    InvalidPackRegistry(ContentPackRegistryError),
    InvalidEffect(EffectValidationError),
    InvalidAura(AuraValidationError),
    InvalidCreature(CreatureValidationError),
    InvalidDamageSchool(DamageSchoolValidationError),
    InvalidCombatAttribute(CombatAttributeValidationError),
    InvalidResource(ResourceValidationError),
    InvalidAbility(AbilityValidationError),
    InvalidTalentTree(TalentValidationError),
    InvalidTalent(TalentValidationError),
    InvalidEnemyArchetype(DungeonValidationError),
    InvalidDungeon(DungeonValidationError),
    InvalidItem(EquipmentValidationError),
    InvalidLootTable(EquipmentValidationError),
    InvalidExpansionDefinition(ExpansionValidationError),
    UnknownPack(ContentId),
    DuplicateContent(ContentId),
    CrossKindOverride(ContentId),
    MissingReference {
        owner: ContentId,
        reference: ContentId,
    },
    TalentTreeMismatch {
        talent: ContentId,
        tree: ContentId,
    },
    PrerequisiteRankOutOfRange {
        talent: ContentId,
        prerequisite: ContentId,
        required_rank: u8,
        max_rank: u8,
    },
    TalentPrerequisiteCycle(ContentId),
}

impl Display for ContentDatabaseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPackRegistry(error) => {
                write!(formatter, "Registro dei pacchetti non valido: {error}")
            }
            Self::InvalidEffect(error) => {
                write!(formatter, "Effetto non valido: {error}")
            }
            Self::InvalidAura(error) => {
                write!(formatter, "Aura non valida: {error}")
            }
            Self::InvalidCreature(error) => {
                write!(formatter, "Creatura non valida: {error}")
            }
            Self::InvalidDamageSchool(error) => {
                write!(formatter, "Scuola di danno non valida: {error}")
            }
            Self::InvalidCombatAttribute(error) => {
                write!(formatter, "Attributo di combattimento non valido: {error}")
            }
            Self::InvalidResource(error) => {
                write!(formatter, "Risorsa non valida: {error}")
            }
            Self::InvalidAbility(error) => {
                write!(formatter, "Abilità non valida: {error}")
            }
            Self::InvalidTalentTree(error) => {
                write!(formatter, "Albero dei talenti non valido: {error}")
            }
            Self::InvalidTalent(error) => {
                write!(formatter, "Talento non valido: {error}")
            }
            Self::InvalidEnemyArchetype(error) => {
                write!(formatter, "Archetipo nemico non valido: {error}")
            }
            Self::InvalidDungeon(error) => {
                write!(formatter, "Dungeon non valido: {error}")
            }
            Self::InvalidItem(error) => {
                write!(formatter, "Oggetto non valido: {error}")
            }
            Self::InvalidLootTable(error) => {
                write!(formatter, "Loot table non valida: {error}")
            }
            Self::InvalidExpansionDefinition(error) => {
                write!(formatter, "Definizione di espansione non valida: {error}")
            }
            Self::UnknownPack(id) => {
                write!(formatter, "Pacchetto non registrato: {}", id.as_str())
            }
            Self::DuplicateContent(id) => {
                write!(formatter, "Contenuto duplicato: {}", id.as_str())
            }
            Self::CrossKindOverride(id) => {
                write!(
                    formatter,
                    "Impossibile sovrascrivere {} con un tipo di contenuto diverso",
                    id.as_str()
                )
            }
            Self::MissingReference { owner, reference } => {
                write!(
                    formatter,
                    "Il contenuto {} fa riferimento a {} che non esiste",
                    owner.as_str(),
                    reference.as_str()
                )
            }
            Self::TalentTreeMismatch { talent, tree } => {
                write!(
                    formatter,
                    "Il talento {} non appartiene all'albero {}",
                    talent.as_str(),
                    tree.as_str()
                )
            }
            Self::PrerequisiteRankOutOfRange {
                talent,
                prerequisite,
                required_rank,
                max_rank,
            } => {
                write!(
                    formatter,
                    "Il talento {} richiede il grado {} di {}, ma il massimo è {}",
                    talent.as_str(),
                    required_rank,
                    prerequisite.as_str(),
                    max_rank
                )
            }
            Self::TalentPrerequisiteCycle(id) => {
                write!(
                    formatter,
                    "Rilevato un ciclo di prerequisiti che coinvolge {}",
                    id.as_str()
                )
            }
        }
    }
}

impl std::error::Error for ContentDatabaseError {}
