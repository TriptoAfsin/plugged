// SPDX-License-Identifier: AGPL-3.0-or-later

//! F65: check every platform's call sites against the actual Fluent resources.

use super::*;
use fluent_syntax::ast::Entry;
use proc_macro2::{TokenStream, TokenTree as Token};
use std::{collections::BTreeSet, fs, path::Path};

fn check_message(bundle: &Bundle, id: &str, args: &[String]) {
    let pattern = bundle
        .get_message(id)
        .and_then(|m| m.value())
        .unwrap_or_else(|| panic!("Missing {id} in {:?}", bundle.locales));
    if args.is_empty() {
        assert!(
            matches!(
                pattern.elements.as_slice(),
                [PatternElement::TextElement { .. }]
            ),
            "{id} must be a plain label"
        );
        return;
    }
    for count in [0, 1, 2] {
        let mut values = FluentArgs::new();
        for name in args {
            if name == "device" {
                values.set("device", "Sam’s phone");
            } else {
                values.set(name.as_str(), count);
            }
        }
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, Some(&values), &mut errors);
        assert!(
            errors.is_empty(),
            "{id} in {:?}: {errors:?}",
            bundle.locales
        );
        // copy_title replaces this prefix before a user pastes an issue into a search engine.
        if values.get("device").is_some() {
            assert!(
                text.starts_with("Sam’s phone") && text.matches("Sam’s phone").count() == 1,
                "{id}"
            );
        }
    }
}

fn check_calls(src: TokenStream, path: &Path, bundles: &[Bundle]) {
    let tokens: Vec<_> = src.into_iter().collect();
    for (i, token) in tokens.iter().enumerate() {
        // Catch prose built outside the view, e.g. a driver package's usage().
        if let Token::Literal(lit) = token {
            let raw = lit.to_string();
            let s = raw.trim_matches('"');
            if s.starts_with(char::is_uppercase)
                && s.split_whitespace().count() >= 4
                && s.split_whitespace()
                    .filter(|w| w.starts_with(char::is_lowercase))
                    .count()
                    >= 2
            {
                panic!("{}: move {raw} to the Fluent catalog", path.display());
            }
        }
        let Token::Group(group) = token else { continue };
        match &tokens[..i] {
            [.., Token::Punct(p)] if p.as_char() == '#' => continue, // Includes doc comments.
            [.., Token::Ident(m), Token::Ident(t)] if m == "mod" && t == "tests" => continue,
            _ => {}
        }
        check_calls(group.stream(), path, bundles);
        if group.delimiter() != proc_macro2::Delimiter::Parenthesis {
            continue;
        }
        let name = match &tokens[..i] {
            [.., Token::Ident(name)] => name.to_string(),
            [.., Token::Ident(name), Token::Punct(p)] if p.as_char() == '!' => name.to_string(),
            _ => continue,
        };
        let params: Vec<_> = group.stream().into_iter().collect();
        let arg = if name == "tip" { 2 } else { 0 };
        let Some(Token::Literal(lit)) = params.get(arg) else {
            continue;
        };
        let raw = lit.to_string();
        let Some(id) = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else {
            continue;
        };
        match name.as_str() {
            "tr" | "msg" => {
                let args: Vec<_> = params
                    .windows(2)
                    .filter_map(|pair| match pair {
                        [Token::Ident(key), Token::Punct(eq)] if eq.as_char() == '=' => {
                            Some(key.to_string())
                        }
                        _ => None,
                    })
                    .collect();
                for bundle in bundles {
                    check_message(bundle, id, &args);
                }
            }
            "child" | "tip" | "line" | "line_w" | "heading" | "item" | "action" | "tooltip"
                if id.chars().any(char::is_alphabetic)
                    && !matches!(id, "Plugged" | "CPU" | "SATA" | "Esc") =>
            {
                panic!(
                    "{}: move {raw} in {name} to the Fluent catalog",
                    path.display()
                )
            }
            _ => {}
        }
    }
}

fn check_dir(dir: &Path, bundles: &[Bundle]) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check_dir(&path, bundles);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let src = fs::read_to_string(&path).unwrap();
            check_calls(src.parse().unwrap(), &path, bundles);
        }
    }
}

#[test]
#[should_panic(expected = "to the Fluent catalog")]
fn rejects_a_sentence_built_outside_a_view() {
    check_calls(
        r#"format!("In use by {} devices", n)"#.parse().unwrap(),
        Path::new("usage.rs"),
        &[],
    );
}

#[test]
fn catalogs_match_desktop_messages() {
    let mut bundles = Vec::new();
    let mut english = BTreeSet::new();
    for &(tag, src) in CATALOGS {
        let resource =
            FluentResource::try_new(src.to_owned()).unwrap_or_else(|(_, e)| panic!("{tag}: {e:?}"));
        let ids = resource
            .entries()
            .filter_map(|entry| match entry {
                Entry::Message(m) => Some(m.id.name.to_string()),
                _ => None,
            })
            .collect();
        if tag == ENGLISH.0 {
            english = ids;
        } else {
            assert_eq!(english, ids, "{tag}");
        }
        let mut catalog = Bundle::new_concurrent(convert_vec_str_to_langids_lossy([tag]));
        catalog.set_use_isolating(false);
        catalog.add_resource(resource).unwrap();
        // KPI tiles dispatch clicks on stable IDs and look up the label at render time.
        for id in [
            "language-name",
            "devices",
            "full-speed",
            "slow-links",
            "dropouts",
            "drivers",
        ] {
            check_message(&catalog, id, &[]);
        }
        bundles.push(catalog);
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for name in ["plugged", "plugged-core", "plugged-probe", "plugged-remote"] {
        check_dir(&crates.join(name).join("src"), &bundles);
    }
    let cli = crates.join("plugged-cli/src/remote.rs");
    check_calls(
        fs::read_to_string(&cli).unwrap().parse().unwrap(),
        &cli,
        &bundles,
    );
}
