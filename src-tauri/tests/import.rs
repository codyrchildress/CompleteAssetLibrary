#[path = "../src/catalog.rs"]
#[allow(dead_code)]
mod catalog;
use serde_json::json;
use std::{fs, path::PathBuf};

#[test]
fn refresh_and_remove() {
    let tmp = std::env::temp_dir().join(format!("cal-test-{}", catalog::now()));
    let root = tmp.join("Art");
    let home = tmp.join("Library");
    fs::create_dir_all(&root).unwrap();
    let path = root.join("Item.unitypackage");
    let header=br#"{"title":"Sample","id":"123","category":{"label":"3D Models/Environments"},"version":"1.0","publisher":{"label":"Jane"}}"#;
    let mut bytes = vec![
        31u8,
        139,
        8,
        4,
        0,
        0,
        0,
        0,
        0,
        0,
        header.len() as u8 + 4,
        0,
        65,
        36,
        header.len() as u8,
        0,
    ];
    bytes.extend(header);
    fs::write(&path, bytes).unwrap();
    fs::write(root.join("notes.txt"), "Ignore").unwrap();
    fs::write(root.join("music.wav"), "").unwrap();
    fs::write(root.join("bad.unitypackage"), [0, 1, 2]).unwrap();
    image::RgbImage::new(10, 10)
        .save(root.join("art.png"))
        .unwrap();
    let mut db = catalog::open(&home).unwrap();
    let report = catalog::scan(&home, &root, false).unwrap();
    assert_eq!(report["count"], 4);
    let list = catalog::records(&db).unwrap();
    assert!(list.iter().any(|x| x["autoCover"].is_string()));
    let a = list.iter().find(|a| a["name"] == "Sample").unwrap();
    assert_eq!(a["kind"], "Environment");
    assert_eq!(a["productId"], "123");
    catalog::edit(
        &mut db,
        a["id"].as_str().unwrap(),
        json!({"star":true,"name":"Renamed","notes":"yes"}),
    )
    .unwrap();
    catalog::scan(&home, &root, false).unwrap();
    let list = catalog::records(&db).unwrap();
    assert_eq!(list.len(), 4);
    let b = list.iter().find(|v| v["star"] == true).unwrap();
    assert_eq!(a["added"], b["added"]);
    assert_eq!(b["name"], "Renamed");
    catalog::edit(
        &mut db,
        a["id"].as_str().unwrap(),
        json!({"collections":["Town"],"notes":"updated"}),
    )
    .unwrap();
    catalog::change_collection(&mut db, "Town", "Village", &json!(["Village"])).unwrap();
    let edited = catalog::records(&db)
        .unwrap()
        .into_iter()
        .find(|v| v["star"] == true)
        .unwrap();
    assert_eq!(edited["name"], "Renamed");
    assert_eq!(edited["notes"], "updated");
    assert_eq!(edited["collections"], json!(["Village"]));
    db.backup("main", tmp.join("backup.sqlite3"), None).unwrap();
    let backup = rusqlite::Connection::open(tmp.join("backup.sqlite3")).unwrap();
    assert_eq!(catalog::records(&backup).unwrap().len(), 4);
    drop(backup);
    fs::remove_file(path).unwrap();
    catalog::scan(&home, &root, false).unwrap();
    assert_eq!(
        catalog::records(&db)
            .unwrap()
            .iter()
            .filter(|a| a["missing"] == true)
            .count(),
        1
    );
    db.execute("DELETE FROM roots", []).unwrap();
    assert_eq!(catalog::records(&db).unwrap().len(), 0);
    assert!(root.join("music.wav").is_file());
    drop(db);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
#[ignore = "Opt-in only. Imports the current user's Unity cache into their local catalog."]
fn import_my_unity_cache() {
    let home = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("com.completeassetlibrary.desktop");
    let report = catalog::scan(&home, &catalog::default_unity().unwrap(), true).unwrap();
    let db = catalog::open(&home).unwrap();
    let list = catalog::records(&db).unwrap();
    println!(
        "Report {report}, {} with store IDs, {} with covers",
        list.iter().filter(|a| a["productId"].is_string()).count(),
        list.iter().filter(|a| a["autoCover"].is_string()).count()
    );
}
