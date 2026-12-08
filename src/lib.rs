// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-sql: SQL query interface and execution engine.
//!
//! SQL query execution with multiple dialect support, connection management,
//! query history, result formatting, and JSON persistence.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Dialect {
    PostgreSQL,
    MySQL,
    SQLite,
    Generic,
}

impl fmt::Display for Dialect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Dialect::PostgreSQL => write!(f, "postgresql"),
            Dialect::MySQL => write!(f, "mysql"),
            Dialect::SQLite => write!(f, "sqlite"),
            Dialect::Generic => write!(f, "generic"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Connection {
    pub id: String,
    pub name: String,
    pub dialect: Dialect,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
}

impl Connection {
    pub fn new(id: impl Into<String>, name: impl Into<String>, dialect: Dialect) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            dialect,
            host: String::new(),
            port: 0,
            database: String::new(),
            username: String::new(),
        }
    }

    pub fn connection_string(&self) -> String {
        match self.dialect {
            Dialect::PostgreSQL => format!(
                "postgresql://{}@{}:{}/{}",
                self.username, self.host, self.port, self.database
            ),
            Dialect::MySQL => format!(
                "mysql://{}@{}:{}/{}",
                self.username, self.host, self.port, self.database
            ),
            Dialect::SQLite => format!("sqlite:{}", self.database),
            Dialect::Generic => format!("{}://{}:{}", self.dialect, self.host, self.port),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum QueryStatus {
    Pending,
    Success,
    Error,
}

impl fmt::Display for QueryStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QueryStatus::Pending => write!(f, "pending"),
            QueryStatus::Success => write!(f, "success"),
            QueryStatus::Error => write!(f, "error"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Query {
    pub id: String,
    pub connection_id: String,
    pub sql: String,
    pub status: QueryStatus,
    pub rows_affected: u64,
    pub execution_time_ms: u64,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlError {
    EmptyQuery,
    EmptyConnectionId,
    ConnectionNotFound(String),
    QueryNotFound(String),
    InvalidSyntax(String),
    ExecutionFailed(String),
}

impl fmt::Display for SqlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyQuery => write!(f, "query must not be empty"),
            Self::EmptyConnectionId => write!(f, "connection ID must not be empty"),
            Self::ConnectionNotFound(id) => write!(f, "connection not found {id}"),
            Self::QueryNotFound(id) => write!(f, "query not found {id}"),
            Self::InvalidSyntax(msg) => write!(f, "invalid SQL syntax: {msg}"),
            Self::ExecutionFailed(msg) => write!(f, "query execution failed: {msg}"),
        }
    }
}

impl std::error::Error for SqlError {}

pub struct SqlEngine {
    connections: BTreeMap<String, Connection>,
    queries: BTreeMap<String, Query>,
    query_history: Vec<String>,
}

impl SqlEngine {
    pub fn new() -> Self {
        Self {
            connections: BTreeMap::new(),
            queries: BTreeMap::new(),
            query_history: Vec::new(),
        }
    }

    pub fn add_connection(&mut self, conn: Connection) -> Result<(), SqlError> {
        if conn.name.trim().is_empty() {
            return Err(SqlError::EmptyConnectionId);
        }
        let id = conn.id.clone();
        self.connections.insert(id, conn);
        Ok(())
    }

    pub fn remove_connection(&mut self, id: &str) -> Result<(), SqlError> {
        if !self.connections.contains_key(id) {
            return Err(SqlError::ConnectionNotFound(id.into()));
        }
        self.connections.remove(id);
        Ok(())
    }

    pub fn get_connection(&self, id: &str) -> Option<&Connection> {
        self.connections.get(id)
    }

    pub fn list_connections(&self) -> impl Iterator<Item = &Connection> {
        self.connections.values()
    }

    pub fn connection_count(&self) -> usize {
        self.connections.len()
    }

    pub fn execute_query(
        &mut self,
        connection_id: &str,
        sql: &str,
    ) -> Result<QueryResult, SqlError> {
        if sql.trim().is_empty() {
            return Err(SqlError::EmptyQuery);
        }
        if !self.connections.contains_key(connection_id) {
            return Err(SqlError::ConnectionNotFound(connection_id.into()));
        }

        // Basic SQL syntax validation
        let sql_upper = sql.to_uppercase();
        if !sql_upper.starts_with("SELECT")
            && !sql_upper.starts_with("INSERT")
            && !sql_upper.starts_with("UPDATE")
            && !sql_upper.starts_with("DELETE")
            && !sql_upper.starts_with("CREATE")
            && !sql_upper.starts_with("DROP")
            && !sql_upper.starts_with("ALTER")
            && !sql_upper.starts_with("SHOW")
            && !sql_upper.starts_with("DESCRIBE")
        {
            return Err(SqlError::InvalidSyntax(
                "query must start with a valid SQL keyword".into(),
            ));
        }

        // Add to history
        self.query_history.push(sql.to_string());
        if self.query_history.len() > 100 {
            self.query_history.remove(0);
        }

        // Mock execution - in real implementation, this would connect to the database
        let query_id = format!("q{}", self.queries.len() + 1);
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let query = Query {
            id: query_id.clone(),
            connection_id: connection_id.to_string(),
            sql: sql.to_string(),
            status: QueryStatus::Success,
            rows_affected: 0,
            execution_time_ms: 1,
            timestamp,
        };
        self.queries.insert(query_id.clone(), query);

        // Return mock result for SELECT queries
        if sql_upper.starts_with("SELECT") {
            Ok(QueryResult {
                columns: vec!["id".into(), "name".into(), "value".into()],
                rows: vec![
                    vec!["1".into(), "example".into(), "100".into()],
                    vec!["2".into(), "test".into(), "200".into()],
                ],
            })
        } else {
            Ok(QueryResult {
                columns: vec!["rows_affected".into()],
                rows: vec![vec!["1".into()]],
            })
        }
    }

    pub fn get_query(&self, id: &str) -> Option<&Query> {
        self.queries.get(id)
    }

    pub fn list_queries(&self) -> impl Iterator<Item = &Query> {
        self.queries.values()
    }

    pub fn query_count(&self) -> usize {
        self.queries.len()
    }

    pub fn get_history(&self) -> &[String] {
        &self.query_history
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_SQL_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/sql.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            connections: BTreeMap<String, Connection>,
            queries: BTreeMap<String, Query>,
            query_history: Vec<String>,
        }
        let d = Disk {
            connections: self.connections.clone(),
            queries: self.queries.clone(),
            query_history: self.query_history.clone(),
        };
        let j = serde_json::to_string_pretty(&d).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // database connection/query state must not be world-readable.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            connections: BTreeMap<String, Connection>,
            queries: BTreeMap<String, Query>,
            query_history: Vec<String>,
        }
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let d: Disk = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self {
            connections: d.connections,
            queries: d.queries,
            query_history: d.query_history,
        })
    }
}

