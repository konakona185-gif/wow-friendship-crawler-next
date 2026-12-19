use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};

use bevy::prelude::*;

use crate::character::CharacterClass;
use crate::combat::class_content_id;
use crate::content::{ContentDatabase, ContentId};

pub const CLASSIC_LEVEL_60_TALENT_POINTS: u16 = 51;

pub fn talent_point_budget_for_level(level: u32) -> u16 {
    if level < 10 {
        return 0;
    }
    let points = level - 9;
    points.min(u16::MAX as u32) as u16
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TalentAllocationError {
    MissingContentDatabase,
    EntityNotFound,
    UnknownTalent(ContentId),
    UnknownTree(ContentId),
    ClassMismatch {
        talent: ContentId,
        expected_class: ContentId,
    },
    AlreadyAtMaxRank(ContentId),
    NotAllocated(ContentId),
    InsufficientTalentPoints {
        required: u16,
        available: u16,
    },
    InsufficientTreePoints {
        tree: ContentId,
        required: u16,
        current: u16,
    },
    MissingPrerequisite {
        talent: ContentId,
        required_talent: ContentId,
        required_rank: u8,
    },
    DependencyBlocked {
        talent: ContentId,
        dependent: ContentId,
    },
    RequiredTreePointsBlocked {
        tree: ContentId,
        dependent: ContentId,
    },
    InvalidTargetRank {
        talent: ContentId,
        requested: u8,
        max_rank: u8,
    },
}

impl Display for TalentAllocationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingContentDatabase => {
                formatter.write_str("Database dei contenuti non disponibile per i talenti")
            }
            Self::EntityNotFound => {
                formatter.write_str("Entità non trovata per l'allocazione talenti")
            }
            Self::UnknownTalent(id) => write!(formatter, "Talento sconosciuto: {}", id.as_str()),
            Self::UnknownTree(id) => {
                write!(formatter, "Albero talenti sconosciuto: {}", id.as_str())
            }
            Self::ClassMismatch {
                talent,
                expected_class,
            } => write!(
                formatter,
                "Il talento {} non appartiene alla classe {}",
                talent.as_str(),
                expected_class.as_str()
            ),
            Self::AlreadyAtMaxRank(id) => {
                write!(
                    formatter,
                    "Il talento {} è già al grado massimo",
                    id.as_str()
                )
            }
            Self::NotAllocated(id) => {
                write!(
                    formatter,
                    "Il talento {} non ha punti assegnati",
                    id.as_str()
                )
            }
            Self::InsufficientTalentPoints {
                required,
                available,
            } => write!(
                formatter,
                "Punti talento insufficienti: richiesti {required}, disponibili {available}"
            ),
            Self::InsufficientTreePoints {
                tree,
                required,
                current,
            } => write!(
                formatter,
                "Punti nell'albero {} insufficienti: richiesti {required}, attuali {current}",
                tree.as_str()
            ),
            Self::MissingPrerequisite {
                talent,
                required_talent,
                required_rank,
            } => write!(
                formatter,
                "Il talento {} richiede {} al grado {required_rank}",
                talent.as_str(),
                required_talent.as_str()
            ),
            Self::DependencyBlocked { talent, dependent } => write!(
                formatter,
                "Impossibile rimuovere {}: richiesto dal talento {}",
                talent.as_str(),
                dependent.as_str()
            ),
            Self::RequiredTreePointsBlocked { tree, dependent } => write!(
                formatter,
                "Impossibile ridurre i punti in {}: necessari per {}",
                tree.as_str(),
                dependent.as_str()
            ),
            Self::InvalidTargetRank {
                talent,
                requested,
                max_rank,
            } => write!(
                formatter,
                "Grado richiesto {requested} non valido per {} (massimo {max_rank})",
                talent.as_str()
            ),
        }
    }
}

impl std::error::Error for TalentAllocationError {}

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct TalentAllocation {
    ranks: HashMap<ContentId, u8>,
    budget_override: Option<u16>,
}

impl TalentAllocation {
    pub fn with_budget(mut self, budget: u16) -> Self {
        self.budget_override = Some(budget);
        self
    }

    pub fn set_budget_override(&mut self, budget: Option<u16>) {
        self.budget_override = budget;
    }

