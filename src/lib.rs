#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MongoError {
    #[error("host cannot be empty")]
    EmptyHost,
    #[error("invalid port {0}: must be between 1 and 65535")]
    InvalidPort(u16),
    #[error("invalid auth mechanism '{0}'")]
    InvalidAuthMechanism(String),
    #[error("credentials must come from env vars, not be hardcoded")]
    HardcodedCredentials,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthMechanism {
    ScramSha256,
    ScramSha1,
    None,
}

impl AuthMechanism {
    pub fn from_str(s: &str) -> Result<Self, MongoError> {
        match s {
            "SCRAM-SHA-256" => Ok(Self::ScramSha256),
            "SCRAM-SHA-1" => Ok(Self::ScramSha1),
            "NONE" | "" => Ok(Self::None),
            other => Err(MongoError::InvalidAuthMechanism(other.to_string())),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::ScramSha256 => "SCRAM-SHA-256",
            Self::ScramSha1 => "SCRAM-SHA-1",
            Self::None => "",
        }
    }
}

/// MongoDB connection URI builder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MongoConfig {
    pub hosts: Vec<(String, u16)>,
    pub database: Option<String>,
    pub auth_mechanism: AuthMechanism,
    pub replica_set: Option<String>,
    pub tls_enabled: bool,
}

impl MongoConfig {
    pub fn new(host: impl Into<String>, port: u16) -> Result<Self, MongoError> {
        let host = host.into();
        if host.trim().is_empty() {
            return Err(MongoError::EmptyHost);
        }
        if port == 0 {
            return Err(MongoError::InvalidPort(port));
        }
        Ok(Self {
            hosts: vec![(host, port)],
            database: None,
            auth_mechanism: AuthMechanism::ScramSha256,
            replica_set: None,
            tls_enabled: false,
        })
    }

    pub fn add_host(&mut self, host: impl Into<String>, port: u16) -> Result<(), MongoError> {
        let host = host.into();
        if host.trim().is_empty() {
            return Err(MongoError::EmptyHost);
        }
        if port == 0 {
            return Err(MongoError::InvalidPort(port));
        }
        self.hosts.push((host, port));
        Ok(())
    }

    /// Builds a MongoDB URI (credentials from env vars MONGO_USER / MONGO_PASSWORD).
    pub fn to_uri(&self) -> String {
        let user = std::env::var("MONGO_USER").unwrap_or_default();
        let pass = std::env::var("MONGO_PASSWORD").unwrap_or_default();

        let creds = if !user.is_empty() {
            format!("{}:{}@", user, pass)
        } else {
            String::new()
        };

        let host_list: Vec<String> = self.hosts.iter()
            .map(|(h, p)| format!("{}:{}", h, p))
            .collect();

        let db = self.database.as_deref().unwrap_or("");
        let mut params = Vec::new();

        if let Some(rs) = &self.replica_set {
            params.push(format!("replicaSet={}", rs));
        }
        if self.tls_enabled {
            params.push("tls=true".to_string());
        }
        let auth_str = self.auth_mechanism.as_str();
        if !auth_str.is_empty() {
            params.push(format!("authMechanism={}", auth_str));
        }

        let query = if params.is_empty() { String::new() } else { format!("?{}", params.join("&")) };
        format!("mongodb://{}{}{}{}",creds, host_list.join(","), if db.is_empty() { "".to_string() } else { format!("/{}", db) }, query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_uri_format_aaa() {
        // Arrange
        let cfg = MongoConfig::new("mongo.sigmaos.internal", 27017).unwrap();

        // Act
        let uri = cfg.to_uri();

        // Assert
        assert!(uri.starts_with("mongodb://"));
        assert!(uri.contains("mongo.sigmaos.internal:27017"));
        assert!(uri.contains("authMechanism=SCRAM-SHA-256"));
    }

    #[test]
    fn test_empty_host_rejected_aaa() {
        // Arrange / Act
        let result = MongoConfig::new("", 27017);

        // Assert
        assert_eq!(result, Err(MongoError::EmptyHost));
    }

    #[test]
    fn test_replica_set_in_uri_aaa() {
        // Arrange
        let mut cfg = MongoConfig::new("node1.internal", 27017).unwrap();
        cfg.add_host("node2.internal", 27017).unwrap();
        cfg.replica_set = Some("rs0".to_string());

        // Act
        let uri = cfg.to_uri();

        // Assert
        assert!(uri.contains("node1.internal:27017,node2.internal:27017"));
        assert!(uri.contains("replicaSet=rs0"));
    }
}
