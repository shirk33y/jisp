use std::{collections::BTreeMap, fs, path::Path};

use jisp_core::{Node, SourceId, SyntaxParser};
use jisp_syntax_lisp::LispParser;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Obligation {
    Supported,
    IntentionallyRejected,
    InterpreterOnly,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortableRow {
    pub portable_test_id: String,
    pub backend_obligation: Obligation,
    pub reason: String,
    pub expected_diagnostic: Option<String>,
}

pub struct PortableCase {
    // None means a frontend test-error, which is owned by the portable runner.
    pub source: Option<String>,
}

pub fn inventory() -> Vec<PortableRow> {
    serde_json::from_str(include_str!(
        "../../../../docs/internals/portable-native-support.json"
    ))
    .expect("portable native inventory must be valid JSON")
}

pub fn corpus(root: &Path) -> BTreeMap<String, PortableCase> {
    let mut cases = BTreeMap::new();
    let mut paths = fs::read_dir(root.join("tests/language"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "lisp"))
        .collect::<Vec<_>>();
    paths.sort();
    for path in paths {
        let source = fs::read_to_string(&path).unwrap();
        let nodes = LispParser.parse_module(SourceId(0), &source).unwrap();
        let definitions = nodes
            .iter()
            .filter(|node| !is_test(node))
            .map(|node| &source[node.span.start..node.span.end])
            .collect::<Vec<_>>()
            .join("\n");
        for node in nodes.iter().filter(|node| is_test(node)) {
            let items = node.as_form().unwrap();
            let name = items[1].as_string().expect("portable test name");
            let id = format!(
                "{}::{name}",
                path.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            let module = if items[0].as_symbol() == Some("test") {
                assert_eq!(items.len(), 3, "{id}: test expects one assertion");
                let assertion = items[2].as_form().expect("portable assertion");
                assert_eq!(assertion[0].as_symbol(), Some("assert"), "{id}");
                assert_eq!(assertion.len(), 2, "{id}: assert expects one condition");
                let span = assertion[1].span;
                let condition = &source[span.start..span.end];
                Some(format!(
                    "{definitions}\n(export main (fn () {condition}))\n"
                ))
            } else {
                assert_eq!(items.len(), 4, "{id}: test-error expects three arguments");
                None
            };
            assert!(
                cases
                    .insert(id.clone(), PortableCase { source: module })
                    .is_none(),
                "duplicate portable test `{id}`"
            );
        }
    }
    assert!(!cases.is_empty(), "portable test registry is empty");
    cases
}

fn is_test(node: &Node) -> bool {
    matches!(
        node.as_form()
            .and_then(|items| items.first())
            .and_then(Node::as_symbol),
        Some("test" | "test-error")
    )
}

pub fn validate(
    rows: &[PortableRow],
    cases: &BTreeMap<String, PortableCase>,
) -> Result<(), String> {
    let mut seen = std::collections::BTreeSet::new();
    for row in rows {
        let id = &row.portable_test_id;
        let case = cases
            .get(id)
            .ok_or_else(|| format!("unknown portable test `{id}`"))?;
        if !seen.insert(id) {
            return Err(format!("duplicate portable classification `{id}`"));
        }
        if row.reason.trim().is_empty() {
            return Err(format!("{id}: classification needs a reason"));
        }
        if case.source.is_none() && row.backend_obligation != Obligation::InterpreterOnly {
            return Err(format!(
                "{id}: frontend test-error must be interpreter-only"
            ));
        }
        match (row.backend_obligation, row.expected_diagnostic.as_deref()) {
            (Obligation::IntentionallyRejected, Some(message)) if !message.trim().is_empty() => {}
            (Obligation::IntentionallyRejected, _) => {
                return Err(format!("{id}: rejection needs an expected diagnostic"));
            }
            (_, Some(_)) => return Err(format!("{id}: only rejections can expect a diagnostic")),
            _ => {}
        }
    }
    let missing = cases
        .keys()
        .filter(|id| !seen.contains(id))
        .cloned()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(format!(
            "unclassified portable tests:\n{}",
            missing.join("\n")
        ));
    }
    Ok(())
}
