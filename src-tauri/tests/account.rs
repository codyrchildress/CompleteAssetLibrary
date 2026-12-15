#[path = "../src/catalog.rs"]
#[allow(dead_code)]
mod catalog;
#[path = "../src/unity.rs"]
mod unity;
use serde_json::json;
use std::fs;
#[test]
fn account_and_local_records_share_one_card() {
    let home = std::env::temp_dir().join(format!("cal-unity-test-{}", catalog::now()));
    let mut db = catalog::open(&home).unwrap();
    let page = home.join("library.mhtml");
    let row = |id| {
        format!(
            r#"<div data-test="asset-item-{id}"><a href="https://assetstore.unity.com/publishers/8">Studio</a><div data-test="package-name">River &amp; Bay {id}</div><div><strong>Purchase date</strong>: Mar 2, 2026</div><div><div>Nature</div><button aria-label="remove_archived_tag"></button><button aria-label="Edit label"></button></div><span>Version: 2.0</span></div>"#
        )
    };
    let body=format!("Content-Type: multipart/related; boundary=abc\r\n\r\n--abc\r\nContent-Type: text/html\r\nContent-Location: https://assetstore.unity.com/account/assets\r\n\r\n<html>{}{}</html>\r\n--abc--\r\n",row(123),row(456));
    fs::write(&page, &body).unwrap();
    let bad = home.join("bad.mhtml");
    fs::write(&bad, body.replace("assetstore.unity.com", "example.org")).unwrap();
    assert!(unity::import(&home, &mut db, &[page.clone(), bad]).is_err());
    assert!(catalog::records(&db).unwrap().is_empty());
    db.execute("INSERT INTO roots VALUES ('fixture',1)", [])
        .unwrap();
    let file = |id| {
        json!({"productId":id,"added":2,"name":"River","path":"R.unitypackage","kind":"Environment","tags":["3D"]}).to_string()
    };
    db.execute(
        "INSERT INTO records(id,root,data) VALUES('a','fixture',?1)",
        [file("123")],
    )
    .unwrap();
    catalog::edit(
        &mut db,
        "a",
        json!({"star":true,"notes":"Keep","collections":["World"]}),
    )
    .unwrap();
    let result = unity::import(&home, &mut db, &[page.clone(), page.clone()]).unwrap();
    assert_eq!(result["duplicates"], 2);
    assert_eq!(result["linked"], 1);
    assert_eq!(result["added"], 1);
    let a = catalog::records(&db).unwrap();
    assert_eq!(a.len(), 2);
    let linked = a.iter().find(|v| v["productId"] == "123").unwrap();
    assert_eq!(linked["name"], "River & Bay 123");
    assert_eq!(linked["purchaseDate"], "Mar 2, 2026");
    assert_eq!(linked["storeVersion"], "2.0");
    assert_eq!(linked["tags"], json!(["Nature", "3D"]));
    assert_eq!(linked["star"], true);
    assert_eq!(linked["unityHidden"], true);
    assert_eq!(linked["added"], 2);
    catalog::edit(&mut db, "unity:123", json!({"notes":"Updated"})).unwrap();
    db.execute(
        "INSERT INTO records(id,root,data) VALUES('b','fixture',?1)",
        [file("456")],
    )
    .unwrap();
    assert_eq!(catalog::records(&db).unwrap().len(), 2);
    assert_eq!(unity::import(&home, &mut db, &[page]).unwrap()["added"], 0);
    catalog::edit(
        &mut db,
        "unity:123",
        json!({"kind":"UI","tags":["Personal"]}),
    )
    .unwrap();
    db.execute("DELETE FROM roots", []).unwrap();
    let a = catalog::records(&db).unwrap();
    assert_eq!(a.len(), 2);
    assert!(a.iter().all(|v| v["path"].is_null()));
    assert!(a
        .iter()
        .any(|v| v["notes"] == "Updated" && v["star"] == true));
    let edited = a.iter().find(|v| v["productId"] == "123").unwrap();
    assert_eq!(edited["kind"], "UI");
    assert_eq!(edited["typeBasis"], "Manual");
    assert_eq!(edited["tags"], json!(["Personal"]));
    assert_eq!(edited["suggestedTags"], json!([]));
    catalog::edit(&mut db, "unity:123", json!({"kind":null})).unwrap();
    let reset = catalog::records(&db)
        .unwrap()
        .into_iter()
        .find(|v| v["productId"] == "123")
        .unwrap();
    assert_eq!(reset["typeBasis"], "Needs review");
    assert_eq!(reset["tags"], json!(["Personal"]));
    assert_eq!(reset["notes"], "Updated");
    drop(db);
    fs::remove_dir_all(home).unwrap();
}
