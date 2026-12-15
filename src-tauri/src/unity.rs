//! Read browser-saved My Assets pages offline. No page code runs and no URL is fetched.
use crate::catalog;
use anyhow::{bail, ensure, Context, Result};
use mailparse::MailHeaderMap;
use rusqlite::{params, Connection, OptionalExtension};
use scraper::{ElementRef, Html, Selector};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

fn select(q: &str) -> Selector {
    Selector::parse(q).expect("fixed Unity selector")
}
fn text(el: ElementRef) -> String {
    el.text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
// Only map explicit user-defined Unity labels. A local package's category takes priority.
fn kind(tags: &[String]) -> &'static str {
    for (tag, kind) in [
        ("characters", "Character"),
        ("animation", "Animation"),
        ("audio", "Audio"),
        ("music", "Audio"),
        ("fx", "VFX"),
        ("vfx", "VFX"),
        ("materials", "Material"),
        ("textures", "Material"),
        ("environments", "Environment"),
        ("editortools", "Tool"),
        ("3d models", "3D Model"),
    ] {
        if tags.iter().any(|s| s.eq_ignore_ascii_case(tag)) {
            return kind;
        }
    }
    "Package"
}
fn cover(home: &Path, bytes: &[u8]) -> Result<String> {
    ensure!(bytes.len() <= 8 * 1024 * 1024, "Cover too large");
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

fn parse(home: &Path, path: &Path) -> Result<Vec<Value>> {
    ensure!(
        fs::metadata(path)?.len() <= 64 * 1024 * 1024,
        "Choose a My Assets archive under 64 MB."
    );
    let data = fs::read(path)?;
    let mail = mailparse::parse_mail(&data)?;
    let part = mail
        .subparts
        .first()
        .context("Expected a single-file MHTML page.")?;
    let location = part
        .headers
        .get_first_value("Content-Location")
        .unwrap_or_default();
    ensure!(
        part.ctype.mimetype == "text/html"
            && location
                .split(['?', '#'])
                .next()
                .unwrap_or("")
                .trim_end_matches('/')
                == "https://assetstore.unity.com/account/assets",
        "Expected a Unity My Assets page."
    );
    let html = Html::parse_document(std::str::from_utf8(&part.get_body_raw()?)?);
    let mut images = HashMap::new();
    for p in &mail.subparts {
        if let Some(url) = p.headers.get_first_value("Content-Location") {
            if url.starts_with("https://assetstorev1-prd-cdn.unity3d.com/key-image/")
                && p.ctype.mimetype.starts_with("image/")
            {
                images.insert(url, p);
            }
        }
    }
    let mut items = vec![];
    let title = select("[data-test=package-name]");
    let publisher = select("a[href*='/publishers/']");
    let art = select("[style*='key-image/']");
    let labels = select("button[aria-label='Edit label'],button[aria-label='Add label']");
    let hidden = select("button[aria-label='Unhide asset'],button[aria-label='Show asset'],button[aria-label='remove_archived_tag']");
    let strong = select("strong");
    for row in html.select(&select("[data-test^='asset-item-']")) {
        let id = row
            .attr("data-test")
            .unwrap()
            .trim_start_matches("asset-item-");
        ensure!(
            !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
            "Unexpected Unity product ID."
        );
        let name = row
            .select(&title)
            .next()
            .map(text)
            .filter(|s| !s.is_empty())
            .context("Missing package title.")?;
        let author = row.select(&publisher).next().map(text).unwrap_or_default();
        let mut tags = vec![];
        if let Some(parent) = row
            .select(&labels)
            .next()
            .and_then(|a| a.parent())
            .and_then(ElementRef::wrap)
        {
            for label in parent
                .child_elements()
                .filter(|l| l.value().name() == "div")
            {
                let s = text(label);
                if !s.is_empty() {
                    tags.push(s)
                }
            }
        }
        let date = row
            .select(&strong)
            .find(|t| text(*t) == "Purchase date")
            .and_then(|e| e.parent())
            .and_then(ElementRef::wrap)
            .map(|e| {
                text(e)
                    .trim_start_matches("Purchase date")
                    .trim()
                    .trim_start_matches(':')
                    .trim()
                    .to_owned()
            })
            .unwrap_or_default();
        let version = row
            .text()
            .find_map(|t| t.trim().strip_prefix("Version:"))
            .unwrap_or("")
            .trim();
        let mut v = json!({"name":name,"source":"Unity Asset Store","unityAccount":true,"productId":id,
 "publisher":author,"engine":"Unity","kind":kind(&tags),"tags":tags,"added":catalog::now(),"purchaseDate":date,
 "storeVersion":version,"unityHidden":row.select(&hidden).next().is_some(),
 "url":format!("https://assetstore.unity.com/packages/slug/{id}")});
        if let Some(style) = row.select(&art).next().and_then(|e| e.attr("style")) {
            if let Some(start) = style.find("//assetstorev1-prd-cdn.unity3d.com/key-image/") {
                let url = format!(
                    "https:{}",
                    style[start..]
                        .split(['"', '\'', ')'])
                        .next()
                        .unwrap_or_default()
                );
                if let Some(img) = images.get(&url) {
                    if let Ok(file) = img
                        .get_body_raw()
                        .ok()
                        .context("Invalid image")
                        .and_then(|b| cover(home, &b))
                    {
                        v["accountCover"] = json!(file);
                    }
                }
            }
        }
        items.push(v);
    }
    ensure!(
        !items.is_empty(),
        "No products found. Save the loaded Assets tab as Webpage, Single File."
    );
    ensure!(
        html.select(&title).count() == items.len(),
        "Some product rows are unrecognized. No records changed."
    );
    Ok(items)
}

pub fn import(home: &Path, db: &mut Connection, paths: &[PathBuf]) -> Result<Value> {
    if paths.is_empty() {
        bail!("No pages selected.")
    }
    let mut products = BTreeMap::new();
    let mut rows = 0;
    for path in paths {
        for v in parse(home, path).with_context(|| {
            format!(
                "Could not import {}",
                path.file_name().unwrap_or_default().to_string_lossy()
            )
        })? {
            rows += 1;
            let key = format!("unity:{}", v["productId"].as_str().unwrap());
            let mut v = v;
            if let Some(old) = products.get(&key) {
                let old: &Value = old;
                if v["accountCover"].is_null() {
                    v["accountCover"] = old["accountCover"].clone();
                }
            }
            products.insert(key, v);
        }
    }
    let tx = db.transaction()?;
    let mut added = 0;
    let mut linked = 0;
    let mut covers = 0;
    for (key, v) in &mut products {
        let existing: Option<String> = tx
            .query_row(
                "SELECT data FROM records WHERE id=?1",
                [key.as_str()],
                |r| r.get(0),
            )
            .optional()?;
        let local:Option<(String,i64)>=tx.query_row("SELECT id,json_extract(data,'$.added') FROM records WHERE root IS NOT NULL AND json_extract(data,'$.productId')=?1 ORDER BY missing,id LIMIT 1",[v["productId"].as_str().unwrap()],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
        if let Some(previous) = existing {
            let old: Value = serde_json::from_str(&previous)?;
            v["added"] = old["added"].clone();
            if v["accountCover"].is_null() {
                v["accountCover"] = old["accountCover"].clone();
            }
        } else if let Some((_, date)) = &local {
            v["added"] = json!(date)
        } else {
            added += 1
        }
        if v["accountCover"].is_string() {
            covers += 1
        }
        tx.execute("INSERT INTO records(id,data) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET data=excluded.data",params![key,v.to_string()])?;
        if let Some((local_id, _)) = local {
            linked += 1;
            tx.execute(
                "INSERT OR IGNORE INTO edits(id,data) SELECT ?1,data FROM edits WHERE id=?2",
                params![key, local_id],
            )?;
        }
    }
    tx.commit()?;
    Ok(
        json!({"pages":paths.len(),"count":products.len(),"linked":linked,"added":added,"covers":covers,"duplicates":rows-products.len()}),
    )
}
