use anyhow::{bail, Context};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    config::{Profile, Project},
    token,
};

#[derive(Deserialize)]
struct ComplianceResponse {
    #[serde(rename = "complianceToken")]
    token: String,
}

fn claims(jwt: &str) -> anyhow::Result<Value> {
    let mut parts = jwt.split('.');
    let (Some(header), Some(payload), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        bail!("expected a compact JWT");
    };
    if header.is_empty() || signature.is_empty() {
        bail!("missing JWT header or signature");
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(payload)
        .context("invalid JWT payload encoding")?;
    let object: serde_json::Map<String, Value> =
        serde_json::from_slice(&bytes).context("invalid JWT claims")?;
    Ok(Value::Object(object))
}

fn governance(profile: &Profile, project: &Project) -> anyhow::Result<(Client, String)> {
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let access = token::request_token(&client, profile, project, "/connect/token")?;
    Ok((client, access))
}

fn fetch(
    client: &Client,
    access: &str,
    project: &Project,
    path: &str,
) -> anyhow::Result<reqwest::blocking::Response> {
    let base = project.base_url.trim_end_matches('/');
    let response = client
        .get(format!("{base}/v4/{path}"))
        .bearer_auth(access)
        .send()
        .with_context(|| format!("request failed for {path}"))?;
    if !response.status().is_success() {
        bail!("{path} returned {}", response.status());
    }
    Ok(response)
}

pub fn create_transaction_dossier(
    profile: &Profile,
    project: &Project,
    request: &std::path::Path,
) -> anyhow::Result<()> {
    let body: serde_json::Map<String, Value> = serde_json::from_slice(&std::fs::read(request)?)?;
    let (client, access) = governance(profile, project)?;
    let base = project.base_url.trim_end_matches('/');
    let response = client
        .post(format!("{base}/v4/transaction-dossier"))
        .bearer_auth(access)
        .json(&body)
        .send()?;
    let status = response.status();
    let text = response.text()?;
    if !status.is_success() {
        bail!("transaction dossier creation returned {status}: {text}");
    }
    println!("{text}");
    Ok(())
}

pub fn get_dossier(
    profile: &Profile,
    project: &Project,
    kind: &str,
    id: Uuid,
) -> anyhow::Result<()> {
    let (client, access) = governance(profile, project)?;
    let body: Value = fetch(&client, &access, project, &format!("{kind}/{id}"))?
        .json()
        .with_context(|| format!("invalid dossier response for {id}"))?;
    println!("{}", serde_json::to_string_pretty(&body)?);
    Ok(())
}

pub fn run(profile: &Profile, project: &Project, ids: &[Uuid], decode: bool) -> anyhow::Result<()> {
    let (client, access) = governance(profile, project)?;
    let mut results = Vec::new();
    for id in ids {
        let response = fetch(
            &client,
            &access,
            project,
            &format!("dossier/{id}/compliance-token"),
        )?;
        let body: ComplianceResponse = response
            .json()
            .with_context(|| format!("invalid compliance response for dossier {id}"))?;
        if body.token.trim().is_empty() {
            bail!("empty compliance token for dossier {id}");
        }
        results.push(body.token);
    }
    if decode {
        let mut values = results
            .iter()
            .zip(ids)
            .map(|(jwt, id)| claims(jwt).with_context(|| format!("invalid token for dossier {id}")))
            .collect::<anyhow::Result<Vec<_>>>()?;
        let output = if values.len() == 1 {
            values.remove(0)
        } else {
            Value::Array(values)
        };
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        println!("{}", results.join("\n"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_extra_claims() {
        let input = serde_json::json!({"offerDossierId":"offer","policies":[{"action":"Read"}]});
        let payload = URL_SAFE_NO_PAD.encode(input.to_string());
        assert_eq!(claims(&format!("e30.{payload}.sig")).unwrap(), input);
    }

    #[test]
    fn rejects_malformed_payloads() {
        for jwt in ["bad", "a.!.b", "a.e30.b.c", "a.W10.b", "a.e30."] {
            assert!(claims(jwt).is_err());
        }
    }
}
