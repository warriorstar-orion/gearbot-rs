mod config;
mod dm_eval;
mod github;
mod notes;
mod shared;

use std::fmt::Debug;

use clap::Parser;
use clap::arg;
use poise::FrameworkOptions;
use poise::PrefixFrameworkOptions;
use poise::builtins::register_globally;
use poise::serenity_prelude as serenity;
use poise::serenity_prelude::GatewayIntents;

use sea_orm::ConnectOptions;
use sea_orm::Database;
use slog::info;
use sloggers::Build;
use sloggers::terminal::Destination;
use sloggers::terminal::TerminalLoggerBuilder;
use sloggers::types::Severity;
use thiserror::Error;

use crate::config::GearbotConfig;
use crate::dm_eval::DmExecuteStatus;
use crate::github::commands::pr;
use crate::notes::commands::note_command;
use crate::notes::model::gearbot_note;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long)]
    settings: String,
    #[arg(long, required = false, num_args = 0, action)]
    create_tables: bool,
}

#[derive(Error, Debug)]
enum GearbotError {
    #[error(transparent)]
    Logger(#[from] sloggers::Error),
    #[error(transparent)]
    Db(#[from] sea_orm::DbErr),
}

#[tokio::main]
async fn main() -> Result<(), GearbotError> {
    let mut builder = TerminalLoggerBuilder::new();
    builder.level(Severity::Debug);
    builder.destination(Destination::Stderr);
    let logger = builder.build()?;

    let args = Args::parse();
    let settings = std::fs::read_to_string(args.settings).expect("could not read settings file");
    let config: GearbotConfig = toml::from_str(&settings).expect("could not parse settings");

    let intents = GatewayIntents::non_privileged() | GatewayIntents::MESSAGE_CONTENT;
    let builder = serenity::ClientBuilder::new(&config.integrations.discord_api_key, intents);

    let opt = ConnectOptions::new(&config.integrations.gearbot_connection_string);
    let db = Database::connect(opt).await?;

    if args.create_tables {
        info!(logger, "creating tables");
        db.get_schema_builder()
            .register(gearbot_note::Entity)
            .apply(&db)
            .await?;
    }

    let framework = poise::Framework::builder()
        .options(FrameworkOptions {
            prefix_options: PrefixFrameworkOptions {
                prefix: Some("⚙️".into()),
                ..Default::default()
            },
            commands: vec![pr(), note_command()],
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                register_globally(ctx, &framework.options().commands).await?;
                Ok(shared::Data {
                    geardb: db.to_owned(),
                    config,
                    dm_status: DmExecuteStatus::None,
                })
            })
        })
        .build();

    let mut client = builder.framework(framework).await.unwrap();
    client.start().await.unwrap();

    Ok(())
}
