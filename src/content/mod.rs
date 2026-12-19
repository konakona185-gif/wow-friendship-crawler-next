mod ability;
mod aura;
mod combat_attribute;
mod creature;
mod damage_school;
mod database;
mod dungeon;
mod effect;
mod equipment;
mod expansion;
mod id;
mod loader;
mod metadata;
mod pack;
mod registry;
mod reload;
mod resource;
mod talent;

#[allow(unused_imports)]
pub use ability::{
    AbilityActivation, AbilityDefinition, AbilityRange, AbilityTargeting, AbilityValidationError,
    ResourceCost,
};

#[allow(unused_imports)]
pub use aura::{
    AuraDefinition, AuraRefreshPolicy, AuraStackingPolicy, AuraStackingScope, AuraValidationError,
    PeriodicAuraEffect, PeriodicEffectStackScaling,
};

#[allow(unused_imports)]
pub use combat_attribute::{
    CombatAttributeDefinition, CombatAttributeValidationError, CombatAttributeValueKind,
};

#[allow(unused_imports)]
pub use creature::{CreatureDefinition, CreatureValidationError};

#[allow(unused_imports)]
pub use database::{ContentDatabase, ContentDatabaseError, ContentOverrideRecord};

#[allow(unused_imports)]
pub use damage_school::{
    DamageSchoolDefinition, DamageSchoolMitigation, DamageSchoolValidationError,
};

#[allow(unused_imports)]
pub use dungeon::{
    BossPhaseDefinition, DungeonDefinition, DungeonDifficulty, DungeonEncounterGroup,
    DungeonEnemySpawn, DungeonValidationError, EnemyAbilityEntry, EnemyArchetypeDefinition,
    EnemyArchetypeRole, EnemyBehaviorProfile,
};

#[allow(unused_imports)]
pub use effect::{
    EffectDefinition, EffectKind, EffectMagnitude, EffectScaling, EffectTarget, EffectTrigger,
    EffectValidationError,
};

#[allow(unused_imports)]
pub use equipment::{
    EquipmentSlot, EquipmentValidationError, ItemAffix, ItemDefinition, ItemRarity,
    ItemStatModifier, LootDropEntry, LootTableDefinition,
};

#[allow(unused_imports)]
pub use expansion::{
    ClassDefinition, ExpansionValidationError, FormulaDefinition, FormulaStatTerm,
    SpecializationDefinition,
};

#[allow(unused_imports)]
pub use id::{ContentId, ContentIdError};

#[allow(unused_imports)]
pub use loader::{ContentPackData, ContentPackLoader, ContentPackLoaderError};

#[allow(unused_imports)]
pub use metadata::{ContentMetadata, ContentMetadataError};

#[allow(unused_imports)]
pub use pack::{ContentPackManifest, ContentPackValidationError, PackOverridePolicy};

#[allow(unused_imports)]
pub use registry::{ContentPackRegistry, ContentPackRegistryError};

#[allow(unused_imports)]
pub use reload::{
    reload_content_packs_system, ContentPackReloadFailed, ContentPackSourceEntry,
    ContentPackSources, ContentPacksReloaded, ContentPlugin, ReloadContentPacksRequest,
};

#[allow(unused_imports)]
pub use resource::{ResourceDefinition, ResourceValidationError};

#[allow(unused_imports)]
pub use talent::{
    TalentDefinition, TalentPosition, TalentPrerequisite, TalentRankDefinition,
    TalentTreeDefinition, TalentValidationError,
};
