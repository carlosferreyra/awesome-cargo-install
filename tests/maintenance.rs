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
    use tempfile::{TempDir, tempdir};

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

    /// A checkout with a local remote, to run the publishing step against.
    struct Checkout {
        directory: TempDir,
        baseline: String,
    }

    impl Checkout {
        fn new() -> Self {
            let directory = tempdir().unwrap();
            let mut checkout = Checkout { directory, baseline: String::new() };
            fs::create_dir(checkout.repo()).unwrap();
            checkout.git(&["init", "--bare", "../remote.git"]);
            checkout.git(&["init", "-b", "main"]);
            checkout.git(&["config", "user.name", "Test"]);
            checkout.git(&["config", "user.email", "test@example.com"]);
            checkout.write(&["tools.json", "README.md", "unrelated.txt"], "baseline\n");
            checkout.git(&["add", "."]);
            checkout.git(&["commit", "-m", "baseline"]);
            checkout.git(&["remote", "add", "origin", "../remote.git"]);
            checkout.git(&["push", "-u", "origin", "main"]);
            checkout.baseline = checkout.git(&["rev-parse", "HEAD"]);
            checkout
        }

        fn repo(&self) -> PathBuf {
            self.directory.path().join("checkout")
        }

        fn git(&self, args: &[&str]) -> String {
            let output = Command::new("git").args(args).current_dir(self.repo()).output().unwrap();
            assert!(output.status.success(), "{args:?}: {}", output_text(&output));
            String::from_utf8(output.stdout).unwrap().trim().to_string()
        }

        fn write(&self, names: &[&str], text: &str) {
            for name in names {
                fs::write(self.repo().join(name), text).unwrap();
            }
        }

        fn remote_head(&self) -> String {
            self.git(&["--git-dir", "../remote.git", "rev-parse", "main"])
        }

        /// Run the publishing step. Returns whether it passed and its outputs.
        fn publish(&self) -> (bool, String) {
            let outputs = self.directory.path().join("output");
            let script = step("sync_releases.yml", "Commit and push metadata changes");
            let result = bash(&script, &self.repo()).env("GITHUB_OUTPUT", &outputs).output().unwrap();
            (result.status.success(), fs::read_to_string(outputs).unwrap_or_default())
        }
    }

    #[test]
    fn no_change_creates_no_commit() {
        let checkout = Checkout::new();
        assert_eq!(checkout.publish(), (true, "changed=false\n".into()));
        assert_eq!(checkout.git(&["rev-parse", "HEAD"]), checkout.baseline);
    }

    #[test]
    fn only_generated_files_are_published() {
        let checkout = Checkout::new();
        checkout.write(&["tools.json", "README.md", "unrelated.txt"], "changed\n");
        assert_eq!(checkout.publish(), (true, "changed=true\n".into()));
        let files = checkout.git(&["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"]);
        assert_eq!(files, "README.md\ntools.json");
        assert_eq!(checkout.git(&["status", "--porcelain"]), "M unrelated.txt");
        assert_eq!(checkout.remote_head(), checkout.git(&["rev-parse", "HEAD"]));
    }

    #[test]
    fn concurrent_main_update_is_not_overwritten() {
        let checkout = Checkout::new();
        checkout.git(&["clone", "-b", "main", "../remote.git", "../other"]);
        let other = |args: &[&str]| checkout.git(&[&["-C", "../other"], args].concat());
        other(&["config", "user.name", "Other"]);
        other(&["config", "user.email", "other@example.com"]);
        fs::write(checkout.directory.path().join("other/unrelated.txt"), "concurrent change\n").unwrap();
        other(&["commit", "-am", "concurrent change"]);
        other(&["push", "origin", "main"]);
        let expected = other(&["rev-parse", "HEAD"]);

        checkout.write(&["tools.json"], "metadata change\n");
        let (passed, outputs) = checkout.publish();
        assert!(!passed);
        assert!(!outputs.contains("changed=true"));
        assert_eq!(checkout.remote_head(), expected);
    }
}
