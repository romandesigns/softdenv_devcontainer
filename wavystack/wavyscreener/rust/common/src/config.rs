use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub kafka: KafkaConfig,
    pub clickhouse: ClickHouseConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub api: ApiConfig,
    pub alpaca: AlpacaConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct KafkaConfig {
    pub brokers: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ClickHouseConfig {
    pub url: String,
    pub db: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RedisConfig {
    pub url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ApiConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AlpacaConfig {
    pub api_key: String,
    pub api_secret: String,
    pub data_ws_url: String,
}

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();

        let env = std::env::var;

        Ok(Self {
            kafka: KafkaConfig {
                brokers: env("KAFKA_BROKERS").unwrap_or_else(|_| "localhost:19092".into()),
            },
            clickhouse: ClickHouseConfig {
                url: env("CLICKHOUSE_URL").unwrap_or_else(|_| "http://localhost:8123".into()),
                db: env("CLICKHOUSE_DB").unwrap_or_else(|_| "wavyscreener".into()),
            },
            database: DatabaseConfig {
                url: env("DATABASE_URL").unwrap_or_else(|_| "postgres://wavyscreener:wavyscreener@localhost:5432/wavyscreener".into()),
            },
            redis: RedisConfig {
                url: env("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".into()),
            },
            api: ApiConfig {
                host: env("API_HOST").unwrap_or_else(|_| "0.0.0.0".into()),
                port: env("API_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(3001),
            },
            alpaca: AlpacaConfig {
                api_key: env("ALPACA_API_KEY")?,
                api_secret: env("ALPACA_API_SECRET")?,
                data_ws_url: env("ALPACA_DATA_WS_URL").unwrap_or_else(|_| "wss://stream.data.alpaca.markets/v2/iex".into()),
            },
        })
    }
}
