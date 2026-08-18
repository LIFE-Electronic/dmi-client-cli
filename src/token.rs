use std::path::Path;

use anyhow::{Context, bail};
use ishare::ishare::ISHARE;
use serde::Deserialize;

use crate::config::{Profile, Project};

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

pub fn client_assertion(profile: &Profile, audience: &str) -> anyhow::Result<String> {
    if !Path::new(&profile.client_cert_path).is_file() {
        bail!(
            "client certificate not found at {}",
            profile.client_cert_path
        );
    }
    let ishare = ISHARE::new(
        profile.client_cert_path.clone(),
        profile.client_cert_pass.clone(),
        profile.satellite_url.clone(),
        None,
        profile.client_eori.clone(),
        profile.satellite_eori.clone(),
        None,
    )
    .context("could not load client certificate")?;
    ishare
        .create_client_assertion(audience.to_owned())
        .context("could not create client assertion")
}

pub fn machine_token(profile: &Profile, project: &Project) -> anyhow::Result<String> {
    let assertion = client_assertion(profile, &project.audience_eori)?;

    let response = reqwest::blocking::Client::new()
        .post(format!("{}/connect/machine/token", project.base_url))
        .form(&[
            ("grant_type", "client_credentials"),
            (
                "client_assertion_type",
                "urn:ietf:params:oauth:client-assertion-type:jwt-bearer",
            ),
            ("client_id", profile.client_eori.as_str()),
            ("client_assertion", assertion.as_str()),
            ("scope", "iSHARE"),
        ])
        .send()
        .context("token request failed")?;

    let status = response.status();
    if !status.is_success() {
        bail!(
            "token request returned {status}: {}",
            response.text().unwrap_or_default()
        );
    }
    let token: TokenResponse = response.json().context("invalid token response")?;
    Ok(token.access_token)
}
