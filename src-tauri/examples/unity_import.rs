//! Offline bulk import for a specified catalog. No implicit access to the user's catalog.
#[path = "../src/catalog.rs"]
#[allow(dead_code)]
mod catalog;
#[path = "../src/unity.rs"]
mod unity;
use anyhow::{ensure, Context, Result};
use std::path::PathBuf;

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let home = args
        .next()
        .context("Usage: unity_import CATALOG_DIR PAGE.mhtml ...")?;
    let pages = args.collect::<Vec<_>>();
    ensure!(!pages.is_empty(), "Select one or more My Assets pages.");
    let mut db = catalog::open(&home)?;
    let report = unity::import(&home, &mut db, &pages)?;
    let rows = catalog::records(&db)?;
    println!("{report}");
    let account = rows
        .iter()
        .filter(|v| v["unityAccount"] == true)
        .collect::<Vec<_>>();
    println!("Catalog rows: {}. Unity account products: {}. With dates: {}. With store versions: {}. With labels: {}. With account art on disk: {}. Local paths: {}.",
 rows.len(),account.len(),account.iter().filter(|v|v["purchaseDate"].as_str().is_some_and(|s|!s.is_empty())).count(),
 account.iter().filter(|v|v["storeVersion"].as_str().is_some_and(|s|!s.is_empty())).count(),
 account.iter().filter(|v|v["tags"].as_array().is_some_and(|t|!t.is_empty())).count(),
 account.iter().filter(|v|v["accountCover"].as_str().is_some_and(|s|home.join("covers").join(s).is_file())).count(),
 rows.iter().filter(|v|v["path"].is_string()).count());
    Ok(())
}
