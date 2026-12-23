#!/usr/bin/env -S cargo +nightly -Zscript
---
[package]
name = "metrics"
edition = "2024"

[dependencies]
chrono = "0.4"
regex = "1"
serde_json = { version = "1", features = ["preserve_order"] }
ureq = { version = "2", features = ["json"] }
---
//! Collect the shared awesome-list indicators and store them in tools.json.
//!
//! Values that can't be fetched keep their previous value. The run fails only
//! when a whole source returns nothing. Needs GH_TOKEN.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

use chrono::{Days, NaiveDate, Utc};
use regex::Regex;
use serde_json::{Map, Value as Json, json};

const USER_AGENT: &str = "awesome-list-metrics";
const NEW_DAYS: i64 = 90;
const QUIET_DAYS: i64 = 365;
const FIELDS: [&str; 6] =
    ["first_release", "downloads", "license", "stars", "contributors", "open_prs"];
const REPO_QUERY: &str = "
fragment f on Repository {
  nameWithOwner stargazerCount isArchived
  licenseInfo { spdxId }
  pullRequests(states: OPEN) { totalCount }
}";

struct Source {
    repo: String,
    archived: bool,
    metrics: Map<String, Json>,
}

fn repo_root() -> PathBuf {
    let mut p = PathBuf::from(file!());
    p.pop();
    p.pop();
    p.canonicalize().unwrap_or_else(|_| std::env::current_dir().unwrap())
}

fn find_repo(links: &[Option<&str>]) -> Option<String> {
    let pattern = Regex::new(r"github\.com[/:]([\w.-]+)/([\w.-]+)").unwrap();
    links.iter().flatten().find_map(|link| {
        let found = pattern.captures(link)?;
        if ["sponsors", "orgs", "users"].contains(&&found[1]) {
            return None;
        }
        Some(format!("{}/{}", &found[1], found[2].trim_end_matches(".git")))
    })
}

fn labels(first: Option<&str>, last: Option<&str>, archived: bool, today: NaiveDate) -> Vec<&'static str> {
    let age = |date: Option<&str>| {
        let date = date?.parse::<NaiveDate>().ok()?;
        Some((today - date).num_days())
    };
    let mut result = Vec::new();
    if age(first).is_some_and(|days| days < NEW_DAYS) {
        result.push("New");
    }
    if age(last).is_some_and(|days| days > QUIET_DAYS) {
        result.push("Quiet");
    }
    if archived {
        result.push("Archived");
    }
    result
}

/// Total downloads since `start`, across all versions.
fn downloads_since(body: &Json, start: &str) -> u64 {
    ["/version_downloads", "/meta/extra_downloads"]
        .iter()
        .filter_map(|path| body.pointer(path)?.as_array())
        .flatten()
        .filter(|day| day["date"].as_str().is_some_and(|date| date >= start))
        .filter_map(|day| day["downloads"].as_u64())
        .sum()
}

fn get(url: &str, token: Option<&str>) -> Option<ureq::Response> {
    for attempt in 1..=4 {
        let mut request =
            ureq::get(url).set("User-Agent", USER_AGENT).timeout(Duration::from_secs(20));
        if let Some(token) = token {
            request = request.set("Authorization", &format!("Bearer {token}"));
        }
        match request.call() {
            Ok(response) => return Some(response),
            Err(ureq::Error::Status(429, _)) => sleep(Duration::from_secs(15 * attempt)),
            Err(e) => {
                eprintln!("WARN  {url}: {e}");
                return None;
            }
        }
    }
    eprintln!("WARN  {url}: still rate limited");
    None
}

/// crates.io asks automated clients to send at most one request per second.
fn crates_io(path: &str) -> Option<Json> {
    sleep(Duration::from_secs(1));
    get(&format!("https://crates.io/api/v1/crates/{path}"), None)?.into_json().ok()
}

