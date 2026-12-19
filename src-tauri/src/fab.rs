//! Fab product preview and import for live scans and offline snapshots.
#[path = "fab/live.rs"]
pub mod live;
use crate::catalog;
use anyhow::{ensure, Context, Result};
use mailparse::MailHeaderMap;
use rusqlite::{params, Connection, OptionalExtension};
use scraper::{ElementRef, Html, Selector};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
};
use url::Url;
use uuid::Uuid;

const MB: u64 = 1024 * 1024;
static NEXT_BATCH: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub struct Pending(pub Mutex<Option<Batch>>);
pub struct Batch {
    pub token: u64,
    files: usize,
    repeated: usize,
    skipped: usize,
    products: BTreeMap<String, Product>,
}
struct Product {
    record: Value,
    cover: Option<Arc<Vec<u8>>>,
}

impl Product {
    fn new(id: &str, name: &str, publisher: &str, library_asset: bool) -> Self {
        let route = if library_asset {
            "library/assets"
        } else {
            "listings"
        };
        Self {
            record: json!({"fabId":id,"name":name,"publisher":publisher,"source":"Fab","kind":"Package","tags":[],
                "url":format!("https://www.fab.com/{route}/{id}")}),
            cover: None,
        }
    }
}

fn fab_url(url: &Url) -> bool {
    url.scheme() == "https"
        && matches!(url.host_str(), Some("www.fab.com" | "fab.com"))
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

fn listing(page: &Url, anchor: ElementRef<'_>) -> Option<(String, bool)> {
    let url = page.join(anchor.attr("href")?).ok()?;
    if !fab_url(&url) {
        return None;
    }
    let path = url.path().trim_end_matches('/');
    let (id, library_asset) = if let Some(id) = path.strip_prefix("/listings/") {
        (id, false)
    } else {
        (path.strip_prefix("/library/assets/")?, true)
    };
    let parsed = Uuid::try_parse(id).ok()?;
    (id.len() == 36 && !parsed.is_nil()).then(|| (parsed.to_string(), library_asset))
}

fn label(el: ElementRef<'_>) -> String {
    el.text()
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
}

// Fab puts the listing title, seller and thumbnail in sibling elements. Never
// cross another listing boundary when looking for these fields.
fn tile<'a>(
    page: &Url,
    link: ElementRef<'a>,
    id: &str,
    links: &Selector,
    seller: &Selector,
    image: &Selector,
) -> ElementRef<'a> {
    let mut card = link;
    for parent in link.ancestors().filter_map(ElementRef::wrap).take(12) {
        if matches!(
            parent.value().name(),
            "main" | "body" | "html" | "ul" | "ol" | "section"
        ) || parent
            .select(links)
            .any(|other| listing(page, other).is_some_and(|(other, _)| other != id))
        {
            break;
        }
        card = parent;
        if (card.select(seller).next().is_some() && card.select(image).next().is_some())
            || matches!(card.value().name(), "article" | "li")
        {
            break;
        }
    }
    card
}

fn read_page(batch: &mut Batch, path: &Path, bytes_left: &mut u64) -> Result<()> {
    let size = fs::metadata(path)?.len();
    ensure!(
        size <= 128 * MB && size <= *bytes_left,
        "Choose archives under 128 MB each and 256 MB per batch. Import smaller groups if needed."
    );
    *bytes_left -= size;
    let bytes = fs::read(path)?;
    let archive = mailparse::parse_mail(&bytes)?;
    let root = archive
        .subparts
        .first()
        .context("Save My Library as Webpage, Single File (.mhtml).")?;
    let page = Url::parse(
        &root
            .headers
            .get_first_value("Content-Location")
            .context("Missing Fab page address.")?,
    )?;
    ensure!(root.ctype.mimetype=="text/html" && fab_url(&page) && page.path().trim_end_matches('/')=="/library",
        "Expected a saved Fab My Library page from www.fab.com/library. Discover, search and listing pages cannot be imported.");
    let html = Html::parse_document(std::str::from_utf8(&root.get_body_raw()?)?);
    let mut images = HashMap::new();
    for part in archive
        .subparts
        .iter()
        .skip(1)
        .filter(|p| p.ctype.mimetype.starts_with("image/"))
    {
        if let Some(url) = part.headers.get_first_value("Content-Location") {
            images.insert(url, part);
        }
        if let Some(cid) = part.headers.get_first_value("Content-ID") {
            images.insert(format!("cid:{}", cid.trim_matches(['<', '>'])), part);
        }
    }
    let select = |q: &str| Selector::parse(q).expect("fixed Fab selector");
    let main = select("main, [role=main]");
    let region = html
        .select(&main)
        .next()
        .unwrap_or_else(|| html.root_element());
    let links = select("a[href*='/listings/'], a[href*='/library/assets/']");
    let seller = select("a[href*='/sellers/']");
    let image = select("img[src]");
    let titles = select("h2, h3, h4, [data-testid='listing-title']");
    let mut decoded = HashMap::new();
    let mut recognized = 0;
    for link in region.select(&links) {
        if link.ancestors().filter_map(ElementRef::wrap).any(|p| {
            matches!(p.value().name(), "nav" | "footer" | "aside")
                || p.attr("aria-label")
                    .is_some_and(|s| s.to_lowercase().contains("recommend"))
        }) {
            continue;
        }
        let Some((id, library_asset)) = listing(&page, link) else {
            batch.skipped += 1;
            continue;
        };
        let card = tile(&page, link, &id, &links, &seller, &image);
        let byline = link.attr("aria-label").unwrap_or("").trim();
        let mut publisher = card.select(&seller).next().map(label).unwrap_or_default();
        if publisher.is_empty() {
            if let Some((_, who)) = byline.rsplit_once(" by ") {
                publisher = who.trim().to_owned();
            }
        }
        let mut name = label(link);
        if name.is_empty() {
            name = card
                .select(&titles)
                .map(label)
                .find(|s| !s.is_empty())
                .unwrap_or_default();
        }
        if name.is_empty() {
            name = byline
                .strip_suffix(&format!(" by {publisher}"))
                .unwrap_or(byline)
                .trim()
                .to_owned();
        }
        if name.is_empty() {
            name = card
                .select(&image)
                .find_map(|i| i.attr("alt").filter(|s| !s.trim().is_empty()))
                .unwrap_or("")
                .trim()
                .to_owned();
        }
        if name.is_empty() || name.len() > 1024 || publisher.len() > 1024 {
            batch.skipped += 1;
            continue;
        }
        recognized += 1;
        let key = format!("fab:{id}");
        let mut product = Product::new(&id, &name, &publisher, library_asset);
        if let Some(old) = batch.products.remove(&key) {
            batch.repeated += 1;
            if publisher.is_empty() {
                product.record["publisher"] = old.record["publisher"].clone();
            }
            product.cover = old.cover;
        }
        // Use only bytes found inside the selected archive. Never dereference a remote or file URL.
        let img = card
            .select(&image)
            .filter_map(|el| el.attr("src"))
            .filter(|src| {
                src.starts_with("cid:")
                    || src.contains("/image_previews/")
                    || src.starts_with("https://media.fab.com/")
            })
            .find_map(|src| images.get(src).map(|part| (src, *part)));
        if let Some((src, part)) = img {
            let data = decoded.entry(src).or_insert_with(|| {
                part.get_body_raw()
                    .ok()
                    .filter(|b| !b.is_empty() && b.len() <= 8 * MB as usize)
                    .map(Arc::new)
            });
            if data.is_some() {
                product.cover = data.clone();
            }
        }
        batch.products.insert(key, product);
    }
    ensure!(recognized>0,"No named Fab listings found. Wait for the library tiles to load, then save the page again.");
    Ok(())
}

