use std::env;
use std::sync::LazyLock;

pub struct Env {
    pub discord: Discord,
    pub postgres: Postgres,
}

pub struct Postgres {
    pub url: String,
}

pub struct Discord {
    pub token: String,
}

impl Env {
    fn get_env(key: &str) -> String {
        env::var(key).unwrap_or_else(|_| panic!("Environment variable {} not set", key))
    }

    fn new() -> Self {
        dotenv::dotenv().ok();

        Self {
            discord: Discord {
                token: Self::get_env("DISCORD_TOKEN"),
            },
            postgres: Postgres {
                url: Self::get_env("DATABASE_URL"),
            },
        }
    }
}

pub static ENV: LazyLock<Env> = LazyLock::new(Env::new);
