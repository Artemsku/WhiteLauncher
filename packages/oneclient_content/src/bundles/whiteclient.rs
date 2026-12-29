// The four immutable release manifests are the only source of managed
// versions per WhiteClient release. Never merge them with the live catalog.
use super::{Bundle, BundleArchive, BundleFileKind, BundleManifest, polymrpack};
use crate::error::{ContentError, ContentResult};
use oneclient_common::domain::{GameLoader, ProviderId};
use oneclient_db::models::{ClusterKind, ClusterRow};
use std::io::Cursor;
use std::path::Path;
use tokio::sync::OnceCell;

type PackSet = &'static [(&'static str, &'static [u8])];
fn locked(version: &str) -> Option<(PackSet, &'static OnceCell<Vec<BundleManifest>>)> {
    macro_rules! release {
        ($folder:literal) => {{
            static CACHE: OnceCell<Vec<BundleManifest>> = OnceCell::const_new();
            const FILES: PackSet = &[
                (
                    "hud.mrpack",
                    include_bytes!(concat!($folder, "/hud.mrpack")),
                ),
                (
                    "performance.mrpack",
                    include_bytes!(concat!($folder, "/performance.mrpack")),
                ),
                (
                    "qol.mrpack",
                    include_bytes!(concat!($folder, "/qol.mrpack")),
                ),
                (
                    "utility.mrpack",
                    include_bytes!(concat!($folder, "/utility.mrpack")),
                ),
            ];
            Some((FILES, &CACHE))
        }};
    }
    match version {
        "1.8.9" => release!("whiteclient189"),
        "1.21.1" => release!("locked/1.21.1"),
        "1.21.11" => release!("locked/1.21.11"),
        "26.1.2" => release!("locked/26.1.2"),
        "26.2" => release!("locked/26.2"),
        "26.3" => release!("locked/26.3"),
        "26.4.1" => release!("locked/26.4.1"),
        _ => None,
    }
}

pub(super) fn applies(cluster: &ClusterRow) -> bool {
    cluster.kind() == ClusterKind::OneClient
        && cluster.user_created == 0
        && cluster.linked_modpack_hash.is_none()
        && locked(&cluster.mc_version).is_some()
        && (cluster.mc_version == "1.8.9" || cluster.mc_loader == GameLoader::Fabric as i64)
        && matches!(
            GameLoader::from_repr(cluster.mc_loader as u8),
            Some(GameLoader::Fabric | GameLoader::Ornithe)
        )
}

async fn manifests(version: &str) -> ContentResult<&'static Vec<BundleManifest>> {
    let (packs, cache) = locked(version).expect("checked release");
    cache
        .get_or_try_init(|| async {
            let mut result = Vec::with_capacity(packs.len());
            for &(_, bytes) in packs {
                let index =
                    polyio::try_read_zip_entry_bytes(Cursor::new(bytes), "modrinth.index.json")
                        .await?;
                result.push(polymrpack::parse_manifest_bytes(&index)?);
            }
            Ok(result)
        })
        .await
}

// The override reader needs real paths. Keep these out of the shared
// catalog and restore damaged copies from the executable.
pub(super) async fn archives(
    dir: &Path,
    loader: GameLoader,
    version: &str,
) -> ContentResult<Vec<BundleArchive>> {
    let (packs, _) = locked(version).expect("checked release");
    polyio::create_dir_all(dir).await?;
    let mut result = Vec::with_capacity(packs.len());
    for (&(name, bytes), manifest) in packs.iter().zip(manifests(version).await?) {
        let path = dir.join(name);
        if !tokio::fs::read(&path).await.is_ok_and(|data| data == bytes) {
            polyio::write_atomic(&path, bytes).await?;
        }
        let bundle = Bundle {
            remote_path: format!("whiteclient-{version}/{name}"),
            mc_version: manifest.mc_version.clone(),
            loader,
            file_name: name.into(),
            name: manifest.name.clone(),
            version_id: manifest.version_id.clone(),
            category: manifest.category.clone(),
            loader_version: manifest.loader_version.clone(),
            path,
            hidden: false,
        };
        result.push(BundleArchive {
            bundle,
            manifest: manifest.clone(),
        });
    }
    Ok(result)
}

