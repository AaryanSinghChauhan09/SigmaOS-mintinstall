use std::fs;
use std::path::Path;

use sigmaos_mintinstall_lib::{
    parse_catalog, plan_action, plan_local_package, search_catalog, validate_app_id,
    validate_safe_path, MintInstallError, PackageBackend,
};

const CATALOG: &str = "\
sigmaos-office|SigmaOS Office|deb|office|2.4.0|true|Offline office suite\n\
org.sigmaos.Writer|SigmaOS Writer|flatpak|office|1.2.0|false|Community document editor\n\
org.sigmaos.Media|SigmaOS Media|flatpak|multimedia|3.0.1|true|Verified media player\n";

#[test]
fn parse_and_search_ranks_verified_entries_first() {
    // Arrange
    let entries = parse_catalog(CATALOG).expect("valid catalog");

    // Act
    let office = search_catalog(&entries, None, Some("office"), None);
    let flatpaks = search_catalog(&entries, None, None, Some(PackageBackend::Flatpak));

    // Assert
    assert_eq!(office.len(), 2);
    assert!(office[0].verified);
    assert_eq!(office[0].id, "sigmaos-office");
    assert_eq!(flatpaks.len(), 2);
}

#[test]
fn validate_app_id_rejects_malformed_and_traversal() {
    // Arrange & Act
    let bad_deb = validate_app_id("Bad_Pkg", PackageBackend::Deb);
    let bad_flatpak = validate_app_id("notreverse", PackageBackend::Flatpak);
    let bad_path = validate_safe_path(Path::new("../catalog.txt"));

    // Assert
    assert!(matches!(bad_deb, Err(MintInstallError::InvalidId(_))));
    assert!(matches!(bad_flatpak, Err(MintInstallError::InvalidId(_))));
    assert!(matches!(bad_path, Err(MintInstallError::UnsafePath(_))));
}

#[test]
fn plan_action_respects_dry_run_and_writes_audit_on_apply() {
    // Arrange
    let entries = parse_catalog(CATALOG).expect("valid catalog");
    let log_path = std::env::temp_dir().join("sigmaos_mintinstall_audit.log");
    let _ = fs::remove_file(&log_path);

    // Act
    let dry = plan_action(&entries, "org.sigmaos.Media", true, true, Some(&log_path))
        .expect("dry plan succeeds");
    let exists_dry = log_path.exists();
    let applied = plan_action(&entries, "org.sigmaos.Media", false, false, Some(&log_path))
        .expect("apply plan succeeds");
    let exists_apply = log_path.exists();
    let _ = fs::remove_file(&log_path);

    // Assert
    assert!(dry.dry_run);
    assert_eq!(dry.command[0], "flatpak");
    assert!(!exists_dry);
    assert!(!applied.dry_run);
    assert_eq!(applied.action, "remove");
    assert!(exists_apply);
}

#[test]
fn unknown_catalog_entry_returns_not_found() {
    // Arrange
    let entries = parse_catalog(CATALOG).expect("valid catalog");

    // Act
    let err = plan_action(&entries, "nonexistent-pkg", true, true, None)
        .expect_err("unknown id must fail");

    // Assert
    assert_eq!(err, MintInstallError::NotFound("nonexistent-pkg".into()));
}

#[test]
fn plan_local_package_handles_deb_and_flatpakref() {
    // Arrange
    let root = std::env::temp_dir().join("sigmaos_mintinstall_local_test");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create temp dir");
    let deb_file = root.join("hello_1.0_amd64.deb");
    let ref_file = root.join("app.flatpakref");
    let bad_file = root.join("archive.tar.gz");
    fs::write(&deb_file, b"deb").expect("write deb");
    fs::write(&ref_file, b"ref").expect("write flatpakref");
    fs::write(&bad_file, b"tar").expect("write bad");

    // Act
    let deb_plan = plan_local_package(&deb_file, true).expect("deb local plan succeeds");
    let ref_plan = plan_local_package(&ref_file, true).expect("flatpakref local plan succeeds");
    let bad_err = plan_local_package(&bad_file, true).expect_err("unsupported ext must fail");
    let _ = fs::remove_dir_all(&root);

    // Assert
    assert_eq!(deb_plan.backend, PackageBackend::Deb);
    assert_eq!(deb_plan.action, "install-local");
    assert_eq!(ref_plan.backend, PackageBackend::Flatpak);
    assert!(matches!(bad_err, MintInstallError::CatalogParse(_)));
}
