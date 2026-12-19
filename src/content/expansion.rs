use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt::{Display, Formatter};

use super::{ContentId, ContentMetadata, ContentMetadataError};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClassDefinition {
    pub metadata: ContentMetadata,
    pub primary_resource: ContentId,
    #[serde(default)]
    pub secondary_resources: Vec<ContentId>,
    #[serde(default)]
    pub base_abilities: Vec<ContentId>,
    #[serde(default)]
    pub talent_trees: Vec<ContentId>,
    #[serde(default)]
    pub allowed_roles: Vec<String>,
}

impl ClassDefinition {
    pub fn validate(&self) -> Result<(), ExpansionValidationError> {
        self.metadata
            .validate()
            .map_err(ExpansionValidationError::InvalidMetadata)?;

        if self.allowed_roles.is_empty()
            || self
                .allowed_roles
                .iter()
                .any(|role| role.trim().is_empty())
        {
            return Err(ExpansionValidationError::InvalidRoles);
        }

        let mut seen = HashSet::new();
        for ability in &self.base_abilities {
            if !seen.insert(ability) {
                return Err(ExpansionValidationError::DuplicateClassAbility);
            }
        }

        let mut seen_trees = HashSet::new();
        for tree in &self.talent_trees {
            if !seen_trees.insert(tree) {
                return Err(ExpansionValidationError::DuplicateTalentTree);
            }
        }

        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpecializationDefinition {
    pub metadata: ContentMetadata,
    pub class_id: ContentId,
    pub talent_tree: ContentId,
    pub role: String,
    #[serde(default)]
    pub keystone_abilities: Vec<ContentId>,
    #[serde(default)]
    pub passive_effects: Vec<ContentId>,
}

impl SpecializationDefinition {
    pub fn validate(&self) -> Result<(), ExpansionValidationError> {
        self.metadata
            .validate()
            .map_err(ExpansionValidationError::InvalidMetadata)?;

        if self.role.trim().is_empty() {
            return Err(ExpansionValidationError::InvalidRoles);
        }

        let mut seen_abilities = HashSet::new();
        for ability in &self.keystone_abilities {
            if !seen_abilities.insert(ability) {
                return Err(ExpansionValidationError::DuplicateClassAbility);
            }
        }

        let mut seen_effects = HashSet::new();
        for effect in &self.passive_effects {
            if !seen_effects.insert(effect) {
                return Err(ExpansionValidationError::DuplicatePassiveEffect);
            }
        }

        Ok(())
    }
}

fn default_exponent() -> f32 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormulaStatTerm {
    pub stat: ContentId,
    pub coefficient: f32,
    #[serde(default = "default_exponent")]
    pub exponent: f32,
}

impl FormulaStatTerm {
    pub fn validate(&self) -> Result<(), ExpansionValidationError> {
        if !self.coefficient.is_finite()
            || !self.exponent.is_finite()
            || self.exponent < 0.0
        {
            return Err(ExpansionValidationError::InvalidFormula);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormulaDefinition {
    pub metadata: ContentMetadata,
    pub base_value: f32,
    #[serde(default)]
    pub level_coefficient: f32,
    #[serde(default)]
    pub stat_terms: Vec<FormulaStatTerm>,
    #[serde(default)]
    pub min_value: Option<f32>,
    #[serde(default)]
    pub max_value: Option<f32>,
}

impl FormulaDefinition {
    pub fn validate(&self) -> Result<(), ExpansionValidationError> {
        self.metadata
            .validate()
            .map_err(ExpansionValidationError::InvalidMetadata)?;

        if !self.base_value.is_finite() || !self.level_coefficient.is_finite() {
            return Err(ExpansionValidationError::InvalidFormula);
        }

        for term in &self.stat_terms {
            term.validate()?;
        }

        if let Some(min_val) = self.min_value {
            if !min_val.is_finite() {
                return Err(ExpansionValidationError::InvalidFormula);
            }
        }

        if let Some(max_val) = self.max_value {
            if !max_val.is_finite() {
                return Err(ExpansionValidationError::InvalidFormula);
            }
        }

        if let (Some(min_val), Some(max_val)) = (self.min_value, self.max_value) {
            if min_val > max_val {
                return Err(ExpansionValidationError::InvalidFormulaBounds);
            }
        }

        Ok(())
    }

    pub fn evaluate(&self, level: u32, stat_lookup: impl Fn(&ContentId) -> f32) -> f32 {
        let mut total = self.base_value + (level as f32) * self.level_coefficient;
        for term in &self.stat_terms {
            let stat_val = stat_lookup(&term.stat).max(0.0);
            let scaled = if (term.exponent - 1.0).abs() < f32::EPSILON {
                stat_val * term.coefficient
            } else {
                stat_val.powf(term.exponent) * term.coefficient
            };
            if scaled.is_finite() {
                total += scaled;
            }
        }
        if let Some(min_val) = self.min_value {
            total = total.max(min_val);
        }
        if let Some(max_val) = self.max_value {
            total = total.min(max_val);
        }
        total
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpansionValidationError {
    InvalidMetadata(ContentMetadataError),
    InvalidRoles,
    DuplicateClassAbility,
    DuplicateTalentTree,
    DuplicatePassiveEffect,
    InvalidFormula,
    InvalidFormulaBounds,
}

impl Display for ExpansionValidationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMetadata(error) => {
                write!(formatter, "Metadati espansione non validi: {error}")
            }
            Self::InvalidRoles => {
                formatter.write_str("La definizione deve specificare ruoli validi")
            }
            Self::DuplicateClassAbility => {
                formatter.write_str("Elenco abilità di classe o specializzazione duplicato")
            }
            Self::DuplicateTalentTree => {
                formatter.write_str("La classe contiene alberi talenti duplicati")
            }
            Self::DuplicatePassiveEffect => {
                formatter.write_str("La specializzazione contiene effetti passivi duplicati")
            }
            Self::InvalidFormula => formatter.write_str("Parametri della formula non validi"),
            Self::InvalidFormulaBounds => {
                formatter.write_str("Il limite minimo della formula supera il massimo")
            }
        }
    }
}

impl std::error::Error for ExpansionValidationError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(id: &str, name: &str) -> ContentMetadata {
        ContentMetadata {
            id: ContentId::new(id).unwrap(),
            pack_id: ContentId::new("pack:ascension").unwrap(),
            name: name.to_string(),
            description: String::new(),
            icon: None,
            tags: Vec::new(),
        }
    }

    #[test]
    fn formula_evaluates_level_stats_and_bounds() {
        let formula = FormulaDefinition {
            metadata: meta("ascension:formula.temporal_surge", "Temporal Surge"),
            base_value: 20.0,
            level_coefficient: 2.0,
            stat_terms: vec![FormulaStatTerm {
                stat: ContentId::new("ascension:stat.temporal_haste").unwrap(),
                coefficient: 1.5,
                exponent: 1.0,
            }],
            min_value: Some(50.0),
            max_value: Some(300.0),
        };
        assert!(formula.validate().is_ok());

        let low = formula.evaluate(1, |_| 0.0);
        assert!((low - 50.0).abs() < f32::EPSILON);

        let mid = formula.evaluate(60, |_| 40.0);
        assert!((mid - 200.0).abs() < f32::EPSILON);

        let high = formula.evaluate(60, |_| 200.0);
        assert!((high - 300.0).abs() < f32::EPSILON);
    }

    #[test]
    fn class_and_spec_validate_fields() {
        let class_def = ClassDefinition {
            metadata: meta("ascension:class.chronomancer", "Chronomancer"),
            primary_resource: ContentId::new("ascension:resource.paradox").unwrap(),
            secondary_resources: Vec::new(),
            base_abilities: vec![ContentId::new("ascension:ability.paradox_bolt").unwrap()],
            talent_trees: vec![ContentId::new("ascension:tree.temporal_weaver").unwrap()],
            allowed_roles: vec!["Dps".to_string(), "Healer".to_string()],
        };
        assert!(class_def.validate().is_ok());

        let spec_def = SpecializationDefinition {
            metadata: meta("ascension:spec.temporal_weaver", "Temporal Weaver"),
            class_id: ContentId::new("ascension:class.chronomancer").unwrap(),
            talent_tree: ContentId::new("ascension:tree.temporal_weaver").unwrap(),
            role: "Healer".to_string(),
            keystone_abilities: vec![ContentId::new("ascension:ability.paradox_bolt").unwrap()],
            passive_effects: Vec::new(),
        };
        assert!(spec_def.validate().is_ok());
    }
}
