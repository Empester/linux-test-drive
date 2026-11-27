//! Hits the real GitHub release. Run with: cargo test -p td3-core --test live -- --ignored
use td3_core::{net, Paths};

#[test]
#[ignore]
fn release_manifests_and_update_check() {
    let d = tempfile::tempdir().unwrap();
    let p = Paths { exe_dir: d.path().join("exe"), data_dir: d.path().join("data") };
    let info = net::check_db_update(&p).unwrap().expect("no shipped db, so any release is newer");
    assert!(info.url.ends_with("TestDrive3-Database.zip"));
    let dir = net::install_db_update(&p, &info, false).unwrap();
    assert!(dir.join("manifest.json").is_file() && dir.join("ground.json").is_file());
    assert_eq!(net::find_database(&p).unwrap(), dir);
    assert!(net::check_db_update(&p).unwrap().is_none(), "installed db must not be offered again");
    assert!(net::check_dev_db_update(&p).unwrap().is_some());
    // nothing is published on this project's own releases yet, so there is no newer app
    assert!(net::check_app_update("1.0.0").unwrap().is_none());
}
