use serde::Deserialize;
use serde::Serialize;

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct IntegrationsConfig {
    pub discord_api_key: String,
    pub codedb_connection_string: String,
    pub gearbot_connection_string: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct GithubConfig {
    pub api_token: String,
    pub sensitive_prs: Vec<u64>,
    pub repo_owner: String,
    pub repo: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub(crate) struct GearbotConfig {
    pub github: GithubConfig,
    pub integrations: IntegrationsConfig,
}
