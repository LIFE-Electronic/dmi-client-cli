# dmi-client-cli

CLI for talking to DMI/iSHARE services: fetch machine tokens and manage DCAT catalogs.

## Config

Copy `config.example.json` to `config.json` (or point elsewhere with `--config`):

```json
{
  "default_profile": "LIFE",
  "profiles": {
    "LIFE": {
      "client_eori": "NL.EORI.LIFEELEC4DMI",
      "client_cert_path": "/path/to/NL.EORI.LIFEELEC4DMI.p12",
      "client_cert_pass": "changeme"
    }
  },
  "projects": {
    "dcat_broker": {
      "base_url": "https://broker.dexes.eu",
      "audience_eori": "NL.EORI.LIFEELEC4DMI"
    }
  }
}
```

- **profiles** — who you are: your EORI and `.p12` client certificate and password. Select one with `--profile`, or omit it to use `default_profile`.
- **projects** — where you're calling: the API `base_url` and the `audience_eori` the token is issued for. Every command takes a project name as its first argument.

## Usage

```sh
cargo run -- <project> <command>
```

```sh
# print a machine token
dmi-client-cli dcat_broker token

# print a client assertion (optionally for another audience)
dmi-client-cli dcat_broker assertion --audience EU.EORI.DMISAT

# catalogs
dmi-client-cli dcat_broker create-catalog \
  --title "My catalog" \
  --description "Example catalog" \
  --publisher "urn:ishare:NL.EORI.LIFEELEC4DMI" \
  --rights-holder "urn:ishare:NL.EORI.LIFEELEC4DMI"

dmi-client-cli dcat_broker list-catalogs
dmi-client-cli dcat_broker get-catalog <id>
dmi-client-cli dcat_broker delete-catalog <id>
```

## Dossiers and compliance tokens

```sh
dmi-client-cli --profile CLEARING_V3 governance_v4_staging get-offer-dossier <offer-id>
dmi-client-cli --profile CLEARING_V3 governance_v4_staging get-transaction-dossier <transaction-id>
dmi-client-cli --profile CLEARING_V3 governance_v4_staging compliance-token <offer-id> <transaction-id>
```

Pass one or more dossier UUIDs to print one JWT per line. Add `--decode` for JSON claims (an array for multiple dossiers). Decoding does not verify signatures.

To create an unsigned staging transaction dossier, run `dmi-client-cli --profile CLEARING_V3 governance_v4_staging create-transaction-dossier request.json`. This sends the supplied JSON object once, without adding defaults or signing the dossier. Check the transaction ID before retrying an ambiguous failure.
