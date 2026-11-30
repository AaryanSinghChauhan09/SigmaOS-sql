// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! sigmaos-sql — SQL query interface CLI for SigmaOS.

use clap::{Parser, Subcommand};
use sigmaos_sql::{Connection, Dialect, SqlEngine};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "sigmaos-sql")]
#[command(about = "SQL query interface for SigmaOS", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a database connection
    Add {
        /// Connection ID
        id: String,
        /// Connection name
        name: String,
        /// Database dialect (postgresql, mysql, sqlite, generic)
        dialect: String,
        /// Host address
        #[arg(long)]
        host: Option<String>,
        /// Port number
        #[arg(long)]
        port: Option<u16>,
        /// Database name
        #[arg(long)]
        database: Option<String>,
        /// Username
        #[arg(long)]
        username: Option<String>,
    },
    /// Remove a connection
    Remove {
        /// Connection ID
        id: String,
    },
    /// List all connections
    ListConnections,
    /// Execute a SQL query
    Execute {
        /// Connection ID
        connection_id: String,
        /// SQL query
        sql: String,
    },
    /// List query history
    History,
    /// List all queries
    ListQueries,
    /// Save state to file
    Save {
        /// Output file path
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// Load state from file
    Load {
        /// Input file path
        #[arg(long)]
        path: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    let mut engine = SqlEngine::new();

    match cli.command {
        Commands::Add {
            id,
            name,
            dialect,
            host,
            port,
            database,
            username,
        } => {
            let dialect = match dialect.to_lowercase().as_str() {
                "postgresql" => Dialect::PostgreSQL,
                "mysql" => Dialect::MySQL,
                "sqlite" => Dialect::SQLite,
                "generic" => Dialect::Generic,
                _ => {
                    eprintln!("Invalid dialect: {dialect}");
                    std::process::exit(1);
                }
            };
            let mut conn = Connection::new(&id, &name, dialect);
            if let Some(h) = host {
                conn.host = h;
            }
            if let Some(p) = port {
                conn.port = p;
            }
            if let Some(d) = database {
                conn.database = d;
            }
            if let Some(u) = username {
                conn.username = u;
            }
            match engine.add_connection(conn) {
                Ok(_) => println!("Connection '{}' added successfully", id),
                Err(e) => {
                    eprintln!("Error adding connection: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Commands::Remove { id } => match engine.remove_connection(&id) {
            Ok(_) => println!("Connection '{}' removed successfully", id),
            Err(e) => {
                eprintln!("Error removing connection: {}", e);
                std::process::exit(1);
            }
        },
        Commands::ListConnections => {
            println!("Connections ({}):", engine.connection_count());
            for conn in engine.list_connections() {
                println!(
                    "  {} ({}) - {} [{}]",
                    conn.id,
                    conn.name,
                    conn.dialect,
                    conn.connection_string()
                );
            }
        }
        Commands::Execute { connection_id, sql } => {
            match engine.execute_query(&connection_id, &sql) {
                Ok(result) => {
                    println!("Columns: {}", result.columns.join(", "));
                    for row in &result.rows {
                        println!("  {}", row.join(" | "));
                    }
                }
                Err(e) => {
                    eprintln!("Error executing query: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Commands::History => {
            println!("Query History ({}):", engine.get_history().len());
            for (i, query) in engine.get_history().iter().enumerate() {
                println!("  {}: {}", i + 1, query);
            }
        }
        Commands::ListQueries => {
            println!("Queries ({}):", engine.query_count());
            for query in engine.list_queries() {
                println!("  {} - {} ({})", query.id, query.status, query.sql);
            }
        }
        Commands::Save { path } => {
            let p = path.unwrap_or_else(|| SqlEngine::state_path());
            match engine.save_to(&p) {
                Ok(_) => println!("State saved to {}", p.display()),
                Err(e) => {
                    eprintln!("Error saving state: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Commands::Load { path } => {
            let p = path.unwrap_or_else(|| SqlEngine::state_path());
            match SqlEngine::load_from(&p) {
                Ok(loaded) => {
                    let _ = loaded; // Load state but don't use in this session
                    println!("State loaded from {}", p.display());
                }
                Err(e) => {
                    eprintln!("Error loading state: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
}
