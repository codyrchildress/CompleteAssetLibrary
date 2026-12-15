//! Inspect inferred types on a read-only database. Detailed results stay local.
#[path = "../src/catalog.rs"]
#[allow(dead_code)]
mod catalog;
use anyhow::{Context, Result};
use rusqlite::{Connection, OpenFlags};
use std::{collections::BTreeMap, path::PathBuf};
fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let file = PathBuf::from(args.next().context("Expected a path to library.sqlite3")?);
    let db = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let assets = catalog::records(&db)?;
    let mut counts = BTreeMap::new();
    for a in &assets {
        *counts
            .entry(a["kind"].as_str().unwrap_or("Unknown"))
            .or_insert(0) += 1;
    }
    println!("{} assets: {counts:?}", assets.len());
    if let Some(name) = args.next() {
        let mut out = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(name)?;
        serde_json::to_writer(&mut out, &assets)?;
    }
    Ok(())
}
