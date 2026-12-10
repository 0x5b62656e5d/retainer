# Retainer

A Discord bot written in Rust that deletes messages older than the configured amount of days (no older than 14 days).

## Commands

```
/channel add <channel> [days]
Adds a channel for the bot to listen to

/channel remove <channel>
Removes a channel for the bot to listen to

/channel time get <channel>
Gets the message retention duration for the desired channel

/channel time set <channel> <days>
Sets the current configured message retention duration

/channel list
Gets all the channels the bot is currently listening to

/ping
Pong!
```

## Self-host

### Requirements

Cloud hosting:

- Docker

Local development:

- cargo
- postgres

### Environment variables

Docker hosting:

```env
DISCORD_TOKEN=""
DATABASE_URL=""
EXPIRY_DAYS=""
```
