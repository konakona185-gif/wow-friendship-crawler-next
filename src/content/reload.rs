use bevy::prelude::*;

use super::{ContentDatabase, ContentPackLoader};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentPackSourceEntry {
    pub label: String,
    pub ron_source: String,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct ContentPackSources {
    pub entries: Vec<ContentPackSourceEntry>,
}

impl ContentPackSources {
    pub fn with_source(
        mut self,
        label: impl Into<String>,
        ron_source: impl Into<String>,
    ) -> Self {
        self.entries.push(ContentPackSourceEntry {
            label: label.into(),
            ron_source: ron_source.into(),
        });
        self
    }

    pub fn push_source(
        &mut self,
        label: impl Into<String>,
        ron_source: impl Into<String>,
    ) {
        self.entries.push(ContentPackSourceEntry {
            label: label.into(),
            ron_source: ron_source.into(),
        });
    }
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReloadContentPacksRequest;

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct ContentPacksReloaded {
    pub pack_count: usize,
    pub content_count: usize,
    pub override_count: usize,
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct ContentPackReloadFailed {
    pub reason: String,
}

pub struct ContentPlugin;

impl Plugin for ContentPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<ContentPackSources>() {
            app.init_resource::<ContentPackSources>();
        }
        if !app.world().contains_resource::<ContentDatabase>() {
            app.init_resource::<ContentDatabase>();
        }

        app.add_message::<ReloadContentPacksRequest>()
            .add_message::<ContentPacksReloaded>()
            .add_message::<ContentPackReloadFailed>()
            .add_systems(Update, reload_content_packs_system);
    }
}

pub fn reload_content_packs_system(
    mut requests: MessageReader<ReloadContentPacksRequest>,
    sources: Res<ContentPackSources>,
    mut database: ResMut<ContentDatabase>,
    mut reloaded_events: MessageWriter<ContentPacksReloaded>,
    mut failed_events: MessageWriter<ContentPackReloadFailed>,
) {
    if requests.read().next().is_none() {
        return;
    }

    let mut fresh_database = ContentDatabase::new();
    let ron_slices: Vec<&str> = sources
        .entries
        .iter()
        .map(|entry| entry.ron_source.as_str())
        .collect();

    match ContentPackLoader::load_ordered_ron(&mut fresh_database, &ron_slices) {
        Ok(()) => {
            let pack_count = fresh_database.packs().len();
            let content_count = fresh_database.content_count();
            let override_count = fresh_database.overrides().len();
            *database = fresh_database;
            reloaded_events.write(ContentPacksReloaded {
                pack_count,
                content_count,
                override_count,
            });
        }
        Err(error) => {
            failed_events.write(ContentPackReloadFailed {
                reason: error.to_string(),
            });
        }
    }
}