    pub fn effective_budget(&self, level: Option<u32>) -> u16 {
        self.budget_override.unwrap_or_else(|| {
            level.map_or(
                CLASSIC_LEVEL_60_TALENT_POINTS,
                talent_point_budget_for_level,
            )
        })
    }

    pub fn rank(&self, talent_id: &ContentId) -> u8 {
        self.ranks.get(talent_id).copied().unwrap_or(0)
    }

    pub fn allocated_talents(&self) -> impl Iterator<Item = (&ContentId, u8)> {
        self.ranks.iter().map(|(id, rank)| (id, *rank))
    }

    pub fn total_points_spent(&self, database: &ContentDatabase) -> u16 {
        self.ranks
            .iter()
            .filter_map(|(id, rank)| {
                database
                    .talent(id)
                    .map(|talent| u16::from(*rank) * u16::from(talent.points_per_rank))
            })
            .sum()
    }

    pub fn tree_points_spent(&self, tree_id: &ContentId, database: &ContentDatabase) -> u16 {
        self.ranks
            .iter()
            .filter_map(|(id, rank)| {
                database.talent(id).and_then(|talent| {
                    (talent.tree == *tree_id)
                        .then_some(u16::from(*rank) * u16::from(talent.points_per_rank))
                })
            })
            .sum()
    }

    pub fn remaining_points(&self, database: &ContentDatabase, level: Option<u32>) -> u16 {
        self.effective_budget(level)
            .saturating_sub(self.total_points_spent(database))
    }

    pub fn can_allocate(
        &self,
        talent_id: &ContentId,
        database: &ContentDatabase,
        character_class: Option<CharacterClass>,
        level: Option<u32>,
    ) -> Result<u8, TalentAllocationError> {
        let talent = database
            .talent(talent_id)
            .ok_or_else(|| TalentAllocationError::UnknownTalent(talent_id.clone()))?;
        let tree = database
            .talent_tree(&talent.tree)
            .ok_or_else(|| TalentAllocationError::UnknownTree(talent.tree.clone()))?;

        if let Some(class) = character_class {
            let class_id = class_content_id(class);
            if tree.class != class_id {
                return Err(TalentAllocationError::ClassMismatch {
                    talent: talent_id.clone(),
                    expected_class: class_id,
                });
            }
        }

        let current_rank = self.rank(talent_id);
        let max_rank = talent.max_rank();
        if current_rank >= max_rank {
            return Err(TalentAllocationError::AlreadyAtMaxRank(talent_id.clone()));
        }

        let required_points = u16::from(talent.points_per_rank);
        let available_points = self.remaining_points(database, level);
        if available_points < required_points {
            return Err(TalentAllocationError::InsufficientTalentPoints {
                required: required_points,
                available: available_points,
            });
        }

        let current_tree_points = self.tree_points_spent(&talent.tree, database);
        if current_tree_points < talent.required_tree_points {
            return Err(TalentAllocationError::InsufficientTreePoints {
                tree: talent.tree.clone(),
                required: talent.required_tree_points,
                current: current_tree_points,
            });
        }

        for prerequisite in &talent.prerequisites {
            if self.rank(&prerequisite.talent) < prerequisite.required_rank {
                return Err(TalentAllocationError::MissingPrerequisite {
                    talent: talent_id.clone(),
                    required_talent: prerequisite.talent.clone(),
                    required_rank: prerequisite.required_rank,
                });
            }
        }

        Ok(current_rank + 1)
    }

    pub fn allocate_point(
        &mut self,
        talent_id: &ContentId,
        database: &ContentDatabase,
        character_class: Option<CharacterClass>,
        level: Option<u32>,
    ) -> Result<u8, TalentAllocationError> {
        let next_rank = self.can_allocate(talent_id, database, character_class, level)?;
        self.ranks.insert(talent_id.clone(), next_rank);
        Ok(next_rank)
    }

