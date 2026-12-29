use std::path::PathBuf;

use freya::query::{Query, QueryCapability, UseQuery, use_query};
use oneclient_common::domain::GraphicsBackend;
use oneclient_core::LauncherError;
use oneclient_core::clusters::Cluster;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ListClustersQuery;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ListClustersKeys;

impl QueryCapability for ListClustersQuery {
    type Ok = Vec<Cluster>;
    type Err = LauncherError;
    type Keys = ListClustersKeys;

    async fn run(&self, _keys: &Self::Keys) -> Result<Self::Ok, Self::Err> {
        let state = crate::launcher::state()?;
        let mut clusters = state.clusters.list().await?;
        // Some archives use only the release number as their manifest title.
        // Resolve once when refreshing the query, without touching saved names or folders.
        for cluster in &mut clusters {
            let Some(hash) = cluster.linked_modpack_hash.as_deref() else {
                continue;
            };
            if cluster.name == cluster.folder_name
                && cluster.name.bytes().any(|b| b.is_ascii_digit())
                && let Ok(Some(release)) =
                    oneclient_db::dao::artifact::get_release_by_hash(&state.services.db, hash).await
                && cluster.name == release.display_version
                && !release.display_name.trim().is_empty()
            {
                cluster.name = release.display_name;
            }
        }
        Ok(clusters)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SharedGroupsQuery;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SharedGroupsKeys;

impl QueryCapability for SharedGroupsQuery {
    type Ok = Vec<String>;
    type Err = LauncherError;
    type Keys = SharedGroupsKeys;

    async fn run(&self, _keys: &Self::Keys) -> Result<Self::Ok, Self::Err> {
        let state = crate::launcher::state()?;
        Ok(state.clusters.list_shared_groups().await?)
    }
}

pub fn use_shared_groups() -> UseQuery<SharedGroupsQuery> {
    use_query(Query::new(SharedGroupsKeys, SharedGroupsQuery))
}

pub fn use_clusters() -> UseQuery<ListClustersQuery> {
    use_query(Query::new(ListClustersKeys, ListClustersQuery))
}

/// A lookup not a fetch there is no per-cluster query the list is always
/// loaded and small A hook because it subscribes to the list
pub fn use_cluster(cluster_id: i64) -> Option<Cluster> {
    let clusters = super::state::settled_or_loading(&use_clusters()).unwrap_or_default();
    clusters.into_iter().find(|c| c.id == cluster_id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GraphicsBackendQuery;

impl QueryCapability for GraphicsBackendQuery {
    type Ok = Option<GraphicsBackend>;
    type Err = LauncherError;
    type Keys = PathBuf;

    async fn run(&self, game_dir: &Self::Keys) -> Result<Self::Ok, Self::Err> {
        Ok(oneclient_core::game::read_graphics_backend(game_dir).await)
    }
}

pub fn use_graphics_backend(game_dir: PathBuf) -> Option<GraphicsBackend> {
    let query = use_query(Query::new(game_dir, GraphicsBackendQuery));
    super::state::settled_or_loading(&query).flatten()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HasGameOptionsQuery;

impl QueryCapability for HasGameOptionsQuery {
    type Ok = bool;
    type Err = LauncherError;
    type Keys = PathBuf;

    async fn run(&self, game_dir: &Self::Keys) -> Result<Self::Ok, Self::Err> {
        Ok(polyio::try_exists(game_dir.join("options.txt"))
            .await
            .unwrap_or(false))
    }
}

pub fn use_has_game_options(game_dir: PathBuf) -> bool {
    let query = use_query(Query::new(game_dir, HasGameOptionsQuery));
    super::state::settled_or_loading(&query).unwrap_or(false)
}
