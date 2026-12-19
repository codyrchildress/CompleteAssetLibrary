#[path = "../src/catalog.rs"]
#[allow(dead_code)]
mod catalog;
#[path = "../src/fab.rs"]
#[allow(dead_code)]
mod fab;
use serde_json::json;
use std::fs;

const A: &str = "a0000000-0000-4000-8000-000000000001";
const B: &str = "b0000000-0000-4000-8000-000000000002";
fn snapshot(url: &str, markup: &str, cover: bool) -> Vec<u8> {
    let mut archive=format!("Content-Type: multipart/related; boundary=testboundary\r\n\r\n--testboundary\r\nContent-Type: text/html; charset=utf-8\r\nContent-Location: {url}\r\n\r\n<html><main>{markup}</main></html>\r\n").into_bytes();
    if cover {
        archive.extend_from_slice(b"--testboundary\r\nContent-Type: image/png\r\nContent-Location: https://media.fab.com/image_previews/example.png\r\nContent-ID: <cover1>\r\nContent-Transfer-Encoding: binary\r\n\r\n");
        let mut img = std::io::Cursor::new(Vec::new());
        image::RgbImage::new(18, 10)
            .write_to(&mut img, image::ImageFormat::Png)
            .unwrap();
        archive.extend(img.into_inner());
        archive.extend_from_slice(b"\r\n");
    }
    archive.extend_from_slice(b"--testboundary--\r\n");
    archive
}