impl Default for SqlEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let engine = SqlEngine::new();
        assert_eq!(engine.connection_count(), 0);
        assert_eq!(engine.query_count(), 0);
    }

    #[test]
    fn test_add_connection() {
        let mut engine = SqlEngine::new();
        let conn = Connection::new("c1", "Test DB", Dialect::PostgreSQL);
        engine.add_connection(conn).unwrap();
        assert_eq!(engine.connection_count(), 1);
    }

    #[test]
    fn test_empty_connection_rejected() {
        let mut engine = SqlEngine::new();
        let conn = Connection::new("c1", "", Dialect::PostgreSQL);
        assert!(engine.add_connection(conn).is_err());
    }

    #[test]
    fn test_execute_select_query() {
        let mut engine = SqlEngine::new();
        let conn = Connection::new("c1", "Test DB", Dialect::PostgreSQL);
        engine.add_connection(conn).unwrap();
        let result = engine.execute_query("c1", "SELECT * FROM test").unwrap();
        assert_eq!(result.columns.len(), 3);
        assert_eq!(result.rows.len(), 2);
    }

    #[test]
    fn test_empty_query_rejected() {
        let mut engine = SqlEngine::new();
        let conn = Connection::new("c1", "Test DB", Dialect::PostgreSQL);
        engine.add_connection(conn).unwrap();
        assert!(engine.execute_query("c1", "").is_err());
    }

    #[test]
    fn test_invalid_connection_rejected() {
        let mut engine = SqlEngine::new();
        assert!(engine.execute_query("invalid", "SELECT 1").is_err());
    }

    #[test]
    fn test_invalid_syntax_rejected() {
        let mut engine = SqlEngine::new();
        let conn = Connection::new("c1", "Test DB", Dialect::PostgreSQL);
        engine.add_connection(conn).unwrap();
        assert!(engine.execute_query("c1", "INVALID QUERY").is_err());
    }

    #[test]
    fn test_query_history() {
        let mut engine = SqlEngine::new();
        let conn = Connection::new("c1", "Test DB", Dialect::PostgreSQL);
        engine.add_connection(conn).unwrap();
        engine.execute_query("c1", "SELECT 1").unwrap();
        engine.execute_query("c1", "SELECT 2").unwrap();
        assert_eq!(engine.get_history().len(), 2);
    }

    #[test]
    fn test_connection_string() {
        let mut conn = Connection::new("c1", "Test DB", Dialect::PostgreSQL);
        conn.host = "localhost".into();
        conn.port = 5432;
        conn.database = "testdb".into();
        conn.username = "user".into();
        let cs = conn.connection_string();
        assert!(cs.contains("postgresql://"));
        assert!(cs.contains("localhost:5432"));
    }

    #[test]
    fn test_persistence() {
        let mut engine = SqlEngine::new();
        let conn = Connection::new("c1", "Test DB", Dialect::PostgreSQL);
        engine.add_connection(conn).unwrap();
        let path = PathBuf::from("/tmp/test-sql.json");
        engine.save_to(&path).unwrap();
        let engine2 = SqlEngine::load_from(&path).unwrap();
        assert_eq!(engine2.connection_count(), 1);
        std::fs::remove_file(path).ok();
    }
}
