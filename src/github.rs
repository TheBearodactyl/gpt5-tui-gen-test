use anyhow::{Context, Result};
use octocrab::{Octocrab, models::repos::Release};
use std::path::Path;
use tokio::{fs::File, io::AsyncWriteExt};

pub struct GitHubClient {
    octo: Octocrab,
    owner: String,
    repo: String,
}

impl GitHubClient {
    pub fn from_env() -> Result<Self> {
        let token = std::env::var("GITHUB_TOKEN").context("GITHUB_TOKEN env var not set")?;
        let owner = std::env::var("GITHUB_OWNER").context("GITHUB_OWNER env var not set")?;
        let repo = std::env::var("GITHUB_REPO").context("GITHUB_REPO env var not set")?;
        let octo = Octocrab::builder().personal_token(token).build()?;
        Ok(Self { octo, owner, repo })
    }

    pub fn new(
        owner: impl Into<String>,
        repo: impl Into<String>,
        token: impl Into<String>,
    ) -> Self {
        let octo = Octocrab::builder()
            .personal_token(token.into())
            .build()
            .unwrap();
        Self {
            octo,
            owner: owner.into(),
            repo: repo.into(),
        }
    }

    pub async fn get_latest_release(&self) -> Result<Release> {
        let release = self
            .octo
            .repos(&self.owner, &self.repo)
            .releases()
            .get_latest()
            .await?;
        Ok(release)
    }

    // Rewritten - Not by GPT-5
    pub async fn download_asset(&self, asset_name: &str, dest: &Path) -> Result<()> {
        let release = self
            .octo
            .repos(&self.owner, &self.repo)
            .releases()
            .get_latest()
            .await?;

        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| format!("Asset '{}' not found in latest release", asset_name))
            .expect("Failed to find asset");

        let response = reqwest::get(asset.clone().browser_download_url).await?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!(format!(
                "Failed to download asset: HTTP {}",
                response.status()
            )));
        }

        let bytes = response.bytes().await?;

        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let mut file = File::create(dest).await?;
        file.write_all(&bytes).await?;
        file.flush().await?;

        Ok(())
    }

    pub async fn upload_asset(&self, asset_name: &str, file_path: &Path) -> Result<()> {
        let release = self.get_latest_release().await?;
        if let Some(asset) = release.assets.iter().find(|a| a.name == asset_name) {
            self.octo
                .repos(&self.owner, &self.repo)
                .releases()
                .delete(asset.id.into_inner())
                .await?;
        }

        self.octo
            .repos(&self.owner, &self.repo)
            .releases()
            .upload_asset(
                release.id.into_inner(),
                file_path.as_os_str().to_str().unwrap(),
                "application/json".bytes().collect(),
            )
            .send()
            .await
            .context("Failed to upload asset");
        Ok(())
    }

    pub async fn replace_asset_with_file(&self, asset_name: &str, file_path: &Path) -> Result<()> {
        let rel = self.get_latest_release().await?;
        // delete existing asset if exists
        if let Some(existing) = rel.assets.iter().find(|a| a.name == asset_name) {
            self.octo
                .repos(&self.owner, &self.repo)
                .releases()
                .delete(existing.id.into_inner())
                .await
                .context("deleting old asset")?;
        }
        // upload asset
        let reader = tokio::fs::read(file_path).await?;
        self.octo
            .repos(&self.owner, &self.repo)
            .releases()
            .upload_asset(
                rel.id.into_inner(),
                file_path.as_os_str().to_str().unwrap(),
                "application/json".bytes().collect(),
            )
            .send()
            .await
            .context("uploading asset")?;
        Ok(())
    }
}