fn registry(name: &str, tool: &Json) -> Option<(Map<String, Json>, Option<String>)> {
    let info = crates_io(name)?;
    let krate = &info["crate"];
    let mut found = Map::new();
    if let Some(date) = krate["created_at"].as_str().and_then(|date| date.get(..10)) {
        found.insert("first_release".into(), json!(date));
    }
    if let Some(license) = info.pointer("/versions/0/license").and_then(Json::as_str) {
        // Older crates write "MIT/Apache-2.0" instead of "MIT OR Apache-2.0".
        found.insert("license".into(), json!(license.replace('/', " OR ")));
    }
    let start = (Utc::now().date_naive() - Days::new(30)).to_string();
    if let Some(body) = crates_io(&format!("{name}/downloads")) {
        found.insert("downloads".into(), json!(downloads_since(&body, &start)));
    }
    let repo = tool["repo"].as_str().map(str::to_string).or_else(|| {
        find_repo(&[tool["url"].as_str(), krate["repository"].as_str(), krate["homepage"].as_str()])
    });
    Some((found, repo))
}

fn github(repos: &[String], token: &str) -> Result<BTreeMap<String, Source>, String> {
    let mut found = BTreeMap::new();
    for batch in repos.chunks(50) {
        let parts: String = batch
            .iter()
            .enumerate()
            .filter_map(|(i, repo)| {
                let (owner, name) = repo.split_once('/')?;
                Some(format!("r{i}: repository(owner: \"{owner}\", name: \"{name}\") {{ ...f }} "))
            })
            .collect();
        let body: Json = ureq::post("https://api.github.com/graphql")
            .set("User-Agent", USER_AGENT)
            .set("Authorization", &format!("Bearer {token}"))
            .send_json(json!({ "query": format!("{{ {parts} }} {REPO_QUERY}") }))
            .map_err(|e| e.to_string())?
            .into_json()
            .map_err(|e| e.to_string())?;
        for (i, repo) in batch.iter().enumerate() {
            let node = &body["data"][format!("r{i}")];
            let Some(name) = node["nameWithOwner"].as_str() else {
                eprintln!("WARN  {repo}: not found on GitHub");
                continue;
            };
            let mut metrics = Map::new();
            metrics.insert("stars".into(), node["stargazerCount"].clone());
            metrics.insert("open_prs".into(), node["pullRequests"]["totalCount"].clone());
            if let Some(spdx) = node["licenseInfo"]["spdxId"].as_str().filter(|id| *id != "NOASSERTION") {
                metrics.insert("license".into(), json!(spdx));
            }
            let archived = node["isArchived"] == true;
            found.insert(repo.clone(), Source { repo: name.into(), archived, metrics });
        }
    }
    Ok(found)
}

