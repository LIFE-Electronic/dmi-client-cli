use std::path::Path;

use anyhow::{Context, bail};
use ishare::Identity;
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
    let identity = Identity::from_p12(
        &profile.client_cert_path,
        &profile.client_cert_pass,
        &profile.client_eori,
    )
    .context("could not load client certificate")?;
    identity
        .create_client_assertion(audience.to_owned())
        .context("could not create client assertion")
}

pub fn machine_token(profile: &Profile, project: &Project) -> anyhow::Result<String> {
    request_token(
        &reqwest::blocking::Client::new(),
        profile,
        project,
        "/connect/machine/token",
    )
}

pub fn request_token(
    client: &reqwest::blocking::Client,
    profile: &Profile,
    project: &Project,
    path: &str,
) -> anyhow::Result<String> {
    let assertion = client_assertion(profile, &project.audience_eori)?;

    let response = client
        .post(format!("{}{path}", project.base_url.trim_end_matches('/')))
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
