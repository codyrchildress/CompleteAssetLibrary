//! A separate browser window shows Fab. The main window alone may invoke commands.
//! Never evaluate the reader on Epic sign-in pages or accept navigation from the page as IPC.
use super::*;
use anyhow::bail;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const LIBRARY: &str = "https://www.fab.com/library";
const STEP: &str = include_str!("../fab_scan.js");

#[derive(Default)]
pub struct State(Mutex<Option<Scan>>);

struct Scan {
    batch: Batch,
    total: Option<u64>,
    covers: usize,
    art_status: String,
    bytes: usize,
    position: (i64, i64, String),
    last_change: Instant,
    started: Instant,
    bottom_since: Option<Instant>,
    away_since: Option<Instant>,
}
impl Scan {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            batch: Batch::empty(0),
            total: None,
            covers: 0,
            art_status: String::new(),
            bytes: 0,
            position: Default::default(),
            last_change: now,
            started: now,
            bottom_since: None,
            away_since: None,
        }
    }
    fn label(&self) -> String {
        format!("fab-scan-{}", self.batch.token)
    }
    fn status(&self, stage: &str) -> Value {
        json!({"token":self.batch.token,"count":self.batch.products.len(),"covers":self.covers,"total":self.total,"stage":stage,"artStatus":self.art_status})
    }
    fn collect(&mut self, step: &Value, now: Instant) -> Result<Option<&'static str>> {
        let rows = step["rows"]
            .as_array()
            .context("Unexpected Fab page response")?;
        let covers = step["covers"]
            .as_array()
            .context("Unexpected Fab cover response")?;
        ensure!(
            rows.len() <= 100 && covers.len() <= 12,
            "Fab sent an oversized result"
        );
        let before = self.batch.products.len();
        let before_covers = self.covers;
        self.art_status = step["artStatus"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .take(180)
            .collect();
        for row in rows {
            let id = row["id"].as_str().unwrap_or_default();
            let name = row["name"].as_str().unwrap_or_default().trim();
            let publisher = row["publisher"].as_str().unwrap_or_default().trim();
            if id.len() != 36
                || !Uuid::try_parse(id).is_ok_and(|uuid| !uuid.is_nil() && uuid.to_string() == id)
                || name.is_empty()
                || name.len() > 1024
                || publisher.len() > 1024
            {
                self.batch.skipped += 1;
                continue;
            }
            if self.batch.products.len() >= 100_000 {
                return Ok(Some("limit"));
            }
            self.batch
                .products
                .entry(format!("fab:{id}"))
                .or_insert_with(|| Product::new(id, name, publisher, row["libraryAsset"] == true));
        }
        for item in covers {
            let Some(id) = item["id"].as_str() else {
                continue;
            };
            let Some(p) = self.batch.products.get_mut(&format!("fab:{id}")) else {
                continue;
            };
            if p.cover.is_some() || self.bytes >= 192 * MB as usize {
                continue;
            }
            let Some(jpeg) = item["jpeg"].as_str().filter(|s| s.len() < 160000) else {
                continue;
            };
            let Ok(bytes) = STANDARD.decode(jpeg) else {
                continue;
            };
            if !bytes.starts_with(&[255, 216, 255]) {
                continue;
            }
            self.bytes += bytes.len();
            self.covers += 1;
            p.cover = Some(Arc::new(bytes));
        }
        if let Some(n) = step["total"].as_u64().filter(|n| *n > 0 && *n <= 1_000_000) {
            self.total = Some(self.total.unwrap_or_default().max(n));
        }
        if self.batch.products.is_empty() {
            return Ok(None);
        }
        let position = (
            step["position"].as_f64().unwrap_or_default() as i64,
            step["height"].as_i64().unwrap_or_default(),
            step["last"]
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(36)
                .collect(),
        );
        if self.batch.products.len() != before
            || self.covers != before_covers
            || position != self.position
        {
            self.last_change = now;
            self.bottom_since = None;
        }
        self.position = position;
        let settled = step["bottom"] == true
            && step["busy"] != true
            && step["pending"] == 0
            && step["empty"] != true;
        if settled {
            let since = *self.bottom_since.get_or_insert(now);
            if now.duration_since(since) >= Duration::from_secs(12) {
                return Ok(Some("end"));
            }
        } else {
            self.bottom_since = None;
        }
        if now.duration_since(self.last_change) > Duration::from_secs(55)
            || now.duration_since(self.started) > Duration::from_secs(10800)
        {
            return Ok(Some("stalled"));
        }
        Ok(None)
    }
}