#[test]
fn private_preview_selective_import_and_update() {
    let home =
        std::env::temp_dir().join(format!("cal-fab-{}-{}", std::process::id(), catalog::now()));
    let mut db = catalog::open(&home).unwrap();
    let page = home.join("a.mhtml");
    let extra = home.join("b.mht");
    let first = format!(
        r#"<ul>
    <li><div><div><a aria-label="Forest &amp; Village by Sample Studio" href="/listings/{A}?utm_source=a"><div>Forest &amp; Village</div></a></div>
    <a href="/sellers/Sample%20Studio"><div>Sample Studio</div></a></div>
    <div><img alt="" src="https://media.fab.com/image_previews/example.png"></div></li>
    <li><a href="https://www.fab.com/listings/{B}" aria-label="Fantasy Music by Second Studio"></a></li>
    <li><a href="https://www.fab.com.invalid/listings/{B}">Unrelated</a></li></ul>
    <aside><a href="/listings/{B}">Recommendation</a></aside>"#
    );
    let url = "https://www.fab.com/library?sort_by=-acquiredAt";
    fs::write(&page, snapshot(url, &first, true)).unwrap();
    fs::write(
        &extra,
        snapshot(
            url,
            &format!(r#"<article><a href="/listings/{A}">Forest &amp; Village</a></article>"#),
            false,
        ),
    )
    .unwrap();
    let batch = fab::Batch::read(&[page.clone(), extra.clone()]).unwrap();
    let report = batch.preview(&db).unwrap();
    assert_eq!(report["pages"], 2);
    assert_eq!(report["duplicates"], 1);
    assert_eq!(report["skipped"], 1);
    assert_eq!(report["items"].as_array().unwrap().len(), 2);
    assert_eq!(report["items"][0]["kind"], "Audio");
    assert_eq!(report["items"][0]["publisher"], "Second Studio");
    assert_eq!(report["items"][1]["name"], "Forest & Village");
    assert_eq!(report["items"][1]["publisher"], "Sample Studio");
    assert!(catalog::records(&db).unwrap().is_empty());
    assert_eq!(fs::read_dir(home.join("covers")).unwrap().count(), 0);
    let id = format!("fab:{A}");
    assert!(batch
        .import(&home, &mut db, &[id.clone(), "unity:123".into()])
        .is_err());
    assert!(catalog::records(&db).unwrap().is_empty());
    let saved = batch
        .import(&home, &mut db, std::slice::from_ref(&id))
        .unwrap();
    assert_eq!(saved, json!({"count":1,"added":1,"covers":1,"recovered":0}));
    let old = catalog::records(&db).unwrap().remove(0);
    assert_eq!(old["kind"], "Environment");
    assert_eq!(old["url"], format!("https://www.fab.com/listings/{A}"));
    assert_eq!(old["source"], "Fab");
    assert!(old["productId"].is_null() && old["engine"].is_null() && old["license"].is_null());
    assert!(old["tags"].as_array().unwrap().contains(&json!("Nature")));
    assert!(home
        .join("covers")
        .join(old["autoCover"].as_str().unwrap())
        .is_file());
    catalog::edit(&mut db,&id,json!({"star":true,"kind":"3D Model","tags":["Mine"],"collections":["World"],"name":"My forest"})).unwrap();
    let update = fab::Batch::read(&[extra]).unwrap();
    assert_eq!(update.preview(&db).unwrap()["items"][0]["existing"], true);
    assert_eq!(update.import(&home, &mut db, &[id]).unwrap()["added"], 0);
    let items = catalog::records(&db).unwrap();
    assert_eq!(items.len(), 1);
    let edited = &items[0];
    for field in ["added", "publisher", "autoCover", "url"] {
        assert_eq!(old[field], edited[field]);
    }
    assert_eq!(edited["name"], "My forest");
    assert_eq!(edited["typeBasis"], "Manual");
    assert_eq!(edited["star"], true);
    assert_eq!(edited["collections"], json!(["World"]));
    assert_eq!(edited["tags"], json!(["Mine"]));
    drop(db);
    fs::remove_dir_all(home).unwrap();
}

#[test]
fn rejects_wrong_origins_empty_and_partial_batches() {
    let dir = std::env::temp_dir().join(format!(
        "cal-fab-invalid-{}-{}",
        std::process::id(),
        catalog::now()
    ));
    fs::create_dir(&dir).unwrap();
    let valid = dir.join("valid.mht");
    let other = dir.join("other.mht");
    let markup = format!(r#"<a href="/listings/{A}">Sample</a>"#);
    fs::write(&valid, snapshot("https://fab.com/library/", &markup, false)).unwrap();
    for url in [
        "https://www.fab.com/",
        "https://www.fab.com/search?q=library",
        "https://www.fab.com.fake.test/library",
        "https://www.fab.com@fake.test/library",
        "file:///library",
    ] {
        fs::write(&other, snapshot(url, &markup, false)).unwrap();
        assert!(fab::Batch::read(&[valid.clone(), other.clone()]).is_err());
    }
    for markup in [
        "<main>No items</main>",
        r#"<a href="/listings/not-a-uuid">Bad ID</a>"#,
    ] {
        fs::write(
            &other,
            snapshot("https://www.fab.com/library", markup, false),
        )
        .unwrap();
        assert!(fab::Batch::read(std::slice::from_ref(&other)).is_err());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn library_assets_keep_their_route_and_can_recover_missing_covers() {
    let home = std::env::temp_dir().join(format!(
        "cal-fab-private-{}-{}",
        std::process::id(),
        catalog::now()
    ));
    let mut db = catalog::open(&home).unwrap();
    let page = home.join("fixture.mhtml");
    let markup = format!(
        r#"<article><a href="/library/assets/{A}?ignore=tracking">Winter Village</a><img src="cid:cover1"></article>
      <article><a href="/listings/{B}">Second</a></article>
      <a href="https://not-fab.example/library/assets/{B}">Invalid</a>"#
    );
    let url = "https://www.fab.com/library";
    fs::write(&page, snapshot(url, &markup, false)).unwrap();
    let batch = fab::Batch::read(std::slice::from_ref(&page)).unwrap();
    let preview = batch.preview(&db).unwrap();
    assert_eq!(preview["skipped"], 1);
    assert_eq!(preview["absent"], 0);
    let key = format!("fab:{A}");
    let saved = batch
        .import(&home, &mut db, &[key.clone(), format!("fab:{B}")])
        .unwrap();
    assert_eq!(saved["added"], 2);
    assert_eq!(saved["covers"], 0);
    catalog::edit(&mut db, &key, json!({"notes":"keep","star":true})).unwrap();
    fs::write(&page,snapshot(url,&format!(r#"<article><a href="/library/assets/{A}/">Winter Village</a><img src="cid:cover1"></article>"#),true)).unwrap();
    let updated = fab::Batch::read(&[page]).unwrap();
    let preview = updated.preview(&db).unwrap();
    assert_eq!(preview["absent"], 1);
    assert_eq!(preview["items"][0]["existing"], true);
    let report = updated
        .import(&home, &mut db, std::slice::from_ref(&key))
        .unwrap();
    assert_eq!(report["recovered"], 1);
    assert_eq!(report["added"], 0);
    let records = catalog::records(&db).unwrap();
    assert_eq!(records.len(), 2);
    let a = records.iter().find(|a| a["id"] == key).unwrap();
    assert_eq!(a["url"], format!("https://www.fab.com/library/assets/{A}"));
    assert!(a["autoCover"].is_string());
    assert_eq!(a["notes"], "keep");
    assert_eq!(a["star"], true);
    drop(db);
    fs::remove_dir_all(home).unwrap();
}
