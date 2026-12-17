use std::path::PathBuf;

use clap::{Parser, Subcommand};

mod catalog;
mod compliance;
mod config;
mod token;

#[derive(Parser)]
struct Cli {
    #[arg(long, global = true, default_value = "config.json")]
    config: PathBuf,
    #[arg(long, short, global = true)]
    profile: Option<String>,
    project: String,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Token,
    GetOfferDossier {
        id: uuid::Uuid,
    },
    /// Create an unsigned transaction dossier from a JSON request file
    CreateTransactionDossier {
        request: PathBuf,
    },
    GetTransactionDossier {
        id: uuid::Uuid,
    },
    /// Fetch one JWT per offer or transaction dossier, in argument order
    ComplianceToken {
        #[arg(required = true, num_args = 1.., value_name = "DOSSIER_ID")]
        dossier_ids: Vec<uuid::Uuid>,
        /// Print JSON claims without verifying signatures
        #[arg(long)]
        decode: bool,
    },
    Assertion {
        #[arg(long)]
        audience: Option<String>,
    },
    CreateCatalog {
        #[arg(long)]
        title: String,
        #[arg(long, default_value = "en")]
        lang: String,
        #[arg(long)]
        description: String,
        #[arg(long)]
        publisher: String,
        #[arg(long)]
        rights_holder: String,
    },
    ListCatalogs,
    GetCatalog {
        id: String,
    },
    DeleteCatalog {
        id: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let config = config::read_config(&cli.config)?;
    let (profile_name, profile) = config.profile(cli.profile.as_deref())?;
    let project = config.project(&cli.project)?;
    eprintln!("using profile '{profile_name}' ({})", profile.client_eori);

    match cli.command {
        Command::Assertion { audience } => {
            let audience = audience.as_deref().unwrap_or(&project.audience_eori);
            println!("{}", token::client_assertion(profile, audience)?);
        }
        Command::Token => println!("{}", token::machine_token(profile, project)?),
        Command::GetOfferDossier { id } => {
            compliance::get_dossier(profile, project, "offer-dossier", id)?
        }
        Command::CreateTransactionDossier { request } => {
            compliance::create_transaction_dossier(profile, project, &request)?
        }
        Command::GetTransactionDossier { id } => {
            compliance::get_dossier(profile, project, "transaction-dossier", id)?
        }
        Command::ComplianceToken {
            dossier_ids,
            decode,
        } => compliance::run(profile, project, &dossier_ids, decode)?,
        Command::CreateCatalog {
            title,
            lang,
            description,
            publisher,
            rights_holder,
        } => {
            let access_token = token::machine_token(profile, project)?;
            catalog::create(
                project,
                &access_token,
                &catalog::CreateCatalog {
                    title,
                    lang,
                    description,
                    publisher,
                    rights_holder,
                },
            )?
        }
        Command::ListCatalogs => {
            let access_token = token::machine_token(profile, project)?;
            catalog::list(project, &access_token)?
        }
        Command::GetCatalog { id } => {
            let access_token = token::machine_token(profile, project)?;
            catalog::get(project, &access_token, &id)?
        }
        Command::DeleteCatalog { id } => {
            let access_token = token::machine_token(profile, project)?;
            catalog::delete(project, &access_token, &id)?
        }
    }
    Ok(())
}
