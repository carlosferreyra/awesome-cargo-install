#!/usr/bin/env -S cargo +nightly -Zscript
---
[package]
name = "actions_summary"
edition = "2024"

[dependencies]
serde_json = "1"

[dev-dependencies]
tempfile = "3"
---
//! Write a compact Actions summary from step outcomes and existing reports.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use serde_json::Value as Json;

fn checks(kind: &str) -> Option<&'static [(&'static str, &'static str)]> {
    Some(match kind {
        "catalog" => &[
            ("Catalog", "CATALOG_STATUS"),
            ("Regression tests", "TESTS_STATUS"),
            ("README freshness", "README_STATUS"),
        ],
        "installs" => &[("Catalog", "CATALOG_STATUS"), ("Install validation", "INSTALLS_STATUS")],
        "sync" => &[
            ("Catalog before sync", "BEFORE_STATUS"),
            ("Registry fetch", "METADATA_STATUS"),
            ("Catalog after sync", "AFTER_STATUS"),
            ("README", "README_STATUS"),
            ("Patch", "PATCH_STATUS"),
        ],
        _ => return None,
    })
}

/// Number of tools and categories.
fn catalog_counts(raw: &str) -> Option<(usize, usize)> {
    let data: Json = serde_json::from_str(raw).ok()?;
    let categories = data["categories"].as_array()?;
    let tools = categories
        .iter()
        .map(|category| Some(category["tools"].as_object()?.len()))
        .sum::<Option<usize>>()?;
    Some((tools, categories.len()))
}

/// Passed and failed counts from "Results: 4 passed, 1 failed".
fn install_counts(log: &str) -> Option<(u32, u32)> {
    log.split("Results: ").skip(1).find_map(|rest| {
        let (passed, rest) = rest.split_once(" passed, ")?;
        let (failed, _) = rest.split_once(" failed")?;
        Some((passed.parse().ok()?, failed.parse().ok()?))
    })
}

fn failure_details(report: &str) -> Option<Vec<String>> {
    let failures: Json = serde_json::from_str(report).ok()?;
    failures
        .as_array()?
        .iter()
        .map(|item| Some(format!("- `{}`: {}", item["package"].as_str()?, item["reason"].as_str()?)))
        .collect()
}

fn summary(kind: &str, directory: &Path, env: impl Fn(&str) -> Option<String>) -> Option<String> {
    let checks = checks(kind)?;
    let read = |name| {
        let bytes = std::fs::read(directory.join(name)).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    };
    let status = env("JOB_STATUS");
    let title = kind[..1].to_uppercase() + &kind[1..];
    let mut lines = vec![format!("## {title}: {}", status.as_deref().unwrap_or("unknown")), String::new()];
    let mut add = |text: &str| lines.push(text.to_string());

    if let Some(raw) = read("tools.json") {
        match catalog_counts(&raw) {
            Some((tools, categories)) => {
                add(&format!("Catalog: **{tools} tools**, **{categories} categories**."));
            }
            None => add("Catalog counts unavailable; see the validation log."),
        }
        add("");
    }
    add("| Check | Result |");
    add("|:--|:--|");
    for (label, key) in checks {
        let result = env(key).filter(|result| !result.is_empty());
        add(&format!("| {label} | {} |", result.as_deref().unwrap_or("not run")));
    }

    if let Some(log) = read("install.log").filter(|_| kind == "installs") {
        let no_tools = log.contains("No new tools");
        if no_tools {
            add("\nNo new tools selected; no installation checks were performed.");
        }
        add("");
        match install_counts(&log) {
            Some((passed, failed)) => add(&format!("Installs: **{passed} passed**, **{failed} failed**.")),
            None if no_tools => add("No new tools selected."),
            None => add("Install validation did not produce a final count; see the job log."),
        }
        if let Some(report) = read("output.log") {
            match failure_details(&report) {
                Some(details) => {
                    add("\nFailures:");
                    details.iter().for_each(|detail| add(detail));
                }
                None => add("\nFailure report is incomplete or malformed; see the job log and artifact."),
            }
        }
    }
    if kind == "sync" {
        add("");
        add(match (env("CHANGED").as_deref(), env("PATCH_STATUS").as_deref()) {
            (Some("true"), _) => "Prepared updated metadata for the sync pull request.",
            (_, Some("success")) => "No changes to publish.",
            _ => "No update was prepared.",
        });
    }
    if status.as_deref() == Some("failure") {
        add("\nSee the job logs and failure artifact for details.");
    }
    Some(lines.join("\n") + "\n")
}

