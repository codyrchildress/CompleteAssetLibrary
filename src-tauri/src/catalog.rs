#[path = "catalog/classify.rs"]
pub(crate) mod classify;
use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufReader, Read},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use walkdir::WalkDir;

pub fn open(home: &Path) -> Result<Connection> {
    fs::create_dir_all(home.join("covers"))?;
    let db = Connection::open(home.join("library.sqlite3"))?;
    db.busy_timeout(std::time::Duration::from_secs(10))?;
    db.execute_batch("PRAGMA foreign_keys=ON;
 CREATE TABLE IF NOT EXISTS roots(path TEXT PRIMARY KEY, unity INTEGER NOT NULL);
 CREATE TABLE IF NOT EXISTS records(id TEXT PRIMARY KEY, root TEXT REFERENCES roots(path) ON DELETE CASCADE, data TEXT NOT NULL, missing INTEGER NOT NULL DEFAULT 0);
 CREATE INDEX IF NOT EXISTS by_root ON records(root);
 CREATE INDEX IF NOT EXISTS by_unity_product ON records(json_extract(data,'$.productId')) WHERE root IS NOT NULL;
 CREATE TABLE IF NOT EXISTS edits(id TEXT PRIMARY KEY REFERENCES records(id) ON DELETE CASCADE, data TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS preferences(key TEXT PRIMARY KEY, data TEXT NOT NULL);")?;
    Ok(db)
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
pub fn default_unity() -> Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("APPDATA").context("Windows roaming folder unavailable")?)
            .join("Unity/Asset Store-5.x"),
    )
}
fn unity_images() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Unity/Asset Store/Cache/Images"))
}

pub fn records(db: &Connection) -> Result<Vec<Value>> {
    let mut stmt = db.prepare(
        "SELECT r.id,r.data,e.data,r.missing,local.data,local.missing
 FROM records r LEFT JOIN edits e ON r.id=e.id
 LEFT JOIN records local ON local.id=CASE WHEN r.id LIKE 'unity:%' THEN (
 SELECT id FROM records WHERE root IS NOT NULL AND json_extract(data,'$.productId')=json_extract(r.data,'$.productId') ORDER BY missing,id LIMIT 1) END
 WHERE r.root IS NULL OR NOT EXISTS (SELECT 1 FROM records a WHERE a.id='unity:'||json_extract(r.data,'$.productId'))",
    )?;
    let mut out = vec![];
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let mut v: Value = serde_json::from_str(&row.get::<_, String>(1)?)?;
        if let Some(data) = row.get::<_, Option<String>>(4)? {
            let local: Value = serde_json::from_str(&data)?;
            for field in [
                "path",
                "bytes",
                "format",
                "engine",
                "version",
                "category",
                "kind",
                "autoCover",
            ] {
                if !local[field].is_null() {
                    v[field] = local[field].clone()
                }
            }
            if let Some(tags) = v["tags"].as_array_mut() {
                for tag in local["tags"].as_array().into_iter().flatten() {
                    if !tags.contains(tag) {
                        tags.push(tag.clone())
                    }
                }
            }
        }
        if v["autoCover"].is_null() && v["accountCover"].is_string() {
            v["autoCover"] = v["accountCover"].clone();
        }
        classify::enrich(&mut v);
        if let Some(s) = row.get::<_, Option<String>>(2)? {
            let e: Value = serde_json::from_str(&s)?;
            if e["kind"].is_string() {
                v["typeBasis"] = json!("Manual");
            }
            if e["tags"].is_array() {
                v["suggestedTags"] = json!([]);
            }
            for k in [
                "name",
                "source",
                "kind",
                "tags",
                "star",
                "collections",
                "notes",
                "url",
                "license",
                "cover",
                "publisher",
                "engine",
            ] {
                if let Some(value) = e.get(k) {
                    v[k] = value.clone();
                }
            }
        }
        v["id"] = json!(row.get::<_, String>(0)?);
        v["missing"] = json!(row
            .get::<_, Option<bool>>(5)?
            .unwrap_or(row.get::<_, bool>(3)?));
        out.push(v);
    }
    Ok(out)
}
pub fn roots(db: &Connection) -> Result<Vec<(String, bool)>> {
    let mut stmt = db.prepare("SELECT path,unity FROM roots ORDER BY path")?;
    let r = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(r)
}
pub fn edit(db: &mut Connection, id: &str, data: Value) -> Result<()> {
    let tx = db.transaction()?;
    if id.starts_with("manual:") {
        tx.execute(
            "INSERT OR IGNORE INTO records(id,data) VALUES(?1,?2)",
            params![id, json!({"added":now(),"manual":true}).to_string()],
        )?;
    }
    tx.execute(
        "INSERT INTO edits VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET data=json_patch(edits.data, excluded.data)",
        params![id, data.to_string()],
    )?;
    tx.commit()?;
    Ok(())
}