fn is_library(url: &Url) -> bool {
    fab_url(url) && url.path().trim_end_matches('/') == "/library"
}
fn allowed(url: &Url) -> bool {
    if fab_url(url) {
        return true;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && (host == "epicgames.com" || host.ends_with(".epicgames.com"))
}

fn step(window: &WebviewWindow) -> Result<Option<Value>> {
    if !is_library(&window.url()?) {
        return Ok(None);
    }
    let (tx, rx) = mpsc::sync_channel(1);
    window.eval_with_callback(STEP, move |value| {
        let _ = tx.try_send(value);
    })?;
    let s = rx
        .recv_timeout(Duration::from_secs(7))
        .context("The Fab window stopped responding")?;
    ensure!(s.len() < 3 * 1024 * 1024, "Fab response too large");
    if s.is_empty() || s == "null" || s == "undefined" {
        return Ok(None);
    }
    Ok(Some(serde_json::from_str(&s)?))
}

fn fab_window(app: &AppHandle, label: &str, url: Url, title: &str) -> Result<()> {
    let main = app
        .get_webview_window("main")
        .context("Library window unavailable")?;
    WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
        .title(title)
        .inner_size(1080., 780.)
        .data_directory(app.path().app_local_data_dir()?.join("FabBrowser"))
        .on_navigation(allowed)
        .on_new_window(|url, _| {
            if allowed(&url) {
                tauri::webview::NewWindowResponse::Allow
            } else {
                tauri::webview::NewWindowResponse::Deny
            }
        })
        .parent(&main)?
        .build()?;
    Ok(())
}

// A library-only link needs the user's Epic session. Do not run the scanner
// in this view and never take an arbitrary URL from a product or the UI.
pub fn open_product(app: &AppHandle, id: &str) -> Result<()> {
    let uuid = Uuid::try_parse(id)?;
    ensure!(!uuid.is_nil() && uuid.to_string() == id, "Invalid Fab ID");
    let label = format!("fab-product-{uuid}");
    if let Some(w) = app.get_webview_window(&label) {
        w.unminimize()?;
        w.set_focus()?;
        return Ok(());
    }
    fab_window(
        app,
        &label,
        Url::parse(&format!("{LIBRARY}/assets/{uuid}"))?,
        "Fab · My Library",
    )
}

pub fn run(app: &AppHandle, action: &str, p: &Value) -> Result<Value> {
    let state = app.state::<State>();
    let mut current = state
        .0
        .lock()
        .map_err(|_| anyhow::anyhow!("Scanner unavailable"))?;
    if action == "fabLiveStart" {
        if let Some(prev) = current.take() {
            if let Some(w) = app.get_webview_window(&prev.label()) {
                let _ = w.destroy();
            }
        }
        let scan = Scan::new();
        fab_window(
            app,
            &scan.label(),
            Url::parse(LIBRARY)?,
            "Fab · Sign in to scan My Library",
        )?;
        let result = scan.status("waiting");
        *current = Some(scan);
        return Ok(result);
    }
    let token = p["token"].as_u64().context("Missing scan ID")?;
    let scan = current
        .as_mut()
        .filter(|s| s.batch.token == token)
        .context("Scan ended. Open Fab again.")?;
    let window = app.get_webview_window(&scan.label());
    if action == "fabLiveCancel" {
        if let Some(w) = window {
            let _ = w.destroy();
        }
        *current = None;
        return Ok(Value::Null);
    }
    let reason = if action == "fabLiveFinish" {
        "stopped"
    } else if let Some(w) = &window {
        if action == "fabLiveFocus" {
            w.unminimize()?;
            w.set_focus()?;
            return Ok(Value::Null);
        }
        ensure!(action == "fabLivePoll", "Unsupported scan command");
        match step(w) {
            Ok(Some(value)) => {
                scan.away_since = None;
                if let Some(stop) = scan.collect(&value, Instant::now())? {
                    stop
                } else {
                    let n = scan.batch.products.len();
                    if n > 0 {
                        let _ =
                            w.set_title(&format!("Fab · {n} products found · Scanning My Library"));
                    }
                    return Ok(scan.status(if n == 0 {
                        "loading"
                    } else if scan.bottom_since.is_some() {
                        "checking"
                    } else {
                        "scanning"
                    }));
                }
            }
            Ok(None) if scan.batch.products.is_empty() => return Ok(scan.status("waiting")),
            Err(e) if scan.batch.products.is_empty() => return Err(e),
            _ => {
                // Allow a full page navigation to settle. Preserve partial results
                // on timeout, a closed window, or an unexpected redirect.
                scan.bottom_since = None;
                if scan.away_since.get_or_insert_with(Instant::now).elapsed()
                    < Duration::from_secs(15)
                {
                    return Ok(scan.status("loading"));
                }
                "interrupted"
            }
        }
    } else {
        "closed"
    };
    if scan.batch.products.is_empty() {
        if let Some(w) = window {
            let _ = w.destroy();
        }
        *current = None;
        bail!("No Fab listings were collected. Sign in and open My Library to try again.");
    }
    let home = app.path().app_local_data_dir()?;
    let db = catalog::open(&home)?;
    let mut preview = scan.batch.preview(&db)?;
    preview["scan"] = scan.status(reason);
    let pending = app.state::<Pending>();
    let mut slot = pending
        .0
        .lock()
        .map_err(|_| anyhow::anyhow!("Fab preview unavailable"))?;
    *slot = Some(current.take().context("Scan ended")?.batch);
    if let Some(w) = window {
        let _ = w.destroy();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.set_focus();
    }
    Ok(json!({"preview":preview}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_library_pages_allow_collection() {
        for s in [
            "https://www.fab.com/library?sort=1",
            "https://fab.com/library/",
        ] {
            assert!(is_library(&Url::parse(s).unwrap()));
        }
        for s in [
            "https://www.epicgames.com/id/login",
            "https://www.fab.com/",
            "https://www.fab.com/login",
            "https://fab.com.evil.test/library",
            "https://fake@fab.com/library",
        ] {
            assert!(!is_library(&Url::parse(s).unwrap()));
        }
        assert!(allowed(
            &Url::parse("https://www.epicgames.com/id/login").unwrap()
        ));
        assert!(!allowed(
            &Url::parse("https://fakeepicgames.com/library").unwrap()
        ));
    }
    #[test]
    fn can_merge_recycled_tiles_and_wait_for_delayed_pages() {
        let mut scan = Scan::new();
        let now = Instant::now();
        let mut step = json!({"rows":[{"name":"Village","id":"a0000000-0000-4000-8000-000000000001"},{"name":"Unknown","id":"bad"}],
            "covers":[],"bottom":true,"pending":0,"empty":false,"total":3});
        assert!(scan.collect(&step, now).unwrap().is_none());
        assert!(scan
            .collect(&step, now + Duration::from_secs(10))
            .unwrap()
            .is_none());
        assert_eq!(scan.batch.products.len(), 1);
        step["rows"][0]["id"] = json!("b0000000-0000-4000-8000-000000000002");
        assert!(scan
            .collect(&step, now + Duration::from_secs(11))
            .unwrap()
            .is_none());
        assert_eq!(scan.batch.products.len(), 2);
        assert!(scan
            .collect(&step, now + Duration::from_secs(14))
            .unwrap()
            .is_none());
        assert_eq!(
            scan.collect(&step, now + Duration::from_secs(24)).unwrap(),
            Some("end")
        );
        assert_eq!(scan.total, Some(3));
    }
}