fn contributors(repo: &str, token: &str) -> Option<u64> {
    let url = format!("https://api.github.com/repos/{repo}/contributors?per_page=1&anon=1");
    let response = get(&url, Some(token))?;
    let last = Regex::new(r#"[?&]page=(\d+)[^>]*>; rel="last""#).unwrap();
    if let Some(found) = response.header("link").and_then(|link| last.captures(link)) {
        return found[1].parse().ok();
    }
    Some(response.into_json::<Json>().ok()?.as_array()?.len() as u64)
}

fn run() -> Result<bool, String> {
    let token = std::env::var("GH_TOKEN").map_err(|_| "GH_TOKEN is not set")?;
    let path = repo_root().join("tools.json");
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("reading tools.json: {e}"))?;
    let mut data: Json = serde_json::from_str(&raw).map_err(|e| format!("parsing tools.json: {e}"))?;
    let categories = data["categories"].as_array_mut().ok_or("missing categories")?;
    let mut tools: Vec<(&String, &mut Json)> = categories
        .iter_mut()
        .filter_map(|category| category["tools"].as_object_mut())
        .flatten()
        .filter(|(_, tool)| tool["crates_io"] != false)
        .collect();

    let mut crates = BTreeMap::new();
    let mut failures = 0;
    for (name, tool) in &tools {
        // Stop during an outage instead of using up the job's time limit.
        if failures == 3 {
            eprintln!("WARN  crates.io: giving up after 3 failures in a row");
            break;
        }
        match registry(name, tool) {
            Some(found) => {
                failures = 0;
                crates.insert(name.to_string(), found);
            }
            None => failures += 1,
        }
    }
    let repos: BTreeSet<String> = crates.values().filter_map(|(_, repo)| repo.clone()).collect();
    let mut hosted = github(&Vec::from_iter(repos), &token)?;
    let people: BTreeMap<String, u64> = std::thread::scope(|scope| {
        let names: Vec<&String> = hosted.keys().collect();
        let token = &token;
        let workers: Vec<_> = names
            .chunks(names.len().div_ceil(8).max(1))
            .map(|repos| {
                let repos = repos.to_vec();
                scope.spawn(move || {
                    let count = |repo: &String| Some((repo.clone(), contributors(repo, token)?));
                    repos.into_iter().filter_map(count).collect::<Vec<_>>()
                })
            })
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().unwrap()).collect()
    });
    for (repo, count) in &people {
        if let Some(source) = hosted.get_mut(repo) {
            source.metrics.insert("contributors".into(), json!(count));
        }
    }

    let source_of = |name: &str| hosted.get(crates.get(name)?.1.as_ref()?);
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();
    for (name, _) in &tools {
        if let Some(source) = source_of(name) {
            *used.entry(&source.repo).or_default() += 1;
        }
    }
    for (name, tool) in &mut tools {
        let old = tool["metrics"].as_object().cloned().unwrap_or_default();
        let source = source_of(name);
        let mut fresh = old.clone();
        fresh.extend(source.map(|s| s.metrics.clone()).unwrap_or_default());
        fresh.extend(crates.get(*name).map(|(found, _)| found.clone()).unwrap_or_default());

        let mut metrics = Map::new();
        for field in FIELDS {
            if let Some(value) = fresh.get(field) {
                metrics.insert(field.into(), value.clone());
            }
        }
        if source.map_or(old.contains_key("shared_repo"), |s| used[s.repo.as_str()] > 1) {
            metrics.insert("shared_repo".into(), json!(true));
        }
        let was_archived = || old.get("labels").and_then(Json::as_array).is_some_and(|l| l.contains(&json!("Archived")));
        let archived = source.map_or_else(was_archived, |s| s.archived);
        let first = metrics.get("first_release").and_then(Json::as_str);
        let found = labels(first, tool["last_release"].as_str(), archived, Utc::now().date_naive());
        metrics.insert("labels".into(), json!(found));
        tool["metrics"] = Json::Object(metrics);
    }

    let sources = [
        ("crates.io", crates.len()),
        ("crates.io downloads", crates.values().filter(|(found, _)| found.contains_key("downloads")).count()),
        ("GitHub", hosted.len()),
        ("GitHub contributors", people.len()),
    ];
    let out = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())? + "\n";
    std::fs::write(&path, out).map_err(|e| format!("writing tools.json: {e}"))?;
    for (source, count) in sources {
        println!("INFO  {source}: {count} results");
    }
    Ok(sources.iter().all(|(_, count)| *count > 0))
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_change_after_their_limits() {
        let today = "2026-12-23".parse().unwrap();
        assert_eq!(labels(Some("2026-09-25"), Some("2026-12-01"), false, today), ["New"]);
        assert!(labels(Some("2026-09-24"), Some("2025-12-23"), false, today).is_empty());
        assert_eq!(labels(Some("2020-01-01"), Some("2025-12-22"), true, today), ["Quiet", "Archived"]);
        assert!(labels(None, None, false, today).is_empty());
    }

    #[test]
    fn repository_comes_from_any_github_link_except_sponsor_links() {
        let links = [Some("https://github.com/sponsors/someone"), None, Some("https://github.com/owner/tool.git")];
        assert_eq!(find_repo(&links).as_deref(), Some("owner/tool"));
        assert_eq!(find_repo(&[Some("https://gitlab.com/owner/tool")]), None);
    }

    #[test]
    fn downloads_cover_only_the_requested_days_and_every_version() {
        let body = json!({
            "version_downloads": [
                { "date": "2026-11-22", "downloads": 100 },
                { "date": "2026-11-23", "downloads": 10 },
                { "date": "2026-12-01", "downloads": 5 }
            ],
            "meta": { "extra_downloads": [{ "date": "2026-12-01", "downloads": 2 }] }
        });
        assert_eq!(downloads_since(&body, "2026-11-23"), 17);
    }
}