fn kind(ext: &str) -> Option<&'static str> {
    Some(match ext {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "tga" | "tif" | "tiff" | "dds"
        | "exr" | "hdr" | "psd" | "svg" | "aseprite" | "kra" => "Image",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aif" | "aiff" | "opus" => "Audio",
        "mp4" | "webm" | "mov" | "mkv" | "avi" => "Video",
        "blend" | "glb" | "gltf" | "fbx" | "obj" | "dae" | "3ds" | "ma" | "mb" | "stl" | "usd"
        | "usdz" | "usda" | "usdc" | "max" | "zpr" => "3D Model",
        "uasset" | "unitypackage" | "zip" | "rar" | "7z" | "unity" | "prefab" | "umap" | "pak"
        | "uproject" => "Package",
        "mat" | "sbsar" | "sbs" | "mtl" => "Material",
        "ttf" | "otf" | "woff" | "woff2" => "Font",
        "anim" | "bvh" => "Animation",
        "shader" | "hlsl" | "glsl" | "vfx" => "VFX",
        _ => return None,
    })
}
pub fn playable(p: &Path) -> bool {
    matches!(
        p.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str(),
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "opus" | "mp4" | "webm" | "mov"
    )
}
fn unity_kind(category: &str) -> &'static str {
    let s = category.to_lowercase();
    if s.contains("environment") {
        "Environment"
    } else if s.contains("character") {
        "Character"
    } else if s.starts_with("audio") {
        "Audio"
    } else if s.contains("animation") {
        "Animation"
    } else if s.contains("texture") || s.contains("material") {
        "Material"
    } else if s.contains("vfx") || s.contains("particle") {
        "VFX"
    } else if s.starts_with("3d") {
        "3D Model"
    } else if s.starts_with("2d") {
        "Image"
    } else if s.contains("tool") || s.contains("scripting") || s.contains("editor") {
        "Tool"
    } else {
        "Package"
    }
}
// Unity embeds product JSON in an A$ subfield of the gzip extra header.
fn unity_header(mut f: impl Read) -> Option<Value> {
    let mut head = [0; 12];
    f.read_exact(&mut head).ok()?;
    if head[..3] != [31, 139, 8] || head[3] & 4 == 0 {
        return None;
    }
    let mut buf = vec![0; u16::from_le_bytes([head[10], head[11]]) as usize];
    f.read_exact(&mut buf).ok()?;
    let mut rest = &buf[..];
    while rest.len() >= 4 {
        let n = u16::from_le_bytes([rest[2], rest[3]]) as usize;
        if &rest[..2] == b"A$" {
            return serde_json::from_slice(rest.get(4..4 + n)?).ok();
        }
        rest = rest.get(4 + n..)?;
    }
    None
}
fn image_for_product(dir: &Path, id: &str) -> Option<PathBuf> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    fs::read_dir(dir.join(id))
        .ok()?
        .flatten()
        .filter(|f| f.file_type().is_ok_and(|k| k.is_file()))
        .max_by_key(|f| f.metadata().map(|m| m.len()).unwrap_or_default())
        .map(|f| f.path())
}

// Decode only embedded image bytes, with the same limits for both stores.
pub fn store_cover(home: &Path, bytes: &[u8]) -> Result<String> {
    anyhow::ensure!(bytes.len() <= 8 * 1024 * 1024, "Cover too large");
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    let file = format!("{:016x}.png", h.finish());
    let dest = home.join("covers").join(&file);
    if !dest.exists() {
        let mut reader =
            image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
        let mut limit = image::Limits::default();
        limit.max_image_width = Some(4096);
        limit.max_image_height = Some(4096);
        limit.max_alloc = Some(64 * 1024 * 1024);
        reader.limits(limit);
        let img = reader.decode()?;
        if img.width().max(img.height()) > 800 {
            img.thumbnail(800, 800).save(dest)?
        } else {
            img.save(dest)?
        }
    }
    Ok(file)
}

