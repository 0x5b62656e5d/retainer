use crate::{Context, Error};
use entity::channels;
use poise::serenity_prelude as serenity;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, DbErr, EntityTrait};
use serenity::ChannelId;

#[poise::command(
    slash_command,
    prefix_command,
    subcommands("add", "time", "remove", "list"),
    description_localized("en-US", "Manage the channels the bot listens to")
)]
pub async fn channel(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

#[poise::command(
    slash_command,
    prefix_command,
    description_localized("en-US", "Adds a channel for the bot to listen to")
)]
pub async fn add(
    ctx: Context<'_>,
    #[description = "Channel to listen to (defaults to current channel)"] channel: Option<
        ChannelId,
    >,
    #[description = "Retention time in days (defaults to 7)"] days: Option<i8>,
) -> Result<(), Error> {
    let days: i8 = days.unwrap_or(7);

    if days < 1 || days > 14 {
        let response = format!("Retention time must be bewteen 1 and 14 days (inclusive).");
        ctx.send(
            poise::CreateReply::default()
                .content(response)
                .ephemeral(true),
        )
        .await?;

        return Ok(());
    }

    let channel: ChannelId = match channel {
        Some(c) => c,
        None => ctx.channel_id(),
    };

    let new_channel: channels::ActiveModel = channels::ActiveModel {
        channel_id: Set(channel.to_string()),
        retention_days: Set(days as i32),
    };

    new_channel
        .insert(&ctx.data().postgres.connection())
        .await?;

    let channel_name = channel
        .name(ctx.http())
        .await
        .unwrap_or_else(|_| channel.to_string());

    let response = format!("Channel {} has been added.", channel_name);
    ctx.send(
        poise::CreateReply::default()
            .content(response)
            .ephemeral(true),
    )
    .await?;
    Ok(())
}

#[poise::command(
    slash_command,
    prefix_command,
    description_localized("en-US", "Removes a channel from the bot's listening list")
)]
pub async fn remove(
    ctx: Context<'_>,
    #[description = "Channel to remove"] channel: Option<ChannelId>,
) -> Result<(), Error> {
    let channel: ChannelId = match channel {
        Some(c) => c,
        None => ctx.channel_id(),
    };

    let id: Result<Option<channels::Model>, DbErr> =
        channels::Entity::find_by_id(channel.to_string())
            .one(&ctx.data().postgres.connection())
            .await;

    match id {
        Ok(Some(channel_model)) => {
            channels::Entity::delete_by_id(channel_model.channel_id)
                .exec(&ctx.data().postgres.connection())
                .await?;

            let channel_name = channel
                .name(ctx.http())
                .await
                .unwrap_or_else(|_| channel.to_string());

            let response = format!("Channel {} has been removed.", channel_name);
            ctx.send(
                poise::CreateReply::default()
                    .content(response)
                    .ephemeral(true),
            )
            .await?;

            return Ok(());
        }
        Ok(None) => {
            let response = format!("Channel not found.");
            ctx.send(
                poise::CreateReply::default()
                    .content(response)
                    .ephemeral(true),
            )
            .await?;

            return Ok(());
        }
        Err(e) => {
            let response = format!("Failed to remove channel.");
            ctx.send(
                poise::CreateReply::default()
                    .content(response)
                    .ephemeral(true),
            )
            .await?;

            log::error!("Error removing channel: {:?}", e);

            return Err(Box::new(e));
        }
    }
}

#[poise::command(
    slash_command,
    prefix_command,
    description_localized("en-US", "Lists all channels the bot is listening to")
)]
pub async fn list(ctx: Context<'_>) -> Result<(), Error> {
    let channels_list: Vec<channels::Model> = channels::Entity::find()
        .all(&ctx.data().postgres.connection())
        .await?;

    if channels_list.is_empty() {
        ctx.send(
            poise::CreateReply::default()
                .content("No channels are currently being listened to.")
                .ephemeral(true),
        )
        .await?;
        return Ok(());
    }

    let mut names: Vec<String> = Vec::new();

    for channels in channels_list {
        names.push(format!(
            "<#{}> - {} days",
            channels.channel_id, channels.retention_days
        ));
    }

    let response = format!("- {}", names.join("\n- "));

    ctx.send(
        poise::CreateReply::default()
            .content(response)
            .ephemeral(true),
    )
    .await?;

    Ok(())
}

