use anyhow::bail;
use reqwest::blocking::{Client, Response};
use serde_json::{Value, json};

use crate::config::Project;

pub struct CreateCatalog {
    pub title: String,
    pub lang: String,
    pub description: String,
    pub publisher: String,
    pub rights_holder: String,
}

pub fn create(project: &Project, token: &str, params: &CreateCatalog) -> anyhow::Result<()> {
    let body = json!({
        "@context": {
            "dcat": "http://www.w3.org/ns/dcat#",
            "dct": "http://purl.org/dc/terms/"
        },
        "@type": "dcat:Catalog",
        "dct:title": { "@value": params.title, "@language": params.lang },
        "dct:description": { "@value": params.description, "@language": params.lang },
        "dct:publisher": { "@id": params.publisher },
        "dct:rightsHolder": { "@id": params.rights_holder }
    });
    let response = Client::new()
        .post(format!("{}/admin/catalog", project.base_url))
        .bearer_auth(token)
        .header("content-type", "application/ld+json")
        .body(body.to_string())
        .send()?;
    print_response(response)
}

pub fn list(project: &Project, token: &str) -> anyhow::Result<()> {
    let response = Client::new()
        .get(format!("{}/admin/catalog", project.base_url))
        .bearer_auth(token)
        .send()?;
    print_response(response)
}

pub fn get(project: &Project, token: &str, id: &str) -> anyhow::Result<()> {
    let response = Client::new()
        .get(format!("{}/admin/catalog/{id}", project.base_url))
        .bearer_auth(token)
        .send()?;
    print_response(response)
}

pub fn delete(project: &Project, token: &str, id: &str) -> anyhow::Result<()> {
    let response = Client::new()
        .delete(format!("{}/admin/catalog/{id}", project.base_url))
        .bearer_auth(token)
        .send()?;
    print_response(response)
}

fn print_response(response: Response) -> anyhow::Result<()> {
    let status = response.status();
    let text = response.text()?;
    if !status.is_success() {
        bail!("{status}: {text}");
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(value) => println!("{}", serde_json::to_string_pretty(&value)?),
        Err(_) => println!("{status}"),
    }
    Ok(())
}
