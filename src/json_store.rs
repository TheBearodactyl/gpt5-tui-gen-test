use anyhow::{Context, Result};
use dirs::home_dir;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fs;
use std::path::PathBuf;

pub fn cache_dir() -> Result<PathBuf> {
    let mut d = home_dir().context("couldn't find home dir")?;
    d.push(".site_data_tui");
    if !d.exists() {
        fs::create_dir_all(&d)?;
    }
    Ok(d)
}

pub fn asset_path(asset: &str) -> Result<PathBuf> {
    let mut p = cache_dir()?;
    p.push(asset);
    Ok(p)
}

pub fn read_asset<T: DeserializeOwned>(asset: &str) -> Result<T> {
    let p = asset_path(asset)?;
    let s = fs::read_to_string(&p).with_context(|| format!("reading {}", p.display()))?;
    let v = serde_json::from_str(&s).with_context(|| format!("parsing json in {}", p.display()))?;
    Ok(v)
}

pub fn write_asset<T: Serialize>(asset: &str, value: &T) -> Result<()> {
    let p = asset_path(asset)?;
    let s = serde_json::to_string_pretty(value)?;
    fs::write(&p, s.as_bytes()).with_context(|| format!("writing {}", p.display()))?;
    Ok(())
}

pub fn read_raw(asset: &str) -> Result<String> {
    let p = asset_path(asset)?;
    let s = fs::read_to_string(&p)?;
    Ok(s)
}

pub fn write_raw(asset: &str, content: &str) -> Result<()> {
    let p = asset_path(asset)?;
    fs::write(&p, content)?;
    Ok(())
}
