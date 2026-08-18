use std::collections::HashMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, bail};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub default_profile: Option<String>,
    pub profiles: HashMap<String, Profile>,
    pub projects: HashMap<String, Project>,
}

#[derive(Deserialize)]
pub struct Profile {
    pub client_eori: String,
    pub client_cert_path: String,
    pub client_cert_pass: String,
    pub satellite_url: String,
    pub satellite_eori: String,
}

#[derive(Deserialize)]
pub struct Project {
    pub base_url: String,
    pub audience_eori: String,
}

pub fn read_config(path: &Path) -> anyhow::Result<Config> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("could not read config file {}", path.display()))?;
    serde_json::from_str(&content)
        .with_context(|| format!("could not parse config file {}", path.display()))
}

impl Config {
    pub fn profile(&self, name: Option<&str>) -> anyhow::Result<(&str, &Profile)> {
        let name = match name.or(self.default_profile.as_deref()) {
            Some(name) => name,
            None => bail!("no --profile given and no default_profile in config"),
        };
        match self.profiles.get_key_value(name) {
            Some((name, profile)) => Ok((name, profile)),
            None => bail!(
                "unknown profile '{name}', available: {}",
                self.profiles.keys().cloned().collect::<Vec<_>>().join(", ")
            ),
        }
    }

    pub fn project(&self, name: &str) -> anyhow::Result<&Project> {
        match self.projects.get(name) {
            Some(project) => Ok(project),
            None => bail!(
                "unknown project '{name}', available: {}",
                self.projects.keys().cloned().collect::<Vec<_>>().join(", ")
            ),
        }
    }
}
