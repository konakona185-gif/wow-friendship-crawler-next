use bevy::prelude::*;

use super::{manifest, ContentDatabase, ContentDatabaseError};
use crate::content::{
    ContentId, ContentPackLoader, ContentPackReloadFailed, ContentPackSources,
    ContentPacksReloaded, ContentPlugin, EffectKind, ReloadContentPacksRequest,
};

const CLASSIC_PACK_RON: &str = include_str!("../../../../content/packs/classic_1_12_1.ron");
const ASCENDED_PACK_RON: &str = include_str!("../../../../content/packs/ascended_expansion.ron");

#[test]
fn multi_pack_loader_sorts_dependencies_and_applies_overrides() {
    let mut database = ContentDatabase::new();

    ContentPackLoader::load_ordered_ron(&mut database, &[ASCENDED_PACK_RON, CLASSIC_PACK_RON])
        .expect("Il caricamento multi-pack ordinato per dipendenze deve riuscire.");

    let order = database.pack_load_order().unwrap();
    let order_ids: Vec<&str> = order.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(
        order_ids,
        vec!["pack:classic_1_12_1", "pack:ascended_expansion"]
    );

    let heroic_id = ContentId::new("classic_1_12_1:effect.heroic_strike").unwrap();
    let heroic = database.effect(&heroic_id).unwrap();
    assert_eq!(heroic.metadata.pack_id.as_str(), "pack:ascended_expansion");
    match &heroic.kind {
        EffectKind::Damage { amount, .. } => {
            assert!((amount.base - 180.0).abs() < f32::EPSILON);
        }
        other => panic!("Tipo effetto inatteso dopo override: {other:?}"),
    }

    assert_eq!(database.overrides().len(), 1);
    assert_eq!(database.overrides()[0].content_id, heroic_id);
    assert_eq!(
        database.overrides()[0].replaced_pack.as_str(),
        "pack:classic_1_12_1"
    );
    assert_eq!(
        database.overrides()[0].overriding_pack.as_str(),
        "pack:ascended_expansion"
    );

    let chronomancer_id = ContentId::new("ascension:class.chronomancer").unwrap();
    assert!(database.class_definition(&chronomancer_id).is_some());

    let spec_id = ContentId::new("ascension:spec.temporal_weaver").unwrap();
    assert!(database.specialization(&spec_id).is_some());

    let formula_id = ContentId::new("ascension:formula.paradox_bolt_scaling").unwrap();
    let formula = database.formula(&formula_id).unwrap();
    let evaluated = formula.evaluate(60, |stat| match stat.as_str() {
        "classic_1_12_1:stat.spell_power" => 200.0,
        "ascension:stat.temporal_haste" => 0.25,
        _ => 0.0,
    });
    assert!((evaluated - 520.0).abs() < f32::EPSILON);
}

#[test]
fn strict_pack_cannot_override_or_collide_across_kinds() {
    let mut database = ContentDatabase::new();
    database
        .register_pack(manifest("pack:classic", &[]))
        .unwrap();
    database
        .register_pack(manifest("pack:other", &["pack:classic"]))
        .unwrap();

    database.register_resource(super::resource()).unwrap();

    let mut colliding_resource = super::resource();
    colliding_resource.metadata.pack_id = ContentId::new("pack:other").unwrap();
    assert!(matches!(
        database.register_resource(colliding_resource),
        Err(ContentDatabaseError::DuplicateContent(_))
    ));
}

#[test]
fn dynamic_content_reload_updates_or_preserves_database_transactionally() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.insert_resource(ContentPackSources::default().with_source("classic", CLASSIC_PACK_RON));
    app.add_plugins(ContentPlugin);

    app.world_mut().write_message(ReloadContentPacksRequest);
    app.update();

    assert!(app
        .world()
        .resource::<ContentDatabase>()
        .ability(&ContentId::new("classic_1_12_1:ability.heroic_strike").unwrap())
        .is_some());

    {
        let mut reader = app
            .world_mut()
            .resource_mut::<Messages<ContentPacksReloaded>>();
        let events: Vec<_> = reader.drain().collect();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].pack_count, 1);
    }

    {
        let mut sources = app.world_mut().resource_mut::<ContentPackSources>();
        sources.push_source("ascended", ASCENDED_PACK_RON);
    }
    app.world_mut().write_message(ReloadContentPacksRequest);
    app.update();

    {
        let mut reader = app
            .world_mut()
            .resource_mut::<Messages<ContentPacksReloaded>>();
        let events: Vec<_> = reader.drain().collect();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].pack_count, 2);
        assert_eq!(events[0].override_count, 1);
    }

    let previous_count = app.world().resource::<ContentDatabase>().content_count();

    {
        let mut sources = app.world_mut().resource_mut::<ContentPackSources>();
        sources.push_source("broken", "(invalid_ron");
    }
    app.world_mut().write_message(ReloadContentPacksRequest);
    app.update();

    {
        let mut failed_reader = app
            .world_mut()
            .resource_mut::<Messages<ContentPackReloadFailed>>();
        let failures: Vec<_> = failed_reader.drain().collect();
        assert_eq!(failures.len(), 1);
    }

    assert_eq!(
        app.world().resource::<ContentDatabase>().content_count(),
        previous_count
    );
}
