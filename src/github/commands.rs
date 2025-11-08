use octocrab::Octocrab;
use poise::CreateReply;
use poise::serenity_prelude::CreateEmbed;

use crate::github::pull_request_embed;
use crate::shared::{Context, Error, RED};

/// Returns information about the specified PR.
#[poise::command(slash_command, prefix_command)]
pub(crate) async fn pr(
    ctx: Context<'_>,
    #[description = "PR number"] pr: String,
) -> Result<(), Error> {
    let config = &ctx.data().config;

    // TODO(wso): make a consistent embed style for errors
    let pr_num = pr
        .trim()
        .replace("#", "")
        .parse::<u64>()
        .expect("could not parse PR number");

    if config.github.sensitive_prs.contains(&pr_num) {
        let embed = CreateEmbed::new()
            .title("Error")
            .description("Gearbot does not show this PR. Please do not link to it.")
            .color(RED);
        ctx.send(CreateReply::default().embed(embed)).await?;
        return Ok(());
    }

    // TODO(wso): handle failures
    let octocrab = Octocrab::builder()
        .user_access_token(config.github.api_token.clone())
        .build()
        .unwrap();

    let pulls = octocrab.pulls(&config.github.repo_owner, &config.github.repo);
    let request = pulls.get(pr_num).await;
    match request {
        Ok(pull) => {
            let embed = pull_request_embed(&pull);
            ctx.send(CreateReply::default().embed(embed)).await?;
        }
        Err(e) => match e {
            octocrab::Error::GitHub { source, .. } => {
                if source.status_code == 404 {
                    ctx.say("could not find PR".to_string()).await?;
                }
            }
            _ => {
                ctx.say("unexpected error retrieving PR".to_string())
                    .await?;
            }
        },
    }

    Ok(())
}