#[poise::command(
    slash_command,
    prefix_command,
    subcommands("get", "set"),
    description_localized("en-US", "Manage the channels the bot listens to")
)]
pub async fn time(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

#[poise::command(
    slash_command,
    prefix_command,
    description_localized("en-US", "Gets the retention time for the desired channel")
)]
pub async fn get(
    ctx: Context<'_>,
    #[description = "Channel to listen to (defaults to current channel)"] channel: Option<
        ChannelId,
    >,
) -> Result<(), Error> {
    let channel: ChannelId = match channel {
        Some(c) => c,
        None => ctx.channel_id(),
    };

    let db_channel: Result<Option<channels::Model>, DbErr> =
        channels::Entity::find_by_id(channel.get().to_string())
            .one(&ctx.data().postgres.connection())
            .await;

    if let Err(e) = db_channel {
        log::error!("Error getting retention time: {:?}", e);
        return Err(Box::new(e));
    }

    let db_channel: Option<channels::Model> = db_channel.unwrap();

    if let None = db_channel {
        ctx.send(
            poise::CreateReply::default()
                .content(format!("Channel <#{}> is not being listened to.", channel))
                .ephemeral(true),
        )
        .await?;

        return Ok(());
    }

    let db_channel: channels::Model = db_channel.unwrap();

    let response: String = format!(
        "Retention time: {} days for channel {}.",
        db_channel.retention_days,
        channel
            .name(ctx.http())
            .await
            .unwrap_or_else(|_| channel.to_string())
    );

    ctx.send(
        poise::CreateReply::default()
            .content(response)
            .ephemeral(true),
    )
    .await?;
    Ok(())
}

#[poise::command(
    slash_command,
    prefix_command,
    description_localized("en-US", "Sets the retention time for the desired channel")
)]
pub async fn set(
    ctx: Context<'_>,
    #[description = "Channel to listen to (defaults to current channel)"] channel: Option<
        ChannelId,
    >,
    #[description = "Time in days (defaults to 7)"] days: Option<i8>,
) -> Result<(), Error> {
    let days: i8 = days.unwrap_or(7);

    if days < 1 || days > 14 {
        let response = format!("Retention time must be bewteen 1 and 14 days (inclusive).");
        ctx.send(
            poise::CreateReply::default()
                .content(response)
                .ephemeral(true),
        )
        .await?;

        return Ok(());
    }

    let channel: ChannelId = match channel {
        Some(c) => c,
        None => ctx.channel_id(),
    };

    let db_channel: Result<Option<channels::Model>, DbErr> =
        channels::Entity::find_by_id(channel.get().to_string())
            .one(&ctx.data().postgres.connection())
            .await;

    if let Err(e) = db_channel {
        log::error!("Error getting retention time: {:?}", e);
        return Err(Box::new(e));
    }

    let db_channel: Option<channels::Model> = db_channel.unwrap();

    if let None = db_channel {
        ctx.send(
            poise::CreateReply::default()
                .content(format!("Channel <#{}> is not being listened to.", channel))
                .ephemeral(true),
        )
        .await?;

        return Ok(());
    }

    let db_channel: channels::Model = db_channel.unwrap();

    let mut active_channel: channels::ActiveModel = db_channel.into();

    active_channel.retention_days = Set(days as i32);

    active_channel
        .update(&ctx.data().postgres.connection())
        .await?;

    let response = format!(
        "Retention time set to {} for channel {}.",
        days,
        channel
            .name(ctx.http())
            .await
            .unwrap_or_else(|_| channel.to_string())
    );
    ctx.send(
        poise::CreateReply::default()
            .content(response)
            .ephemeral(true),
    )
    .await?;
    Ok(())
}