    pub fn can_deallocate(
        &self,
        talent_id: &ContentId,
        database: &ContentDatabase,
    ) -> Result<u8, TalentAllocationError> {
        let current_rank = self.rank(talent_id);
        if current_rank == 0 {
            return Err(TalentAllocationError::NotAllocated(talent_id.clone()));
        }
        let talent = database
            .talent(talent_id)
            .ok_or_else(|| TalentAllocationError::UnknownTalent(talent_id.clone()))?;

        let new_rank = current_rank - 1;
        let removed_points = u16::from(talent.points_per_rank);

        for (other_id, &other_rank) in &self.ranks {
            if other_rank == 0 || other_id == talent_id {
                continue;
            }
            let Some(other_talent) = database.talent(other_id) else {
                continue;
            };
            for prerequisite in &other_talent.prerequisites {
                if prerequisite.talent == *talent_id && new_rank < prerequisite.required_rank {
                    return Err(TalentAllocationError::DependencyBlocked {
                        talent: talent_id.clone(),
                        dependent: other_id.clone(),
                    });
                }
            }
            if other_talent.tree == talent.tree && other_talent.required_tree_points > 0 {
                let remaining_below_tier: u16 = self
                    .ranks
                    .iter()
                    .filter_map(|(id, &r)| {
                        if r == 0 {
                            return None;
                        }
                        let def = database.talent(id)?;
                        if def.tree == talent.tree
                            && def.required_tree_points < other_talent.required_tree_points
                        {
                            let effective_rank = if id == talent_id { new_rank } else { r };
                            Some(u16::from(effective_rank) * u16::from(def.points_per_rank))
                        } else {
                            None
                        }
                    })
                    .sum();
                let adjusted_total = self
                    .tree_points_spent(&talent.tree, database)
                    .saturating_sub(removed_points);
                if remaining_below_tier < other_talent.required_tree_points
                    || adjusted_total
                        < other_talent.required_tree_points
                            + u16::from(other_rank) * u16::from(other_talent.points_per_rank)
                {
                    return Err(TalentAllocationError::RequiredTreePointsBlocked {
                        tree: talent.tree.clone(),
                        dependent: other_id.clone(),
                    });
                }
            }
        }

        Ok(new_rank)
    }

    pub fn deallocate_point(
        &mut self,
        talent_id: &ContentId,
        database: &ContentDatabase,
    ) -> Result<u8, TalentAllocationError> {
        let new_rank = self.can_deallocate(talent_id, database)?;
        if new_rank == 0 {
            self.ranks.remove(talent_id);
        } else {
            self.ranks.insert(talent_id.clone(), new_rank);
        }
        Ok(new_rank)
    }

    pub fn apply_build(
        &mut self,
        allocations: &[(ContentId, u8)],
        database: &ContentDatabase,
        character_class: Option<CharacterClass>,
        level: Option<u32>,
    ) -> Result<(), TalentAllocationError> {
        let mut staged = Self {
            ranks: HashMap::new(),
            budget_override: self.budget_override,
        };

        for (talent_id, target_rank) in allocations {
            let talent = database
                .talent(talent_id)
                .ok_or_else(|| TalentAllocationError::UnknownTalent(talent_id.clone()))?;
            if *target_rank == 0 || *target_rank > talent.max_rank() {
                return Err(TalentAllocationError::InvalidTargetRank {
                    talent: talent_id.clone(),
                    requested: *target_rank,
                    max_rank: talent.max_rank(),
                });
            }
            for _ in 0..*target_rank {
                staged.allocate_point(talent_id, database, character_class, level)?;
            }
        }

        staged.validate(database, character_class, level)?;
        *self = staged;
        Ok(())
    }

    pub fn reset_tree(&mut self, tree_id: &ContentId, database: &ContentDatabase) {
        self.ranks.retain(|talent_id, _| {
            database
                .talent(talent_id)
                .is_none_or(|talent| &talent.tree != tree_id)
        });
    }

    pub fn reset_all(&mut self) {
        self.ranks.clear();
    }

