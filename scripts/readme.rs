#!/usr/bin/env -S cargo +nightly -Zscript
---
[package]
name = "readme"
edition = "2024"

[dependencies]
serde_json = "1"
minijinja = { version = "2", features = ["loader", "json"] }

[dev-dependencies]
jsonschema = { version = "0.33", default-features = false }
---
//! Generate or check README.md from tools.json using the Jinja2 template in `template/`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use minijinja::{Environment, Value, path_loader};
use serde_json::Value as Json;

fn repo_root() -> PathBuf {
    // scripts/readme.rs -> repo root
    let mut p = PathBuf::from(file!());
    p.pop();
    p.pop();
    p.canonicalize().unwrap_or_else(|_| std::env::current_dir().unwrap())
}

fn escape_pipe(value: Value) -> String {
    value.as_str().unwrap_or("").replace('|', "\\|")
}

/// 1234 -> 1.2k, rounded down.
fn short(count: u64) -> String {
    for (size, suffix) in [(1_000_000_000, "B"), (1_000_000, "M"), (1_000, "k")] {
        if count >= size {
            return match (count / size, count % size * 10 / size) {
                (whole, 0) => format!("{whole}{suffix}"),
                (whole, tenth) => format!("{whole}.{tenth}{suffix}"),
            };
        }
    }
    count.to_string()
}

fn cell(lines: Vec<String>) -> String {
    if lines.is_empty() { "—".into() } else { lines.join("<br>") }
}

fn metrics(tool: &Value) -> Json {
    serde_json::to_value(tool).map(|tool| tool["metrics"].clone()).unwrap_or_default()
}

fn shared(metrics: &Json) -> &'static str {
    if metrics["shared_repo"] == true { "\\*" } else { "" }
}

fn popularity(tool: Value) -> String {
    let metrics = metrics(&tool);
    let mut lines = Vec::new();
    if let Some(stars) = metrics["stars"].as_u64() {
        lines.push(format!("★ {}{}", short(stars), shared(&metrics)));
    }
    if let Some(downloads) = metrics["downloads"].as_u64() {
        lines.push(format!("↓ {}", short(downloads)));
    }
    cell(lines)
}

fn activity(tool: Value) -> String {
    let metrics = metrics(&tool);
    let mut lines = Vec::new();
    for (field, noun) in [("contributors", "contributor"), ("open_prs", "open PR")] {
        if let Some(count) = metrics[field].as_u64() {
            let plural = if count == 1 { "" } else { "s" };
            lines.push(format!("{} {noun}{plural}{}", short(count), shared(&metrics)));
        }
    }
    cell(lines)
}

fn labels(tool: Value) -> String {
    let metrics = metrics(&tool);
    let license = metrics["license"].as_str().map(str::to_string);
    let labels = metrics["labels"].as_array().into_iter().flatten().filter_map(Json::as_str);
    cell(license.into_iter().chain(labels.map(|label| format!("**{label}**"))).collect())
}

fn environment(template_dir: &Path) -> Environment<'static> {
    let mut env = Environment::new();
    env.set_loader(path_loader(template_dir));
    env.add_filter("escape_pipe", escape_pipe);
    env.add_filter("popularity", popularity);
    env.add_filter("activity", activity);
    env.add_filter("labels", labels);
    env
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let user_args: Vec<&str> = args
        .iter()
        .skip(1)
        .map(String::as_str)
        .filter(|arg| *arg != "--")
        .collect();
    let check = user_args.iter().any(|arg| *arg == "--check");
    if user_args.iter().any(|arg| *arg == "-h" || *arg == "--help") {
        println!("usage: readme [--check]");
        return ExitCode::SUCCESS;
    }
    if user_args.iter().any(|arg| *arg != "--check") {
        eprintln!("error: unknown argument. usage: readme [--check]");
        return ExitCode::FAILURE;
    }

    let root = repo_root();
    let tools_path = root.join("tools.json");
    let template_dir = root.join("template");
    let readme_path = root.join("README.md");

    let raw = match std::fs::read_to_string(&tools_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: reading {}: {e}", tools_path.display());
            return ExitCode::FAILURE;
        }
    };

    let data: Json = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: parsing tools.json: {e}");
            return ExitCode::FAILURE;
        }
    };

    let categories = data
        .get("categories")
        .and_then(Json::as_array)
        .cloned()
        .unwrap_or_default();

    let total_tools: usize = categories
        .iter()
        .map(|c| {
            c.get("tools")
                .and_then(Json::as_object)
                .map_or(0, |m| m.len())
        })
        .sum();

    let env = environment(&template_dir);

    let tmpl = match env.get_template("README.md.j2") {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: loading template: {e}");
            return ExitCode::FAILURE;
        }
    };

    let rendered = match tmpl.render(minijinja::context! {
        categories => Value::from_serialize(&categories),
        total_tools => total_tools,
    }) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: rendering template: {e}");
            return ExitCode::FAILURE;
        }
    };

    if check {
        let current = match std::fs::read_to_string(&readme_path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error: reading {}: {e}", readme_path.display());
                return ExitCode::FAILURE;
            }
        };
        if current == rendered {
            println!("README.md is up to date.");
            return ExitCode::SUCCESS;
        }
        eprintln!(
            "error: README.md is stale. Run `cargo +nightly -Zscript scripts/readme.rs` and commit the result."
        );
        return ExitCode::FAILURE;
    }

    if let Err(e) = std::fs::write(&readme_path, rendered) {
        eprintln!("error: writing README.md: {e}");
        return ExitCode::FAILURE;
    }

    println!("Successfully generated README at {}", readme_path.display());
    ExitCode::SUCCESS
}

/// Every awesome list must render the shared test case to the same table.
#[cfg(test)]
mod tests {
    use super::*;

    fn read(path: &str) -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        std::fs::read_to_string(root.join(path)).unwrap()
    }

    fn json(path: &str) -> Json {
        serde_json::from_str(&read(path)).unwrap()
    }

    #[test]
    fn table_matches_the_other_lists() {
        let env = environment(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../template"));
        let categories = &json("tests/shared/fixture.json")["categories"];
        let page = env
            .get_template("README.md.j2")
            .unwrap()
            .render(minijinja::context! { categories, total_tools => 4 })
            .unwrap();
        assert!(page.contains(&read("tests/shared/fixture.md")), "{page}");
    }

    #[test]
    fn catalog_follows_the_shared_schema() {
        let schema = jsonschema::validator_for(&json("tests/shared/tools.schema.json")).unwrap();
        let catalog = json("tools.json");
        let errors: Vec<String> = schema.iter_errors(&catalog).map(|e| e.to_string()).collect();
        assert!(errors.is_empty(), "{errors:?}");
    }
}
