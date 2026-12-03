//! The documentation follows `--help` rather than copying it. docs/usage.md's
//! table under `## Options` must list exactly the options `--help` declares,
//! each row in its first cell, and give the default `--help` states as
//! `(default X)`. The README's usage block must be the start of `--help`, up to
//! its first blank line.
use std::{collections::BTreeMap, fs, path::Path, process::Command};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace('\r', "")
}

fn help() -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_mesh2gltf"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().replace('\r', "")
}

/// The long option names in `text`: each `--name`.
fn long_names(text: &str) -> Vec<String> {
    text.match_indices("--")
        .map(|(i, _)| {
            text[i + 2..]
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// The options `--help` declares, with the default it states, if any.
fn help_options(help: &str) -> BTreeMap<String, Option<String>> {
    let mut descriptions: BTreeMap<String, String> = BTreeMap::new();
    let mut current = None;
    for line in help.lines() {
        let trimmed = line.trim_start();
        if line.starts_with(' ') && trimmed.starts_with('-') {
            // The names end where the description starts, after two spaces.
            let (names, description) = trimmed.split_once("  ").unwrap_or((trimmed, ""));
            let name = long_names(names).into_iter().next().expect(line);
            descriptions.insert(name.clone(), description.to_string());
            current = Some(name);
        } else if let (Some(name), false) = (&current, trimmed.is_empty()) {
            let description = descriptions.get_mut(name).unwrap();
            description.push(' ');
            description.push_str(trimmed);
        } else {
            current = None;
        }
    }
    descriptions
        .into_iter()
        .map(|(name, description)| {
            let default = description.split("(default ").nth(1).and_then(|rest| {
                let value = rest.split(')').next().unwrap_or("");
                (!value.is_empty()).then(|| value.to_string())
            });
            (name, default)
        })
        .collect()
}

/// The rows of the table under `## Options`, by long option name.
fn documented_options(page: &str) -> BTreeMap<String, String> {
    let mut rows = BTreeMap::new();
    let mut in_section = false;
    for line in page.lines() {
        if line.starts_with("## ") {
            in_section = line == "## Options";
        } else if in_section && line.starts_with("| `-") {
            let first = line[1..].split('|').next().unwrap();
            for name in long_names(first) {
                rows.insert(name, line.to_string());
            }
        }
    }
    rows
}

#[test]
fn usage_options_match_help() {
    let options = help_options(&help());
    let rows = documented_options(&read("docs/usage.md"));
    assert!(!options.is_empty(), "no options found in --help");
    for (name, default) in &options {
        let row = rows
            .get(name)
            .unwrap_or_else(|| panic!("docs/usage.md has no row for --{name}"));
        if let Some(default) = default {
            assert!(
                row.contains(default.as_str()),
                "docs/usage.md's row for --{name} doesn't give its default, {default}"
            );
        }
    }
    for name in rows.keys() {
        assert!(
            options.contains_key(name),
            "docs/usage.md documents --{name}, which --help doesn't list"
        );
    }
}

#[test]
fn readme_usage_is_the_start_of_help() {
    let help = help();
    let expected = help.split("\n\n").next().unwrap().trim_end();
    let readme = read("README.md");
    let marker = "```console\n$ mesh2gltf --help\n";
    let start = readme
        .find(marker)
        .expect("README has no `$ mesh2gltf --help` block")
        + marker.len();
    let block = readme[start..].split("```").next().unwrap().trim_end();
    assert_eq!(
        block, expected,
        "README's `$ mesh2gltf --help` block is out of date"
    );
}