    pub fn validate(
        &self,
        database: &ContentDatabase,
        character_class: Option<CharacterClass>,
        level: Option<u32>,
    ) -> Result<(), TalentAllocationError> {
        let budget = self.effective_budget(level);
        let spent = self.total_points_spent(database);
        if spent > budget {
            return Err(TalentAllocationError::InsufficientTalentPoints {
                required: spent,
                available: budget,
            });
        }

        for (talent_id, &rank) in &self.ranks {
            if rank == 0 {
                continue;
            }
            let talent = database
                .talent(talent_id)
                .ok_or_else(|| TalentAllocationError::UnknownTalent(talent_id.clone()))?;
            if rank > talent.max_rank() {
                return Err(TalentAllocationError::InvalidTargetRank {
                    talent: talent_id.clone(),
                    requested: rank,
                    max_rank: talent.max_rank(),
                });
            }
            let tree = database
                .talent_tree(&talent.tree)
                .ok_or_else(|| TalentAllocationError::UnknownTree(talent.tree.clone()))?;
            if let Some(class) = character_class {
                let class_id = class_content_id(class);
                if tree.class != class_id {
                    return Err(TalentAllocationError::ClassMismatch {
                        talent: talent_id.clone(),
                        expected_class: class_id,
                    });
                }
            }
            for prerequisite in &talent.prerequisites {
                if self.rank(&prerequisite.talent) < prerequisite.required_rank {
                    return Err(TalentAllocationError::MissingPrerequisite {
                        talent: talent_id.clone(),
                        required_talent: prerequisite.talent.clone(),
                        required_rank: prerequisite.required_rank,
                    });
                }
            }
            if talent.required_tree_points > 0 {
                let points_before_tier: u16 = self
                    .ranks
                    .iter()
                    .filter_map(|(id, &r)| {
                        if r == 0 {
                            return None;
                        }
                        let def = database.talent(id)?;
                        if def.tree == talent.tree
                            && def.required_tree_points < talent.required_tree_points
                        {
                            Some(u16::from(r) * u16::from(def.points_per_rank))
                        } else {
                            None
                        }
                    })
                    .sum();
                if points_before_tier < talent.required_tree_points {
                    return Err(TalentAllocationError::InsufficientTreePoints {
                        tree: talent.tree.clone(),
                        required: talent.required_tree_points,
                        current: points_before_tier,
                    });
                }
            }
        }

        Ok(())
    }

    pub fn active_effects(&self, database: &ContentDatabase) -> Vec<ContentId> {
        let mut effects = Vec::new();
        let mut seen = HashSet::new();
        let mut sorted: Vec<(&ContentId, u8)> = self.ranks.iter().map(|(id, &r)| (id, r)).collect();
        sorted.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));

        for (talent_id, rank) in sorted {
            if rank == 0 {
                continue;
            }
            let Some(talent) = database.talent(talent_id) else {
                continue;
            };
            let Some(rank_def) = talent.rank(rank) else {
                continue;
            };
            for effect_id in &rank_def.effects {
                if database.effect(effect_id).is_some() && seen.insert(effect_id.clone()) {
                    effects.push(effect_id.clone());
                }
            }
        }

        effects
    }

    pub fn unlocked_abilities(&self, database: &ContentDatabase) -> Vec<ContentId> {
        let mut unlocks = Vec::new();
        let mut seen = HashSet::new();
        let mut sorted: Vec<(&ContentId, u8)> = self.ranks.iter().map(|(id, &r)| (id, r)).collect();
        sorted.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));

        for (talent_id, rank) in sorted {
            if rank == 0 {
                continue;
            }
            let Some(talent) = database.talent(talent_id) else {
                continue;
            };
            for r in 1..=rank {
                if let Some(rank_def) = talent.rank(r) {
                    for ability_id in &rank_def.unlocks {
                        if database.ability(ability_id).is_some() && seen.insert(ability_id.clone())
                        {
                            unlocks.push(ability_id.clone());
                        }
                    }
                }
            }
        }

        unlocks
    }
}

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct AppliedTalentState {
    effects: Vec<ContentId>,
    unlocked_abilities: Vec<ContentId>,
}

impl AppliedTalentState {
    pub fn effects(&self) -> &[ContentId] {
        &self.effects
    }

    pub fn unlocked_abilities(&self) -> &[ContentId] {
        &self.unlocked_abilities
    }

    pub fn replace(&mut self, effects: Vec<ContentId>, unlocked_abilities: Vec<ContentId>) {
        self.effects = effects;
        self.unlocked_abilities = unlocked_abilities;
    }
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct AllocateTalentPointRequest {
    pub entity: Entity,
    pub talent: ContentId,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct DeallocateTalentPointRequest {
    pub entity: Entity,
    pub talent: ContentId,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResetTalentsRequest {
    pub entity: Entity,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct TalentAllocationOutcome {
    pub entity: Entity,
    pub talent: ContentId,
    pub result: Result<u8, TalentAllocationError>,
}
