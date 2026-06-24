use anyhow::Result;
use clickhouse::Client;

pub fn create_client(url: &str, db: &str) -> Result<Client> {
    let client = Client::default()
        .with_url(url)
        .with_database(db);
    Ok(client)
}