impl Batch {
    fn empty(files: usize) -> Self {
        Self {
            token: NEXT_BATCH.fetch_add(1, Ordering::Relaxed),
            files,
            repeated: 0,
            skipped: 0,
            products: BTreeMap::new(),
        }
    }

    pub fn read(paths: &[PathBuf]) -> Result<Self> {
        ensure!(
            !paths.is_empty(),
            "Select at least one Fab My Library page."
        );
        let mut batch = Self::empty(paths.len());
        let mut remaining = 256 * MB;
        for path in paths {
            read_page(&mut batch, path, &mut remaining).with_context(|| {
                format!(
                    "Could not read {}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                )
            })?;
        }
        Ok(batch)
    }

    pub fn preview(&self, db: &Connection) -> Result<Value> {
        let mut existing = db
            .prepare("SELECT id FROM records WHERE id GLOB 'fab:*'")?
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<BTreeSet<_>>>()?;
        let mut items = Vec::new();
        for (key, p) in &self.products {
            let mut v = p.record.clone();
            catalog::classify::enrich(&mut v);
            items.push(json!({"id":key,"name":v["name"],"publisher":v["publisher"],"kind":v["kind"],"existing":existing.remove(key)}));
        }
        items.sort_by_cached_key(|v| v["name"].as_str().unwrap().to_lowercase());
        Ok(
            json!({"token":self.token,"pages":self.files,"items":items,"duplicates":self.repeated,"skipped":self.skipped, "absent":existing.len()}),
        )
    }

    pub fn import(&self, home: &Path, db: &mut Connection, ids: &[String]) -> Result<Value> {
        let selected: BTreeSet<_> = ids.iter().collect();
        ensure!(
            !selected.is_empty() && selected.iter().all(|id| self.products.contains_key(*id)),
            "Select products from the current preview."
        );
        let mut added = 0;
        let mut covers = 0;
        let mut recovered = 0;
        let tx = db.transaction()?;
        let date = catalog::now();
        for key in &selected {
            let p = &self.products[*key];
            let mut v = p.record.clone();
            let old: Option<String> = tx
                .query_row("SELECT data FROM records WHERE id=?1", [key], |row| {
                    row.get(0)
                })
                .optional()?;
            let updating = old.is_some();
            if let Some(old) = old {
                let prev: Value = serde_json::from_str(&old)?;
                v["added"] = prev["added"].clone();
                if v["publisher"] == "" {
                    v["publisher"] = prev["publisher"].clone();
                }
                if prev["autoCover"].as_str().is_some_and(|file| {
                    file.len() == 20
                        && file.ends_with(".png")
                        && file.bytes().take(16).all(|c| c.is_ascii_hexdigit())
                        && home.join("covers").join(file).is_file()
                }) {
                    v["autoCover"] = prev["autoCover"].clone();
                }
            } else {
                v["added"] = json!(date);
                added += 1;
            }
            if let Some(file) = p
                .cover
                .as_ref()
                .and_then(|b| catalog::store_cover(home, b).ok())
            {
                if updating && !v["autoCover"].is_string() {
                    recovered += 1;
                }
                v["autoCover"] = json!(file);
            }
            covers += usize::from(v["autoCover"].is_string());
            tx.execute("INSERT INTO records(id,data) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET data=excluded.data",params![key,v.to_string()])?;
        }
        tx.commit()?;
        Ok(json!({"count":selected.len(),"added":added,"covers":covers,"recovered":recovered}))
    }
}
