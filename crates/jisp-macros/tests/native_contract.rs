use std::{fs, path::PathBuf};

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InventoryRow {
    id: String,
    runner: String,
    area: String,
    source_fixture: String,
    backend_obligation: String,
    interpreter_result: String,
    native_status: String,
    native_expectation: String,
    notes: String,
    test_file: String,
    test_name: String,
}

#[test]
fn native_inventory_is_backed_by_fixtures_tests_and_docs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let inventory: Vec<InventoryRow> =
        serde_json::from_str(include_str!("../../../docs/internals/native-support.json"))
            .expect("native support inventory must be valid JSON");
    let docs = fs::read_to_string(root.join("docs/reference/native-rust.md")).unwrap();

    assert!(!inventory.is_empty());
    for heading in [
        "id",
        "source fixture",
        "backend obligation",
        "native expectation",
    ] {
        assert!(
            docs.contains(heading),
            "docs/reference/native-rust.md is missing `{heading}`"
        );
    }

    for row in inventory {
        assert!(
            !row.runner.is_empty(),
            "{} has no conformance runner",
            row.id
        );
        assert!(!row.area.is_empty(), "{} has no area", row.id);
        assert!(
            !row.interpreter_result.is_empty(),
            "{} has no interpreter result",
            row.id
        );
        assert!(
            !row.native_expectation.is_empty(),
            "{} has no native expectation",
            row.id
        );
        assert!(!row.notes.is_empty(), "{} has no notes", row.id);
        match row.backend_obligation.as_str() {
            "supported" => assert_eq!(row.native_status, "supported", "{}", row.id),
            "intentionally-rejected" => assert_eq!(row.native_status, "rejected", "{}", row.id),
            "interpreter-only" => assert_eq!(row.native_status, "not-applicable", "{}", row.id),
            other => panic!("{} has an invalid backend obligation `{other}`", row.id),
        }
        assert!(
            root.join(&row.source_fixture).is_file(),
            "{} fixture is missing",
            row.id
        );
        if row.backend_obligation != "interpreter-only" {
            let test = fs::read_to_string(root.join(&row.test_file)).unwrap();
            assert!(
                test.contains(&format!("fn {}", row.test_name)),
                "{} does not name its owning test {}",
                row.id,
                row.test_name
            );
        }
        assert!(
            row.notes.starts_with("native-only:"),
            "{} must describe native integration coverage",
            row.id
        );
        assert!(
            docs.contains(&format!("| {} |", row.id)),
            "{} is absent from docs/reference/native-rust.md",
            row.id
        );
    }
}

#[path = "support/portable_inventory.rs"]
mod portable_inventory;

#[test]
fn every_portable_test_has_exactly_one_backend_obligation() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = portable_inventory::corpus(&root);
    portable_inventory::validate(&portable_inventory::inventory(), &cases).unwrap();
}

#[test]
fn portable_inventory_rejects_missing_duplicate_and_unknown_ids() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = portable_inventory::corpus(&root);
    let rows = portable_inventory::inventory();
    let mut missing = rows.clone();
    let removed = missing.remove(0);
    let error = portable_inventory::validate(&missing, &cases).unwrap_err();
    assert!(error.contains("unclassified portable tests"));
    assert!(error.contains(&removed.portable_test_id));
    let mut duplicate = rows.clone();
    duplicate.push(rows[0].clone());
    assert!(portable_inventory::validate(&duplicate, &cases)
        .unwrap_err()
        .contains("duplicate portable classification"));
    let mut unknown = rows.clone();
    unknown[0].portable_test_id = "tests/language/missing.lisp::missing".to_owned();
    assert!(portable_inventory::validate(&unknown, &cases)
        .unwrap_err()
        .contains("unknown portable test"));
}

#[test]
fn portable_inventory_requires_rejection_evidence_and_honest_frontend_status() {
    use portable_inventory::Obligation;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = portable_inventory::corpus(&root);
    let mut rows = portable_inventory::inventory();
    let rejection = rows
        .iter_mut()
        .find(|row| row.backend_obligation == Obligation::IntentionallyRejected)
        .unwrap();
    rejection.expected_diagnostic = None;
    assert!(portable_inventory::validate(&rows, &cases)
        .unwrap_err()
        .contains("rejection needs an expected diagnostic"));
    let mut rows = portable_inventory::inventory();
    let frontend = rows
        .iter_mut()
        .find(|row| cases[&row.portable_test_id].source.is_none())
        .unwrap();
    frontend.backend_obligation = Obligation::Supported;
    assert!(portable_inventory::validate(&rows, &cases)
        .unwrap_err()
        .contains("frontend test-error must be interpreter-only"));
}
