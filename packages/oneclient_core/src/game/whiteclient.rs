use std::path::{Path, PathBuf};

use oneclient_cluster::{Cluster, ClusterKind};
use oneclient_common::domain::GameLoader;

use crate::LauncherResult;

const CLIENT: &[u8] = include_bytes!("../../../../whiteclient/whiteclient-1.8.9.jar");
const ADD_MODS: &str = "-Dfabric.addMods=";

fn payload(cluster: &Cluster) -> Option<&'static [u8]> {
    if cluster.kind != ClusterKind::OneClient
        || cluster.user_created
        || cluster.linked_modpack_hash.is_some()
    {
        return None;
    }
    if cluster.mc_version == "1.8.9"
        && matches!(cluster.mc_loader, GameLoader::Ornithe | GameLoader::Fabric)
    {
        return Some(CLIENT);
    }
    if cluster.mc_loader != GameLoader::Fabric {
        return None;
    }
    match cluster.mc_version.as_str() {
        "1.21.1" => Some(include_bytes!(
            "../../../../whiteclient/whiteclient-1.21.1.jar"
        )),
        "1.21.11" => Some(include_bytes!(
            "../../../../whiteclient/whiteclient-1.21.11.jar"
        )),
        "26.1.2" => Some(include_bytes!(
            "../../../../whiteclient/whiteclient-26.1.2.jar"
        )),
        "26.2" => Some(include_bytes!(
            "../../../../whiteclient/whiteclient-26.2.jar"
        )),
        "26.3" => Some(include_bytes!(
            "../../../../whiteclient/whiteclient-26.3.jar"
        )),
        "26.4.1" => Some(include_bytes!(
            "../../../../whiteclient/whiteclient-26.4.1.jar"
        )),

        _ => None,
    }
}
pub(super) fn eligible(cluster: &Cluster) -> bool {
    payload(cluster).is_some()
}

// Keep the built-in mod outside shared and user-managed mods directories.
// Fabric discovers this JAR only when we explicitly pass it to this process.
async fn install(dir: &Path, version: &str, data: &[u8]) -> LauncherResult<PathBuf> {
    let dir = dir.join(".whiteclient");
    let jar = dir.join(format!("whiteclient-{version}.jar"));
    if tokio::fs::metadata(&jar)
        .await
        .is_ok_and(|m| m.is_file() && m.len() == data.len() as u64)
        && tokio::fs::read(&jar).await?.as_slice() == data
    {
        return Ok(jar);
    }
    polyio::create_dir_all(&dir).await?;
    polyio::write_atomic(&jar, data).await?;
    Ok(jar)
}

pub(crate) async fn ensure(cluster: &Cluster) -> LauncherResult<Option<PathBuf>> {
    let Some(bytes) = payload(cluster) else {
        return Ok(None);
    };
    Ok(Some(
        install(&cluster.dir()?, &cluster.mc_version, bytes).await?,
    ))
}

pub(crate) fn attach(args: &mut Vec<String>, jar: &Path) {
    if let Some(arg) = args.iter_mut().rev().find(|s| s.starts_with(ADD_MODS)) {
        let sep = if cfg!(windows) { ';' } else { ':' };
        if !arg[ADD_MODS.len()..]
            .split(sep)
            .any(|s| Path::new(s) == jar)
        {
            if arg.len() > ADD_MODS.len() {
                arg.push(sep);
            }
            arg.push_str(&jar.to_string_lossy());
        }
    } else {
        args.push(format!("{ADD_MODS}{}", jar.display()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oneclient_cluster::ClusterStage;

    #[tokio::test]
    async fn only_provisioned_client() {
        let mut c = Cluster {
            id: 1,
            name: "WhiteClient".into(),
            folder_name: "1.8.9 Fabric".into(),
            setting_profile_name: None,
            mc_version: "1.8.9".into(),
            mc_loader: GameLoader::Ornithe,
            mc_loader_version: None,
            stage: ClusterStage::Ready,
            created_at: None,
            last_played: None,
            overall_played: Default::default(),
            linked_modpack_hash: None,
            kind: ClusterKind::OneClient,
            user_created: false,
            description: None,
            tags: vec![],
            cover_path: None,
            dir_target: Default::default(),
            takes_bundles: false,
        };
        assert!(eligible(&c));
        c.mc_loader = GameLoader::Fabric;
        assert!(eligible(&c));
        c.user_created = true;
        assert!(ensure(&c).await.unwrap().is_none());
        c.user_created = false;
        c.takes_bundles = true;
        for kind in [ClusterKind::Modded, ClusterKind::Vanilla] {
            c.kind = kind;
            assert!(ensure(&c).await.unwrap().is_none());
        }
        c.kind = ClusterKind::OneClient;
        c.linked_modpack_hash = Some("pack".into());
        assert!(!eligible(&c));
        c.linked_modpack_hash = None;
        c.mc_loader = GameLoader::Forge;
        assert!(!eligible(&c));
        c.mc_loader = GameLoader::Ornithe;
        c.mc_loader = GameLoader::Fabric;
        for version in ["1.21.1", "1.21.11", "26.1.2", "26.2", "26.3", "26.4.1"] {
            c.mc_version = version.into();
            assert!(eligible(&c));
            c.user_created = true;
            assert!(!eligible(&c));
            c.user_created = false;
        }
        c.mc_loader = GameLoader::Ornithe;
        assert!(!eligible(&c));
    }

    #[tokio::test]
    async fn install_and_repair_in_private_folder() {
        let root = polyio::testing::ScratchDir::new("wc189");
        let dir = root.path().join("1.8.9 Fabric");
        let jar = install(&dir, "1.8.9", CLIENT).await.unwrap();
        assert_eq!(tokio::fs::read(&jar).await.unwrap(), CLIENT);
        assert!(!dir.join("mods").exists());
        tokio::fs::write(&jar, vec![0; CLIENT.len()]).await.unwrap();
        install(&dir, "1.8.9", CLIENT).await.unwrap();
        assert_eq!(tokio::fs::read(&jar).await.unwrap(), CLIENT);
        let mut args = vec![format!("{ADD_MODS}custom.jar")];
        attach(&mut args, &jar);
        attach(&mut args, &jar);
        assert_eq!(args.len(), 1);
        assert_eq!(args[0].matches("whiteclient-1.8.9.jar").count(), 1);
        assert!(args[0].contains("custom.jar"));
    }
}
