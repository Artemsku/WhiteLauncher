use anyhow::{Context, Result, ensure};
use reqwest::blocking::{Client, Response};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    path::Path,
    time::Duration,
};

pub const LATEST: &str = "https://github.com/Artemsku/WhiteLauncher/releases/latest";
const API: &str = "https://api.github.com/repos/Artemsku/WhiteLauncher/releases/latest";
const FILE: &str = "WhiteLauncher-Setup.exe";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    body: Option<String>,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}
pub struct Update {
    pub version: String,
    pub notes: String,
    size: u64,
    hash: String,
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut buf = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(buf, "{b:02x}").unwrap();
    }
    buf
}
fn parse(data: &[u8], current: &str) -> Result<Option<Update>> {
    let r: Release = serde_json::from_slice(data)?;
    let v = Version::parse(&r.tag_name)?;
    if r.draft
        || r.prerelease
        || !v.pre.is_empty()
        || !v.build.is_empty()
        || v <= Version::parse(current)?
    {
        return Ok(None);
    }
    let a = r
        .assets
        .iter()
        .find(|a| a.name == FILE)
        .context("missing Windows installer")?;
    ensure!(
        (1..=512 * 1024 * 1024).contains(&a.size),
        "invalid installer size"
    );
    ensure!(
        r.assets
            .iter()
            .any(|a| a.name == "WhiteLauncher-Setup.exe.sig" && a.size == 64),
        "missing signature"
    );
    let hash = a
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .context("missing SHA-256")?;
    ensure!(
        hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()),
        "invalid SHA-256"
    );
    Ok(Some(Update {
        version: r.tag_name,
        notes: r.body.unwrap_or_default(),
        size: a.size,
        hash: hash.to_ascii_lowercase(),
    }))
}
fn client() -> Result<Client> {
    let _ = rustls::crypto::ring::default_provider().install_default();
    Ok(Client::builder()
        .user_agent(concat!("WhiteLauncher/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::custom(|a| {
            if a.previous().len() >= 5
                || !matches!(
                    a.url().host_str(),
                    Some(
                        "github.com"
                            | "release-assets.githubusercontent.com"
                            | "objects.githubusercontent.com"
                    )
                )
                || a.url().scheme() != "https"
            {
                a.stop()
            } else {
                a.follow()
            }
        }))
        .build()?)
}
fn small(res: Response, max: u64) -> Result<Vec<u8>> {
    ensure!(res.status().is_success(), "GitHub HTTP {}", res.status());
    let mut bytes = Vec::new();
    res.take(max + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= max, "oversized response");
    Ok(bytes)
}
pub fn latest() -> Result<Option<Update>> {
    parse(
        &small(client()?.get(API).send()?, 1024 * 1024)?,
        env!("CARGO_PKG_VERSION"),
    )
}
pub fn should_prompt(version: &str, skipped: &str, automatic: bool) -> bool {
    !automatic || version != skipped.trim()
}
impl Update {
    fn verify(&self, sig: &[u8]) -> Result<()> {
        let hex = include_str!("../publisher.key.pub").trim();
        ensure!(hex.is_ascii() && hex.len() == 130, "invalid publisher key");
        let mut key = [0u8; 65];
        for (i, b) in key.iter_mut().enumerate() {
            *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)?;
        }
        let message = format!("WhiteLauncher/windows-x64/{}/{}", self.version, self.hash);
        ring::signature::UnparsedPublicKey::new(&ring::signature::ECDSA_P256_SHA256_FIXED, key)
            .verify(message.as_bytes(), sig)
            .map_err(|_| anyhow::anyhow!("invalid publisher signature"))
    }
    fn transfer(
        &self,
        mut source: impl Read,
        mut out: impl Write,
        progress: impl Fn(u64, u64),
    ) -> Result<()> {
        let mut hash = Sha256::new();
        let mut buf = [0; 65536];
        let (mut count, mut sent) = (0u64, 0);
        loop {
            let n = source.read(&mut buf)?;
            if n == 0 {
                break;
            }
            count += n as u64;
            ensure!(count <= self.size, "installer too large");
            hash.update(&buf[..n]);
            out.write_all(&buf[..n])?;
            if count - sent >= 512 * 1024 || count == self.size {
                progress(count, self.size);
                sent = count;
            }
        }
        ensure!(
            count == self.size && hex(&hash.finalize()) == self.hash,
            "installer size or SHA-256 mismatch"
        );
        Ok(())
    }
    pub fn download(&self, path: &Path, progress: impl Fn(u64, u64)) -> Result<()> {
        let http = client()?;
        let url = format!(
            "https://github.com/Artemsku/WhiteLauncher/releases/download/{}/{FILE}",
            self.version
        );
        let sig = small(http.get(format!("{url}.sig")).send()?, 64)?;
        self.verify(&sig)?;
        let response = http
            .get(url)
            .timeout(Duration::from_secs(1800))
            .send()?
            .error_for_status()?;
        ensure!(
            response.status() == reqwest::StatusCode::OK,
            "unexpected download response"
        );
        let mut file = std::fs::File::create_new(path)?;
        self.transfer(response, &mut file, progress)?;
        file.sync_all()?;
        Ok(())
    }
    pub fn verify_disk(&self, file: &mut std::fs::File) -> Result<()> {
        self.transfer(file, std::io::sink(), |_, _| {})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> serde_json::Value {
        serde_json::json!({"tag_name":"1.0.2","draft":false,"prerelease":false,"body":"Changes","assets":[{"name":FILE,"size":12,"digest":format!("sha256:{}",hex(&Sha256::digest(b"test payload")))},{"name":"WhiteLauncher-Setup.exe.sig","size":64}]})
    }
    fn check(r: serde_json::Value) -> Result<Option<Update>> {
        parse(&serde_json::to_vec(&r)?, "1.0.1")
    }
    #[test]
    fn stable_only() {
        for tag in ["1.0.0", "1.0.1", "1.0.2-beta", "1.0.2+test"] {
            let mut r = sample();
            r["tag_name"] = tag.into();
            assert!(check(r).unwrap().is_none());
        }
        for flag in ["draft", "prerelease"] {
            let mut r = sample();
            r[flag] = true.into();
            assert!(check(r).unwrap().is_none());
        }
        assert!(check(sample()).unwrap().is_some());
    }
    #[test]
    fn skip() {
        assert!(!should_prompt("1.0.2", "1.0.2", true));
        assert!(should_prompt("1.0.2", "1.0.2", false));
        assert!(should_prompt("1.0.3", "1.0.2", true));
    }
    #[test]
    fn missing_assets() {
        let mut r = sample();
        r["assets"][0]["digest"] = serde_json::Value::Null;
        assert!(check(r).is_err());
        let mut r = sample();
        r["assets"][1]["size"] = 0.into();
        assert!(check(r).is_err());
    }
    #[test]
    fn publisher_and_hash() {
        let mut u = check(sample()).unwrap().unwrap();
        let sig = include_bytes!("../test-payload.sig");
        u.verify(sig).unwrap();
        for payload in [
            "test payload",
            "test payloAd",
            "short",
            "longer than expected",
        ] {
            assert_eq!(
                u.transfer(payload.as_bytes(), std::io::sink(), |_, _| {})
                    .is_ok(),
                payload == "test payload"
            );
        }
        u.version = "1.0.3".into();
        assert!(u.verify(sig).is_err());
        u.version = "1.0.2".into();
        u.hash = "0".repeat(64);
        assert!(u.verify(sig).is_err());
    }
}
