#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod catalog;
mod fab;
mod unity;
use anyhow::{bail, Context, Result};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

fn folder(app: &AppHandle, title: &str) -> Option<PathBuf> {
    app.dialog()
        .file()
        .set_title(title)
        .blocking_pick_folder()?
        .into_path()
        .ok()
}
fn cover_path(home: &Path, file: &str) -> Result<PathBuf> {
    if !file.ends_with(".png")
        || file.len() != 20
        || !file[..file.len() - 4]
            .bytes()
            .all(|b| b.is_ascii_hexdigit())
    {
        bail!("Invalid preview file")
    }
    Ok(home.join("covers").join(file))
}
fn run(app: AppHandle, action: &str, p: Value) -> Result<Value> {
    if action.starts_with("fabLive") {
        return fab::live::run(&app, action, &p);
    }
    let home = app.path().app_local_data_dir()?;
    let mut db = catalog::open(&home)?;
    let id = p["id"].as_str().unwrap_or("");
    let scope = app.asset_protocol_scope();
    let result = match action {
        "load" => {
            let assets = catalog::records(&db)?;
            for a in &assets {
                for k in ["cover", "autoCover"] {
                    if let Some(file) = a[k].as_str() {
                        scope.allow_file(cover_path(&home, file)?)?;
                    }
                }
                if let Some(path) = a["path"]
                    .as_str()
                    .filter(|f| catalog::playable(Path::new(f)))
                {
                    scope.allow_file(path)?;
                }
            }
            let pref: Option<String> = db
                .query_row(
                    "SELECT data FROM preferences WHERE key='collections'",
                    [],
                    |r| r.get(0),
                )
                .optional()?;
            json!({"assets":assets,"roots":catalog::roots(&db)?,"home":home,"collections":pref.map(|s|serde_json::from_str::<Value>(&s)).transpose()?.unwrap_or(json!([]))})
        }
        "fabPreview" => {
            let Some(files) = app
                .dialog()
                .file()
                .set_title("Select saved Fab My Library pages")
                .add_filter("Fab My Library", &["mhtml", "mht"])
                .blocking_pick_files()
            else {
                return Ok(Value::Null);
            };
            let paths = files
                .into_iter()
                .map(|f| f.into_path())
                .collect::<Result<Vec<_>, _>>()?;
            let batch = fab::Batch::read(&paths)?;
            let summary = batch.preview(&db)?;
            *app.state::<fab::Pending>()
                .0
                .lock()
                .map_err(|_| anyhow::anyhow!("Fab import unavailable"))? = Some(batch);
            summary
        }
        "fabImport" | "fabCancel" => {
            let pending = app.state::<fab::Pending>();
            let mut current = pending
                .0
                .lock()
                .map_err(|_| anyhow::anyhow!("Fab import unavailable"))?;
            let token = p["token"].as_u64().context("Missing preview ID")?;
            let Some(batch) = current.as_ref().filter(|batch| batch.token == token) else {
                if action == "fabCancel" {
                    return Ok(Value::Null);
                }
                bail!("Preview expired. Open Fab and try again.")
            };
            let result = if action == "fabImport" {
                let ids: Vec<String> = serde_json::from_value(p["ids"].clone())?;
                batch.import(&home, &mut db, &ids)?
            } else {
                Value::Null
            };
            *current = None;
            result
        }
        "unityPages" => {
            let Some(files) = app
                .dialog()
                .file()
                .set_title("Select saved Unity My Assets pages")
                .add_filter("Unity My Assets", &["mhtml", "mht"])
                .blocking_pick_files()
            else {
                return Ok(Value::Null);
            };
            let paths = files
                .into_iter()
                .map(|f| f.into_path())
                .collect::<Result<Vec<_>, _>>()?;
            unity::import(&home, &mut db, &paths)?
        }
        "folder" | "unity" | "customUnity" => {
            let path = if action == "unity" {
                catalog::default_unity()?
            } else if let Some(path) = folder(&app, "Choose an asset folder") {
                path
            } else {
                return Ok(Value::Null);
            };
            catalog::scan(&home, &path, action != "folder")?
        }
        "refresh" => {
            let mut reports = vec![];
            for (root, unity) in catalog::roots(&db)? {
                reports.push(
                    catalog::scan(&home, Path::new(&root), unity)
                        .unwrap_or_else(|e| json!({"error":e.to_string()})),
                );
            }
            json!(reports)
        }
        "cover" => {
            let Some(f) = app
                .dialog()
                .file()
                .set_title("Choose a cover image")
                .add_filter(
                    "Images",
                    &[
                        "png", "jpg", "jpeg", "webp", "gif", "bmp", "tga", "tif", "tiff",
                    ],
                )
                .blocking_pick_file()
            else {
                return Ok(Value::Null);
            };
            let file = catalog::thumbnail(&home, &f.into_path()?)?;
            scope.allow_file(cover_path(&home, &file)?)?;
            json!(file)
        }
        "save" => {
            catalog::edit(&mut db, id, p["data"].clone())?;
            Value::Null
        }
        "collections" => {
            db.execute(
                "INSERT OR REPLACE INTO preferences VALUES('collections',?1)",
                params![p["data"].to_string()],
            )?;
            Value::Null
        }
        "change_collection" => {
            let next = p["next"].as_str().context("Missing new name")?;
            catalog::change_collection(&mut db, id, next, &p["data"])?;
            Value::Null
        }
        "remove" if id.starts_with("manual:") => {
            db.execute("DELETE FROM records WHERE id=?1", [id])?;
            Value::Null
        }
        "forget" => {
            db.execute("DELETE FROM roots WHERE path=?1", [id])?;
            Value::Null
        }
        "show" => {
            let path: String = db.query_row(
                "SELECT json_extract(data,'$.path') FROM records WHERE root IS NOT NULL AND (id=?1 OR 'unity:'||json_extract(data,'$.productId')=?1) ORDER BY missing,id LIMIT 1",
                [id],
                |r| r.get(0),
            )?;
            if !Path::new(&path).exists() {
                bail!("The file is unavailable. Check the drive or refresh your sources.")
            }
            app.opener().reveal_item_in_dir(path.replace('/', "\\"))?;
            Value::Null
        }
        "fabProduct" => {
            fab::live::open_product(&app, id)?;
            Value::Null
        }
        "url" => {
            let url = tauri::Url::parse(p["url"].as_str().context("No link")?)?;
            if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
                bail!("Use an HTTP or HTTPS link")
            }
            app.opener().open_url(url.as_str(), None::<&str>)?;
            Value::Null
        }
        "backup" => {
            let Some(dir) = folder(&app, "Choose where to create your library backup") else {
                return Ok(Value::Null);
            };
            let dest = dir.join(format!("Asset Library Backup {}", catalog::now()));
            fs::create_dir(&dest)?;
            db.backup("main", dest.join("library.sqlite3"), None)?;
            let out = dest.join("covers");
            fs::create_dir(&out)?;
            for f in fs::read_dir(home.join("covers"))? {
                let f = f?;
                if f.file_type()?.is_file() {
                    fs::copy(f.path(), out.join(f.file_name()))?;
                }
            }
            fs::write(
                dest.join("assets.json"),
                serde_json::to_vec_pretty(&catalog::records(&db)?)?,
            )?;
            json!(dest)
        }
        _ => bail!("Unsupported library action"),
    };
    Ok(result)
}

#[tauri::command]
async fn library(
    window: tauri::WebviewWindow,
    app: AppHandle,
    action: String,
    p: Value,
) -> Result<Value, String> {
    if window.label() != "main" {
        return Err("Only the library window can use these commands.".into());
    }
    tauri::async_runtime::spawn_blocking(move || run(app, &action, p).map_err(|e| format!("{e:#}")))
        .await
        .map_err(|e| e.to_string())?
}
fn main() {
    tauri::Builder::default()
        .manage(fab::Pending::default())
        .manage(fab::live::State::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![library])
        .run(tauri::generate_context!())
        .expect("Unable to run Complete Asset Library");
}
