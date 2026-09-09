use std::{env, fs, path::PathBuf, process::Command};

use jisp::jisp_eval::Value;
use serde_json::Value as Json;

#[path = "support/portable_inventory.rs"]
mod portable_inventory;
use portable_inventory::{corpus, inventory, validate, Obligation};

#[test]
fn canonical_portable_programs_meet_their_native_obligations() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let cases = corpus(&root);
    let rows = inventory();
    validate(&rows, &cases).unwrap();
    let directory = root.join("target/portable-native-conformance");
    fs::create_dir_all(directory.join("src")).unwrap();
    let macros = root.join("crates/jisp-macros");
    fs::write(directory.join("Cargo.toml"), format!(
        "[workspace]\n[package]\nname = \"jisp-portable-native\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[dependencies]\njisp-macros = {{ path = {macros:?} }}\nnum-bigint = \"0.4\"\nindexmap = \"2\"\n"
    )).unwrap();

    let mut supported = String::new();
    let mut assertions = String::new();
    let mut rejected = String::new();
    let mut expected_errors = vec![];
    for (index, row) in rows.iter().enumerate() {
        let id = &row.portable_test_id;
        let Some(source) = &cases[id].source else {
            continue;
        };
        let file = directory.join(format!("case-{index}.lisp"));
        fs::write(&file, source).unwrap();
        let interpreted = jisp::run_main(&file, source)
            .unwrap_or_else(|error| panic!("{id}: interpreter failed: {error}"));
        assert!(
            matches!(interpreted, Value::Bool(true)),
            "{id}: expected true, got {interpreted:?}"
        );
        let module = format!("mod case_{index} {{ jisp_macros::lisp_file!({file:?}); }}\n");
        match row.backend_obligation {
            Obligation::Supported => {
                supported.push_str(&module);
                assertions.push_str(&format!(
                    "assert!(case_{index}::main(), \"{{}}\", {id:?});\n"
                ));
            }
            Obligation::IntentionallyRejected => {
                rejected.push_str(&module);
                expected_errors.push((id, file, row.expected_diagnostic.as_deref().unwrap()));
            }
            Obligation::InterpreterOnly => {}
        }
    }
    assert!(
        !assertions.is_empty(),
        "the native corpus has no supported programs"
    );
    fs::write(
        directory.join("src/main.rs"),
        format!("{supported}\nfn main() {{\n{assertions}}}\n"),
    )
    .unwrap();
    let output = cargo(&root, &directory, "run");
    assert!(
        output.status.success(),
        "native portable execution failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(
        !expected_errors.is_empty(),
        "the native corpus has no rejection programs"
    );
    fs::write(
        directory.join("src/main.rs"),
        format!("{rejected}\nfn main() {{}}\n"),
    )
    .unwrap();
    let output = cargo(&root, &directory, "check");
    assert!(
        !output.status.success(),
        "native rejections unexpectedly compiled"
    );
    let messages = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<Json>(line).ok())
        .filter(|message| {
            message["reason"] == "compiler-message" && message["message"]["level"] == "error"
        })
        .map(|message| message["message"]["message"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    for (id, file, expected) in expected_errors {
        assert!(
            messages.iter().any(|message| message
                .contains("failed to generate native Rust for Jisp source")
                && message.contains(&file.display().to_string())
                && message.contains(expected)),
            "{id}: missing source-specific rejection `{expected}`:\n{messages:#?}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn cargo(
    root: &std::path::Path,
    directory: &std::path::Path,
    action: &str,
) -> std::process::Output {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(directory)
        .env("CARGO_TARGET_DIR", root.join("target"))
        .args([action, "--offline", "--quiet", "--message-format=json"])
        .output()
        .unwrap()
}
