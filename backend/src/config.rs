// src/config.rs

use std::{env, net::IpAddr};

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub host: IpAddr,
    pub port: u16,
}

impl Config {
    /// Loads configuration from environment variables.
    ///
    /// Expected:
    /// - DATABASE_URL (required)
    /// - HOST (optional, default 127.0.0.1)
    /// - PORT (optional, default 8080)
    pub fn from_env() -> Result<Self> {
        // Loads .env if present
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL").context("DATABASE_URL is required")?;

        let host = env::var("HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string())
            .parse::<IpAddr>()
            .context("HOST must be a valid IP address")?;

        let port = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .context("PORT must be a valid u16")?;

        Ok(Self {
            database_url,
            host,
            port,
        })
    }

    pub fn addr(&self) -> (IpAddr, u16) {
        (self.host, self.port)
    }
}
