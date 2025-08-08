use crate::github::GitHubClient;
use crate::json_store::{asset_path, read_raw, write_raw};
use crate::models::{Book, Game, Project, Review};
use crate::ui::{self, UiState};
use anyhow::{Context, Result};
use std::path::PathBuf;

pub struct App {
    pub ui: UiState,
    gh: GitHubClient,
}

impl App {
    pub async fn new() -> Result<Self> {
        let gh = GitHubClient::from_env().context("creating github client")?;
        let ui = UiState::new();
        Ok(Self { ui, gh })
    }

    pub fn draw(&mut self, f: &mut ratatui::Frame) {
        self.ui.draw(f);
    }

    /// Handle key event, return Ok(Some(true)) when app should exit.
    pub async fn handle_key(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> Result<Option<bool>> {
        // First let UI consume the key
        if let Some(action) = self.ui.handle_key(key).await {
            match action {
                ui::UiAction::Exit => return Ok(Some(true)),
                ui::UiAction::PullAsset(asset) => {
                    self.pull_asset(&asset).await?;
                }
                ui::UiAction::PushAsset(asset) => {
                    self.push_asset(&asset).await?;
                }
                ui::UiAction::SaveRaw { asset, content } => {
                    write_raw(&asset, &content)?;
                    // optionally notify ui
                }
                // The Ui will directly call read/write of typed data via json_store when saving forms.
                _ => {}
            }
        }
        Ok(None)
    }

    async fn pull_asset(&mut self, asset: &str) -> Result<()> {
        let path: PathBuf = asset_path(asset)?;
        // download to path
        let res = self.gh.download_asset(asset, &path).await;
        match res {
            Ok(_) => {
                self.ui
                    .set_status(&format!("Pulled {} -> {}", asset, path.display()));
            }
            Err(e) => {
                self.ui
                    .set_status(&format!("Failed to pull {}: {}", asset, e));
            }
        }
        Ok(())
    }

    async fn push_asset(&mut self, asset: &str) -> Result<()> {
        let path: PathBuf = asset_path(asset)?;
        if !path.exists() {
            self.ui
                .set_status(&format!("Local asset not found: {}", path.display()));
            return Ok(());
        }
        let res = self.gh.replace_asset_with_file(asset, &path).await;
        match res {
            Ok(_) => {
                self.ui.set_status(&format!("Pushed {} to release", asset));
            }
            Err(e) => {
                self.ui.set_status(&format!("Failed to push {}: {}", asset, e));
            }
        }
        Ok(())
    }
}

