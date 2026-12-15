//! Inspect only local snapshots. No catalog, thumbnail files or account access required.
#[path = "../src/catalog.rs"]
#[allow(dead_code)]
mod catalog;
#[path = "../src/fab.rs"]
#[allow(dead_code)]
mod fab;
use anyhow::Result;
use rusqlite::Connection;
use std::path::PathBuf;

fn main() -> Result<()> {
    let paths: Vec<_> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let batch = fab::Batch::read(&paths)?;
    let db = Connection::open_in_memory()?;
    db.execute("CREATE TABLE records(id TEXT PRIMARY KEY)", [])?;
    let summary = batch.preview(&db)?;
    let items = summary["items"].as_array().unwrap();
    println!(
        "{} files, {} products, {} with seller, {} repeated links, {} unreadable links",
        summary["pages"],
        items.len(),
        items.iter().filter(|v| v["publisher"] != "").count(),
        summary["duplicates"],
        summary["skipped"]
    );
    Ok(())
}