pub fn thumbnail(home: &Path, p: &Path) -> Result<String> {
    let m = fs::metadata(p)?;
    if m.len() > 80 * 1024 * 1024 {
        bail!("Image larger than 80 MB")
    }
    let mut hash = DefaultHasher::new();
    (p, m.len(), m.modified()?).hash(&mut hash);
    let file = format!("{:016x}.png", hash.finish());
    let dest = home.join("covers").join(&file);
    if !dest.is_file() {
        let mut reader = image::ImageReader::open(p)?.with_guessed_format()?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(16384);
        limits.max_image_height = Some(16384);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        let image = reader.decode()?;
        let scaled = if image.width() > 800 || image.height() > 800 {
            image.thumbnail(800, 800)
        } else {
            image
        };
        scaled.save(&dest)?;
    }
    Ok(file)
}
fn describe(p: &Path, ext: &str, base: &str, home: &Path, images: Option<&Path>) -> Result<Value> {
    let info = fs::metadata(p)?;
    let name = p.file_stem().unwrap_or_default().to_string_lossy();
    let mut v = json!({"name":name,"path":p,"bytes":info.len(),"format":ext.to_uppercase(),"kind":base,"source":"Local files","added":now(),"tags":[]});
    if ext == "unitypackage" {
        let meta = unity_header(BufReader::new(fs::File::open(p)?)).unwrap_or_default();
        let s = |k: &str| meta.pointer(k).and_then(Value::as_str).unwrap_or("");
        if !s("/title").is_empty() {
            v["name"] = json!(s("/title"))
        }
        let id = match &meta["id"] {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        let cat = s("/category/label");
        v["publisher"] = json!(s("/publisher/label"));
        v["category"] = json!(cat);
        v["kind"] = json!(unity_kind(cat));
        v["tags"] = json!(cat.split('/').filter(|c| !c.is_empty()).collect::<Vec<_>>());
        v["version"] = json!(s("/version"));
        v["engine"] = json!(format!("Unity {}", s("/unity_version")).trim());
        if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) {
            v["source"] = json!("Unity Asset Store");
            v["url"] = json!(format!("https://assetstore.unity.com/packages/slug/{id}"));
            v["productId"] = json!(id);
            if let Some(path) = images.and_then(|dir| image_for_product(dir, &id)) {
                v["autoCover"] = json!(thumbnail(home, &path).ok());
            }
        }
    }
    if v["autoCover"].is_null() {
        let img = if base == "Image" {
            Some(p.to_owned())
        } else {
            ["jpg", "png", "jpeg", "webp"]
                .iter()
                .map(|e| p.with_extension(e))
                .find(|f| f.is_file())
        };
        if let Some(path) = img {
            v["autoCover"] = json!(thumbnail(home, &path).ok())
        }
    }
    Ok(v)
}

pub fn scan(home: &Path, path: &Path, unity: bool) -> Result<Value> {
    if !path.is_dir() {
        bail!(
            "Folder unavailable: {}. Choose a different folder or reconnect the drive.",
            path.display()
        )
    }
    fs::read_dir(path)?;
    let mut db = open(home)?;
    let mut root = path.to_string_lossy().to_string();
    let key = root.to_lowercase();
    for (existing, mode) in roots(&db)? {
        let other = existing.to_lowercase();
        if Path::new(&key) == Path::new(&other) && mode == unity {
            root = existing;
            continue;
        }
        if Path::new(&key).starts_with(&other) || Path::new(&other).starts_with(&key) {
            bail!("Already covered by or overlapping another source: {existing}")
        }
    }
    let path = Path::new(&root);
    let images = unity_images();
    let mut items = vec![];
    let mut skipped = 0;
    for entry in WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !e.file_type().is_dir()
                || (e.path() != home
                    && !matches!(
                        e.file_name().to_str(),
                        Some(
                            ".git" | "node_modules" | "$RECYCLE.BIN" | "System Volume Information"
                        )
                    ))
        })
    {
        let Ok(e) = entry else {
            skipped += 1;
            continue;
        };
        if !e.file_type().is_file() {
            continue;
        }
        let p = e.path();
        let ext = p
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_lowercase();
        if unity && ext != "unitypackage" {
            continue;
        }
        let Some(base) = kind(&ext) else { continue };
        match describe(p, &ext, base, home, images.as_deref()) {
            Ok(mut v) => {
                if unity {
                    v["source"] = json!("Unity Asset Store")
                }
                items.push((p.to_string_lossy().to_lowercase(), v.to_string()))
            }
            Err(_) => skipped += 1,
        }
    }
    let tx = db.transaction()?;
    tx.execute(
        "INSERT OR IGNORE INTO roots VALUES(?1,?2)",
        params![root, unity],
    )?;
    tx.execute("UPDATE records SET missing=1 WHERE root=?1", [&root])?;
    for (id, data) in &items {
        tx.execute("INSERT INTO records(id,root,data) VALUES(?1,?2,?3)
 ON CONFLICT(id) DO UPDATE SET missing=0,data=json_set(excluded.data,'$.added',json_extract(records.data,'$.added'))",params![id,root,data])?;
    }
    tx.commit()?;
    Ok(json!({"path":root,"count":items.len(),"skipped":skipped}))
}

pub fn change_collection(db: &mut Connection, old: &str, new: &str, names: &Value) -> Result<()> {
    let tx = db.transaction()?;
    let updates = {
        let mut st =
            tx.prepare("SELECT id,data FROM edits WHERE json_type(data,'$.collections')='array'")?;
        let mut rows = st.query([])?;
        let mut out = vec![];
        while let Some(row) = rows.next()? {
            let mut data: Value = serde_json::from_str(&row.get::<_, String>(1)?)?;
            if let Some(arr) = data["collections"].as_array_mut() {
                if !arr.iter().any(|v| v == old) {
                    continue;
                }
                if new.is_empty() {
                    arr.retain(|v| v != old)
                } else {
                    for v in arr.iter_mut() {
                        if v == old {
                            *v = json!(new)
                        }
                    }
                }
                out.push((row.get::<_, String>(0)?, data.to_string()));
            }
        }
        out
    };
    for (id, data) in updates {
        tx.execute("UPDATE edits SET data=?2 WHERE id=?1", params![id, data])?;
    }
    tx.execute(
        "INSERT OR REPLACE INTO preferences VALUES('collections',?1)",
        [names.to_string()],
    )?;
    tx.commit()?;
    Ok(())
}