fn main() -> ExitCode {
    let kind = std::env::args().skip(1).find(|arg| arg != "--").unwrap_or_default();
    let Some(text) = summary(&kind, Path::new("."), |key| std::env::var(key).ok()) else {
        eprintln!("usage: actions_summary <catalog|installs|sync>");
        return ExitCode::FAILURE;
    };
    let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY") else {
        eprintln!("error: GITHUB_STEP_SUMMARY is not set");
        return ExitCode::FAILURE;
    };
    let written = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(text.as_bytes()));
    if let Err(e) = written {
        eprintln!("error: writing the summary: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Summaries must stay useful, and never claim success, when reports are incomplete.
#[cfg(test)]
mod tests {
    use super::*;

    fn summarize(kind: &str, files: &[(&str, &str)], env: &[(&str, &str)]) -> String {
        let directory = tempfile::tempdir().unwrap();
        for (name, text) in files {
            std::fs::write(directory.path().join(name), text).unwrap();
        }
        let lookup = |key: &str| env.iter().find(|(name, _)| *name == key).map(|(_, value)| value.to_string());
        summary(kind, directory.path(), lookup).unwrap()
    }

    #[test]
    fn invalid_catalog_does_not_claim_unrun_checks_passed() {
        let env = [("JOB_STATUS", "failure"), ("CATALOG_STATUS", "failure")];
        let text = summarize("catalog", &[("tools.json", "{")], &env);
        assert!(text.contains("counts unavailable"));
        assert!(text.contains("| Catalog | failure |"));
        assert!(text.contains("| Regression tests | not run |"));
        assert!(text.contains("| README freshness | not run |"));
    }

    #[test]
    fn install_counts_and_failures_are_kept() {
        let files = [
            ("install.log", "Results: 4 passed, 1 failed\n"),
            ("output.log", r#"[{"package": "fixture", "reason": "wrong_binary"}]"#),
        ];
        let text = summarize("installs", &files, &[("JOB_STATUS", "failure")]);
        assert!(text.contains("**4 passed**, **1 failed**"));
        assert!(text.contains("`fixture`: wrong_binary"));
    }

    #[test]
    fn partial_install_log_is_not_a_success() {
        let env = [("JOB_STATUS", "failure"), ("INSTALLS_STATUS", "failure")];
        let text = summarize("installs", &[("install.log", "Testing 3 tool(s)...")], &env);
        assert!(text.contains("did not produce a final count"));
        assert!(text.contains("| Install validation | failure |"));
    }

    #[test]
    fn malformed_failure_report_does_not_hide_the_original_failure() {
        for report in ["{", "{}", "[{}]", "[null]"] {
            let files = [("output.log", report), ("install.log", "Results: 2 passed, 1 failed")];
            let text = summarize("installs", &files, &[("JOB_STATUS", "failure")]);
            assert!(text.contains("malformed"), "{report}");
            assert!(text.contains("**1 failed**"), "{report}");
        }
    }

    #[test]
    fn no_added_tools_is_explicitly_reported() {
        let env = [("JOB_STATUS", "success"), ("INSTALLS_STATUS", "success")];
        let text = summarize("installs", &[("install.log", "No new tools to test.")], &env);
        assert!(text.contains("No new tools"));
    }

    #[test]
    fn sync_without_changes_says_so() {
        let env = [("JOB_STATUS", "success"), ("PATCH_STATUS", "success")];
        assert!(summarize("sync", &[], &env).contains("No changes to publish."));
    }
}