// Reject stale browser requests before linking. External files already
// use the exact URL and checksum from the embedded archive.
pub(crate) async fn validate(
    cluster: &ClusterRow,
    provider: ProviderId,
    project: &str,
    version: &str,
    sha1: Option<&str>,
) -> ContentResult<()> {
    if !applies(cluster) {
        return Ok(());
    }
    for file in manifests(&cluster.mc_version)
        .await?
        .iter()
        .flat_map(|m| &m.files)
    {
        if let BundleFileKind::Managed {
            provider: source,
            project_id,
            version_id,
            sha1: expected,
        } = &file.kind
            && provider == *source
            && project == project_id
            && (version != version_id || !sha1.is_some_and(|s| s.eq_ignore_ascii_case(expected)))
        {
            return Err(ContentError::InvalidData {
                reason: format!(
                    "WhiteClient {} requires the pinned release of {}",
                    cluster.mc_version, file.path
                ),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    fn client() -> ClusterRow {
        ClusterRow {
            id: 1,
            name: "WhiteClient".into(),
            folder_name: "test".into(),
            setting_profile_name: None,
            mc_version: "1.8.9".into(),
            mc_loader: GameLoader::Ornithe as i64,
            stage: 0,
            mc_loader_version: None,
            created_at: None,
            last_played: None,
            overall_played: None,
            linked_modpack_hash: None,
            kind: ClusterKind::OneClient as i64,
            user_created: 0,
            description: None,
            tags: String::new(),
            cover_path: None,
            takes_bundles: 1,
        }
    }

    #[tokio::test]
    async fn release_is_complete_and_checks_all_managed_versions() {
        let c = client();
        let mut enabled = HashSet::new();
        let mut optional = HashSet::new();
        let mut external = HashSet::new();
        let mut polyplus = false;
        for m in manifests("1.8.9").await.unwrap() {
            assert_eq!(m.mc_version, "1.8.9");
            assert_eq!(m.loader_version, "0.20.1");
            for f in &m.files {
                if !f.path.starts_with("mods/") {
                    continue;
                }
                let hash = match &f.kind {
                    BundleFileKind::Managed {
                        provider,
                        project_id,
                        version_id,
                        sha1,
                    } => {
                        assert!(
                            validate(&c, *provider, project_id, version_id, Some(sha1))
                                .await
                                .is_ok()
                        );
                        assert!(
                            validate(&c, *provider, project_id, "future", Some(sha1))
                                .await
                                .is_err()
                        );
                        assert!(
                            validate(&c, *provider, project_id, version_id, Some("changed"))
                                .await
                                .is_err()
                        );
                        if project_id == "Iw9mZi4a" {
                            assert_eq!(version_id, "SHIWzCYM");
                            assert_eq!(sha1, "2f940d980ec7ebc701863d6c35e3b7f266713ef5");
                            polyplus = true;
                        }
                        sha1
                    }
                    BundleFileKind::External { file, .. } => {
                        assert!(file.url.contains("/releases/download/"));
                        external.insert(&file.sha1);
                        &file.sha1
                    }
                };
                assert_eq!(hash.len(), 40);
                if f.enabled {
                    enabled.insert(hash);
                } else {
                    optional.insert(hash);
                }
            }
        }
        assert!(polyplus);
        assert_eq!((enabled.len(), optional.len(), external.len()), (84, 3, 9));
    }

    #[tokio::test]
    async fn clean_install_and_cache_repair_need_no_catalog() {
        let scratch = polyio::testing::ScratchDir::new("wc189-lock");
        let dir = scratch.path().join("lock");
        let a = archives(&dir, GameLoader::Ornithe, "1.8.9").await.unwrap();
        assert_eq!(a.len(), 4);
        tokio::fs::write(&a[0].bundle.path, b"future")
            .await
            .unwrap();
        tokio::fs::remove_file(&a[1].bundle.path).await.unwrap();
        let b = archives(&dir, GameLoader::Ornithe, "1.8.9").await.unwrap();
        for (i, p) in b.iter().enumerate() {
            assert_eq!(
                tokio::fs::read(&p.bundle.path).await.unwrap(),
                locked("1.8.9").unwrap().0[i].1
            );
            assert_eq!(p.manifest.files, a[i].manifest.files);
        }
    }

    #[tokio::test]
    async fn unrelated_instances_are_unrestricted() {
        let mut c = client();
        for kind in [ClusterKind::Modded, ClusterKind::Vanilla] {
            c.kind = kind as i64;
            assert!(!applies(&c));
            assert!(
                validate(&c, ProviderId::Modrinth, "Iw9mZi4a", "future", None)
                    .await
                    .is_ok()
            );
        }
        c = client();
        c.user_created = 1;
        assert!(!applies(&c));
        c = client();
        c.linked_modpack_hash = Some("pack".into());
        assert!(!applies(&c));
        c = client();
        c.mc_version = "1.21.1".into();
        assert!(!applies(&c));
        c = client();
        c.mc_loader = GameLoader::Fabric as i64;
        assert!(applies(&c));
    }

    #[tokio::test]
    async fn distinct_fabric_manifests() {
        for v in ["1.21.1", "1.21.11", "26.1.2", "26.2", "26.3", "26.4.1"] {
            let ms = manifests(v).await.unwrap();
            assert_eq!(ms.len(), 4);
            assert!(ms.iter().all(|m| m.mc_version == v && !m.files.is_empty()));
        }
    }
}
