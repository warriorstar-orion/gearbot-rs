pub(crate) mod commands;

use octocrab::models::{IssueState, pulls::PullRequest};
use poise::serenity_prelude::CreateEmbed;

use crate::shared::{GREEN, PURPLE, RED, YELLOW};

pub(crate) fn pull_request_embed(pull: &PullRequest) -> CreateEmbed {
    let mut embed = CreateEmbed::new()
        .title(format!("PR #{}", pull.number))
        .description(format!(
            "**{}** - {}",
            pull.user
                .clone()
                .map_or("Unknown Author".into(), |u| u.login),
            pull.title.clone().map_or("Unknown Title".into(), |t| t)
        ))
        .field(
            "Opened At:",
            pull.created_at.map_or("Unknown".into(), |d| d.to_string()),
            false,
        )
        .field(
            "Link",
            format!(
                "https://github.com/ParadiseSS13/Paradise/pull/{}",
                pull.number
            ),
            false,
        );

    let mut status = "Unknown".to_string();
    let mut color = YELLOW;
    if let Some(state) = &pull.state {
        match state {
            IssueState::Open => {
                color = GREEN;
            }
            IssueState::Closed => {
                color = RED;
            }
            _ => {}
        }
        status = format!("{:?}", state);
    }

    let label_string = match &pull.labels {
        Some(labels) => labels
            .iter()
            .map(|f| f.name.clone())
            .collect::<Vec<String>>()
            .join(", "),
        None => "*None*".into(),
    };
    embed = embed.field("Labels", label_string, false);

    if let Some(merged) = pull.merged
        && merged
    {
        status = "Merged".to_string();
        color = PURPLE;
        embed = embed.field(
            format!(
                "Merged By: {}",
                pull.merged_by
                    .clone()
                    .map_or("Unknown User".into(), |m| m.login)
            ),
            format!(
                "Merged At: {}",
                pull.merged_at
                    .map_or("Unknown Time".into(), |t| t.to_string())
            ),
            false,
        );
    } else if let Some(closed_at) = pull.closed_at {
        embed = embed.field("Closed At:", closed_at.to_string(), false);
    }

    embed = embed.field("Status", status, false);
    embed = embed.color(color);

    embed
}
