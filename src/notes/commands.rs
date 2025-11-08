use phf::phf_set;
use phf::Set as phfSet;

use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};

use crate::shared::{Context, Error};

use crate::notes::model::gearbot_note;
use crate::notes::model::gearbot_note::Entity as GearbotNote;

const SUBCOMMAND_NAMES: phfSet<&'static str> = phf_set! {
    "add",
    "list",
    "del",
    "help",
};


#[poise::command(prefix_command, rename = "📝")]
pub(crate) async fn note_command(ctx: Context<'_>, #[rest] data: String) -> Result<(), Error> {
    let (command, rest) = data
        .trim_ascii()
        .split_once(" ")
        .unwrap_or((data.as_str(), ""));
    if command.is_empty() && rest.is_empty() {
        ctx.say("No command found").await?;
        return Ok(());
    }

    let db = &ctx.data().geardb;

    if command.eq("add") {
        let (name, note) = rest.trim_ascii().split_once(" ").unwrap_or(("", ""));
        if name.is_empty() && note.is_empty() {
            ctx.say("Found no command name to add").await?;
            return Ok(());
        }
        if SUBCOMMAND_NAMES.contains(name) {
            ctx.say(format!("Cannot make a note with the name `{name}`.")).await?;
            return Ok(());
        }

        let author_id = ctx.author().id;
        let note = gearbot_note::ActiveModel {
            name: Set(name.into()),
            author_discord_id: Set(author_id.get()),
            desc: Set("".into()),
            content: Set(note.into()),
            ..Default::default()
        };

        gearbot_note::Entity::insert(note).exec(db).await?;
        ctx.say(format!("Note `{name}` added")).await?;
        return Ok(());
    }

    let model = GearbotNote::find()
        .filter(gearbot_note::Column::Name.eq(command))
        .order_by_desc(gearbot_note::Column::AdditionDate)
        .one(db)
        .await?;

    if let Some(note) = model {
        ctx.say(note.content).await?;
    } else {
        ctx.say(format!("Note `{command}` not found")).await?;
    }

    Ok(())
}
