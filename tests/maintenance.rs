#!/usr/bin/env -S cargo +nightly -Zscript
---
[package]
name = "maintenance"
edition = "2024"

[dev-dependencies]
serde_json = "1"
tempfile = "3"
---
//! Regression tests for the scripts and the workflows' shell steps. Run with:
//! cargo +nightly -Zscript test --manifest-path tests/maintenance.rs

fn main() {}

#[cfg(test)]
mod tests {
    use std::fs::{self, Permissions};
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    use serde_json::{Value as Json, json};
    use tempfile::tempdir;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
    }

    fn executable(path: &Path, text: &str) {
        fs::write(path, text).unwrap();
        fs::set_permissions(path, Permissions::from_mode(0o755)).unwrap();
    }

    fn path_with(directory: &Path) -> String {
        format!("{}:{}", directory.display(), std::env::var("PATH").unwrap())
    }

    fn output_text(output: &Output) -> String {
        String::from_utf8_lossy(&[&output.stdout[..], &output.stderr[..]].concat()).into_owned()
    }

    /// The shell code of one workflow step.
    fn step(file: &str, name: &str) -> String {
        let text = fs::read_to_string(root().join(".github/workflows").join(file)).unwrap();
        let (_, step) = text.split_once(&format!("      - name: {name}\n")).unwrap();
        let step = step.split("\n      - name:").next().unwrap();
        let (_, command) = step.split_once("        run: ").unwrap();
        match command.strip_prefix("|\n") {
            Some(block) => block.lines().map(|line| line.get(10..).unwrap_or("").to_string() + "\n").collect(),
            None => command.trim().into(),
        }
    }

    fn bash(script: &str, directory: &Path) -> Command {
        let mut command = Command::new("bash");
        command.args(["-eo", "pipefail", "-c", script]).current_dir(directory);
        command
    }

    /// Run the install validator against a fake `cargo` that installs into `--root`.
    fn validate_install(mode: &str) -> (Output, Json) {
        let directory = tempdir().unwrap();
        let path = directory.path();
        executable(
            &path.join("cargo"),
            r#"#!/bin/sh
command=$1
while [ "$1" != --root ]; do shift; done
root=$2
if [ "$TEST_INSTALL_MODE" = fallback ] && [ "$command" = binstall ]; then
  echo 'network timeout' >&2; exit 1
fi
if [ "$TEST_INSTALL_MODE" = failure ]; then
  echo 'underlying compiler failure' >&2; exit 1
fi
names=first
case $TEST_INSTALL_MODE in all|fallback) names='first second' ;; esac
mkdir "$root/bin"
for name in $names; do
  printf '#!/bin/sh\nexit 0\n' > "$root/bin/$name"
  chmod 755 "$root/bin/$name"
done
"#,
        );
        // The missing secondary executable exists on PATH, but must not count.
        executable(&path.join("second"), "#!/bin/sh\nexit 0\n");
        let report = path.join("report.json");
        let output = Command::new(env!("CARGO"))
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .args(["-Zscript"])
            .arg(root().join("scripts/test_clients.rs"))
            .args(["--", "--tools", r#"[{"package": "fixture", "execs": ["first", "second"]}]"#, "--output"])
            .arg(&report)
            .current_dir(root())
            .env("PATH", path_with(path))
            .env("TEST_INSTALL_MODE", mode)
            .output()
            .unwrap();
        let report = fs::read(report).map_or(json!([]), |raw| serde_json::from_slice(&raw).unwrap());
        (output, report)
    }

    #[test]
    fn missing_secondary_binary_ignores_path() {
        let (output, report) = validate_install("missing");
        assert_eq!(output.status.code(), Some(1), "{}", output_text(&output));
        assert_eq!(report[0]["reason"], "wrong_binary");
        assert!(report[0]["details"].as_str().unwrap().contains("Missing executables: second"));
    }

    #[test]
    fn all_binaries_present() {
        let (output, _) = validate_install("all");
        assert!(output.status.success(), "{}", output_text(&output));
    }

    #[test]
    fn source_fallback() {
        let (output, _) = validate_install("fallback");
        assert!(output.status.success(), "{}", output_text(&output));
    }

    #[test]
    fn failure_retains_installer_logs() {
        let (output, report) = validate_install("failure");
        assert_eq!(output.status.code(), Some(1), "{}", output_text(&output));
        assert!(report[0]["details"].as_str().unwrap().contains("underlying compiler failure"));
    }

    #[test]
    fn partial_sync_reports_failure_and_preserves_missing_metadata() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in server.incoming() {
                let mut stream = stream.unwrap();
                let request: Vec<String> = BufReader::new(&stream)
                    .lines()
                    .map(Result::unwrap)
                    .take_while(|line| !line.is_empty())
                    .collect();
                let (status, body) = if request[0].contains("/missing ") {
                    ("404 Not Found", json!({}))
                } else {
                    ("200 OK", json!({
                        "crate": { "max_stable_version": "2.0.0" },
                        "versions": [{ "num": "2.0.0", "created_at": "2026-10-04T00:00:00Z" }]
                    }))
                };
                let body = body.to_string();
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });

        let directory = tempdir().unwrap();
        let path = directory.path();
        fs::create_dir(path.join("scripts")).unwrap();
        let source = fs::read_to_string(root().join("scripts/latest_release.rs")).unwrap();
        let live = "https://crates.io/api/v1/crates/{crate}";
        assert!(source.contains(live));
        let script = path.join("scripts/latest_release.rs");
        fs::write(&script, source.replace(live, &format!("http://{address}/crates/{{crate}}"))).unwrap();
        let missing = json!({ "version": "1.0.0", "last_release": "2025-01-01" });
        let catalog = json!({ "categories": [{ "tools": { "ok": { "version": "1.0.0" }, "missing": missing } }] });
        fs::write(path.join("tools.json"), catalog.to_string()).unwrap();

        let output = Command::new(env!("CARGO"))
            .env("RUSTUP_TOOLCHAIN", "nightly")
            .arg("-Zscript")
            .arg(&script)
            .current_dir(path)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{}", output_text(&output));
        let updated: Json = serde_json::from_slice(&fs::read(path.join("tools.json")).unwrap()).unwrap();
        let tools = &updated["categories"][0]["tools"];
        assert_eq!(tools["ok"]["version"], "2.0.0");
        assert_eq!(tools["missing"], missing);
        assert!(output_text(&output).contains("sync incomplete: missing"));
    }

    #[test]
    fn validation_failures_survive_log_capture() {
        let directory = tempdir().unwrap();
        let path = directory.path();
        for name in ["cargo", "git"] {
            executable(&path.join(name), "#!/bin/sh\necho 'fixture permission denied' >&2\nexit 17\n");
        }
        for (file, name) in [
            ("ci.yml", "Validate catalog"),
            ("ci.yml", "Test maintenance scripts"),
            ("ci.yml", "Check README freshness"),
            ("validate_installs.yml", "Test tool installations"),
        ] {
            let output = bash(&step(file, name), path)
                .env("PATH", path_with(path))
                .env("GITHUB_EVENT_NAME", "pull_request")
                .env("PR_BASE", "fixture")
                .env("MANUAL_BASE", "")
                .output()
                .unwrap();
            let text = output_text(&output);
            assert_eq!(output.status.code(), Some(17), "{name}: {text}");
            assert!(text.contains("permission denied"), "{name}: {text}");
        }
    }

    /// Run the sync's patch step after `edit` changes a fresh checkout.
    fn patched_files(edit: &[&str]) -> (String, String) {
        let directory = tempdir().unwrap();
        let repo = directory.path().join("checkout");
        fs::create_dir(&repo).unwrap();
        let git = |args: &[&str]| {
            let output = Command::new("git").args(args).current_dir(&repo).output().unwrap();
            assert!(output.status.success(), "{args:?}: {}", output_text(&output));
            String::from_utf8(output.stdout).unwrap()
        };
        git(&["init", "-b", "main"]);
        for name in ["tools.json", "README.md", "unrelated.txt"] {
            fs::write(repo.join(name), "baseline\n").unwrap();
        }
        git(&["add", "."]);
        git(&["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-m", "baseline"]);
        for name in edit {
            fs::write(repo.join(name), "changed\n").unwrap();
        }
        let outputs = directory.path().join("output");
        let result = bash(&step("sync_releases.yml", "Prepare the validated metadata patch"), &repo)
            .env("GITHUB_OUTPUT", &outputs)
            .env("RUNNER_TEMP", directory.path())
            .output()
            .unwrap();
        assert!(result.status.success(), "{}", output_text(&result));
        let changed = fs::read_to_string(outputs).unwrap_or_default();
        if changed.is_empty() {
            return (changed, String::new());
        }
        (changed, git(&["apply", "--numstat", "../metadata.patch"]))
    }

    #[test]
    fn sync_publishes_only_generated_files() {
        assert_eq!(patched_files(&[]), (String::new(), String::new()));
        assert_eq!(patched_files(&["unrelated.txt"]), (String::new(), String::new()));
        let (changed, files) = patched_files(&["tools.json", "README.md", "unrelated.txt"]);
        assert_eq!(changed, "changed=true\n");
        assert_eq!(files, "1\t1\tREADME.md\n1\t1\ttools.json\n");
    }

    #[test]
    fn only_the_sync_may_change_generated_fields() {
        let directory = tempdir().unwrap();
        let path = directory.path();
        executable(&path.join("cargo"), "#!/bin/sh\necho \"$@\"\n");
        for (event, sync, allowed) in
            [("pull_request", "false", false), ("pull_request", "true", true), ("push", "false", true)]
        {
            let output = bash(&step("ci.yml", "Validate catalog"), path)
                .env("PATH", path_with(path))
                .env("GITHUB_EVENT_NAME", event)
                .env("PR_BASE", "base")
                .env("PUSH_BASE", "base")
                .env("SYNC_PR", sync)
                .output()
                .unwrap();
            let text = output_text(&output);
            assert!(text.contains("--diff-base base"), "{event}: {text}");
            assert_eq!(text.contains("--allow-generated"), allowed, "{event} {sync}: {text}");
        }
    }
}
