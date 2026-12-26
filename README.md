# Awesome Cargo Install

<div align="center">
    <img width="500" height="350" src="https://github.com/sindresorhus/awesome/raw/main/media/logo.svg" alt="Awesome">
    <br>
    <a href="https://awesome.re">
        <img src="https://awesome.re/badge.svg" alt="Awesome">
    </a>
    <p>A collection of Awesome Rust CLI Tools available via <code>cargo install</code>.</p>
    <p>Use this list to find useful Rust command-line tools you can install directly from crates.io
    with <code>cargo install &lt;crate&gt;</code> (or <code>cargo binstall &lt;crate&gt;</code> for
    precompiled binaries). The list is curated and maintained by the community, so feel free to
    contribute by adding your own favorite tools.</p>
    <p>
        <img src="https://img.shields.io/github/contributors/carlosferreyra/awesome-cargo-install" alt="Contributors">
        <img src="https://img.shields.io/github/license/carlosferreyra/awesome-cargo-install" alt="License">
        <img src="https://badges.pufler.dev/visits/carlosferreyra/awesome-cargo-install" alt="Visits">
        <img src="https://img.shields.io/github/stars/carlosferreyra/awesome-cargo-install" alt="Stars">
    </p>
    <a href="https://github.com/carlosferreyra/awesome-cargo-install/actions/workflows/ci.yml">
        <img src="https://github.com/carlosferreyra/awesome-cargo-install/actions/workflows/ci.yml/badge.svg" alt="Validate Catalog">
    </a>
</div>

Inspired by <a href="https://github.com/rust-unofficial/awesome-rust">awesome-rust</a>,
<a href="https://github.com/carlosferreyra/awesome-uvx">awesome-uvx</a> and
<a href="https://github.com/carlosferreyra/awesome-bunx">awesome-bunx</a>.

> **Tip:** for faster installation (precompiled binaries, no compilation), install
> [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall) first, then replace
> `cargo install <crate>` with `cargo binstall <crate>`.

**102 tools across 13 categories.**

## Contents


- [Command-line Utilities](#command-line-utilities) (8)
- [File Management](#file-management) (12)
- [Data Processing](#data-processing) (7)
- [Shells, Prompts & Terminals](#shells-prompts-and-terminals) (7)
- [Git & Version Control](#git-and-version-control) (5)
- [Build Tools & Task Runners](#build-tools-and-task-runners) (5)
- [Cargo Subcommands](#cargo-subcommands) (38)
- [Documentation & Writing](#documentation-and-writing) (6)
- [Networking & HTTP](#networking-and-http) (6)
- [System Monitoring & Infrastructure](#system-monitoring-and-infrastructure) (2)
- [Security & Auditing](#security-and-auditing) (2)
- [Environment & Package Management](#environment-and-package-management) (2)
- [Images & Media](#images-and-media) (2)

## Reading the table

Any tool can be listed, whatever its age or popularity. These numbers are updated weekly to help you
judge for yourself, and don't affect what gets listed.

- **Popularity:** ★ GitHub stars and ↓ crates.io downloads last month. Automated installs inflate downloads.
- **Activity:** contributors and open pull requests on GitHub.
- **New:** first released less than 90 days ago. **Quiet:** no release for a year, often because the
  tool is finished. **Archived:** the source repository is read-only.
- **\*** The repository is shared by several listed tools, so its numbers cover all of them.
- **—** Not available.


<a id="command-line-utilities"></a>

## Command-line Utilities

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [bat](https://github.com/sharkdp/bat) | A `cat(1)` clone with syntax highlighting and Git integration | `bat` | 0.27.0<br>2026-11-28 | ★ 61.9k<br>↓ 330.8k | 560 contributors<br>305 open PRs | MIT OR Apache-2.0 |
| [coreutils](https://github.com/uutils/coreutils) | Cross-platform Rust rewrite of the GNU coreutils | `coreutils` | 0.13.0<br>2026-11-20 | ★ 24.5k<br>↓ 3.3k | 1.1k contributors<br>703 open PRs | MIT |
| [grex](https://github.com/pemistahl/grex) | Generate regular expressions from user-provided test cases | `grex` | 1.4.6<br>2025-11-14 | ★ 8.3k<br>↓ 31.3k | 10 contributors<br>15 open PRs | Apache-2.0<br>**Quiet** |
| [hyperfine](https://github.com/sharkdp/hyperfine) | A command-line benchmarking tool with statistical analysis | `hyperfine` | 2.0.0<br>2026-10-07 | ★ 29.5k<br>↓ 43.1k | 135 contributors<br>67 open PRs | MIT OR Apache-2.0 |
| [ripgrep](https://github.com/BurntSushi/ripgrep) | Recursively search directories for a regex pattern — a faster grep | `rg` | 16.0.0<br>2026-11-22 | ★ 71.3k<br>↓ 51.6k | 543 contributors<br>28 open PRs | Unlicense OR MIT |
| [sd](https://github.com/chmln/sd) | An intuitive find & replace CLI — an alternative to `sed` | `sd` | 1.0.0<br>2023-11-08 | ★ 7.5k<br>↓ 2.7k | 37 contributors<br>29 open PRs | MIT<br>**Quiet** |
| [tealdeer](https://github.com/dbrgn/tealdeer) | A very fast implementation of `tldr` in Rust | `tldr` | 1.9.1<br>2026-10-24 | ★ 6.7k<br>↓ 2k | 86 contributors<br>1 open PR | MIT OR Apache-2.0 |
| [tokei](https://github.com/XAMPPRocky/tokei) | Count lines of code across a codebase, grouped by language | `tokei` | 15.0.0<br>2026-09-06 | ★ 15.2k<br>↓ 335.4k | 329 contributors<br>119 open PRs | MIT OR Apache-2.0 |


<details>
<summary>hyperfine examples</summary>

Benchmark two commands head-to-head

```sh
hyperfine 'sleep 0.1' 'sleep 0.2'
```

</details>


<details>
<summary>ripgrep examples</summary>

Install ripgrep (provides the `rg` binary)

```sh
cargo install ripgrep
```

Search for `fn main` only in Rust files

```sh
rg 'fn main' --type rust
```

</details>


<details>
<summary>tealdeer examples</summary>

Install tealdeer (provides tldr)

```sh
cargo install tealdeer
```

Show practical examples for tar

```sh
tldr tar
```

</details>



<a id="file-management"></a>

## File Management

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [broot](https://github.com/Canop/broot) | A new way to see and navigate directory trees | `broot` | 1.63.0<br>2026-12-12 | ★ 13.3k<br>↓ 1.1k | 132 contributors<br>7 open PRs | MIT |
| [du-dust](https://github.com/bootandy/dust) | A more intuitive version of `du` in Rust | `dust` | 1.2.8<br>2026-11-25 | ★ 12.8k<br>↓ 5k | 102 contributors<br>12 open PRs | Apache-2.0 |
| [eza](https://github.com/eza-community/eza) | A modern, maintained replacement for `ls` | `eza` | 0.23.5<br>2026-07-19 | ★ 24.4k<br>↓ 8k | 322 contributors<br>223 open PRs | EUPL-1.2 |
| [fd-find](https://github.com/sharkdp/fd) | A simple, fast and user-friendly alternative to `find` | `fd` | 10.5.2<br>2026-11-07 | ★ 45.5k<br>↓ 6.6k | 263 contributors<br>65 open PRs | MIT OR Apache-2.0 |
| [felix](https://github.com/kyoheiu/felix) | A tui file manager with Vim-like key mapping | `fx` | 2.16.1<br>2025-04-12 | ★ 926<br>↓ 57 | 18 contributors<br>7 open PRs | MIT<br>**Quiet** |
| [kondo](https://github.com/tbillington/kondo) | Cleans non-essential files from your software projects | `kondo` | 0.9.0<br>2026-01-23 | ★ 2.6k<br>↓ 145 | 43 contributors<br>18 open PRs | MIT |
| [nomino](https://github.com/yaa110/nomino) | Batch rename utility for developers | `nomino` | 1.6.4<br>2025-08-07 | ★ 715<br>↓ 37 | 4 contributors<br>0 open PRs | MIT OR Apache-2.0<br>**Quiet** |
| [ouch](https://github.com/ouch-org/ouch) | Painless compression and decompression for your terminal | `ouch` | 0.8.3<br>2026-09-13 | ★ 3.9k<br>↓ 909 | 72 contributors<br>27 open PRs | MIT |
| [tre-command](https://github.com/dduan/tre) | A modern alternative to `tree` with git/gitignore awareness | `tre` | 0.4.0<br>2022-06-19 | ★ 1.2k<br>↓ 47 | 4 contributors<br>7 open PRs | MIT<br>**Quiet** |
| [xplr](https://github.com/sayanarijit/xplr) | A hackable, minimal, fast TUI file explorer | `xplr` | 1.2.2<br>2026-10-25 | ★ 4.8k<br>↓ 99 | 41 contributors<br>0 open PRs | MIT |
| [yazi-cli](https://github.com/sxyazi/yazi) | Companion CLI for the Yazi terminal file manager | `ya` | 26.5.6<br>2026-05-05 | ★ 44.2k\*<br>↓ 496 | 191 contributors\*<br>13 open PRs\* | MIT |
| [yazi-fm](https://github.com/sxyazi/yazi) | Blazing fast terminal file manager written in Rust, based on async I/O | `yazi` | 26.5.6<br>2026-05-05 | ★ 44.2k\*<br>↓ 580 | 191 contributors\*<br>13 open PRs\* | MIT |


<details>
<summary>du-dust examples</summary>

Install du-dust (provides dust)

```sh
cargo install du-dust
```

Show disk usage in the current directory

```sh
dust .
```

</details>


<details>
<summary>fd-find examples</summary>

Install fd-find (provides the `fd` binary)

```sh
cargo install fd-find
```

</details>


<details>
<summary>yazi-cli examples</summary>

Install Yazi and its companion CLI together

```sh
cargo binstall yazi-fm yazi-cli
```

</details>


<details>
<summary>yazi-fm examples</summary>

Install the file manager and its companion CLI

```sh
cargo binstall yazi-fm yazi-cli
```

</details>



<a id="data-processing"></a>

## Data Processing

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [choose](https://github.com/theryangeary/choose) | A human-friendly and fast alternative to `cut` and (sometimes) `awk` | `choose` | 1.3.7<br>2025-08-26 | ★ 2.3k<br>↓ 705 | 7 contributors<br>4 open PRs | GPL-3.0-or-later<br>**Quiet** |
| [claude-limit-saver](https://github.com/aaqilmohamedkt/claude-limit-saver) | Compress LLM prompts and context locally to make Claude usage limits last longer | `clsaver` | — | — | — | — |
| [jaq](https://github.com/01mf02/jaq) | A clone of jq — a JSON data processing tool | `jaq` | 3.2.0<br>2026-11-19 | ★ 3.8k<br>↓ 2.9k | 40 contributors<br>6 open PRs | MIT |
| [jql](https://github.com/yamafaktory/jql) | A JSON Query Language CLI tool | `jql` | 9.0.6<br>2026-12-07 | ★ 1.6k<br>↓ 7.6k | 23 contributors<br>0 open PRs | MIT OR Apache-2.0 |
| [qsv](https://github.com/dathere/qsv) | CSVs sliced, diced & analyzed — a blazing-fast data-wrangling toolkit | `qsv` | 16.1.0<br>2026-02-15 | ★ 3.9k<br>↓ 127 | 100 contributors<br>4 open PRs | MIT OR Unlicense |
| [sqlx-cli](https://github.com/launchbadge/sqlx) | Command-line utility for SQLx — creates DBs, runs migrations, prepares offline data | `sqlx`, `cargo-sqlx` | 0.9.1<br>2026-11-18 | ★ 17.8k<br>↓ 822.4k | 603 contributors<br>96 open PRs | MIT OR Apache-2.0 |
| [xan](https://github.com/medialab/xan) | The CSV magician — process CSV files from the command line | `xan` | 0.61.0<br>2026-09-11 | ★ 4.5k<br>↓ 1.1k | 68 contributors<br>3 open PRs | Unlicense OR MIT |



<a id="shells-prompts-and-terminals"></a>

## Shells, Prompts & Terminals

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [atuin](https://github.com/atuinsh/atuin) | Magical shell history — sync, search, and backup your shell history | `atuin` | 18.29.0<br>2026-12-18 | ★ 33k<br>↓ 2.2k | 371 contributors<br>126 open PRs | MIT |
| [nu](https://github.com/nushell/nushell) | Nushell — a new type of shell where data is structured | `nu` | 0.118.0<br>2026-12-19 | ★ 41.3k<br>↓ 4.3k | 1k contributors<br>73 open PRs | MIT |
| [pipr](https://github.com/elkowar/pipr) | Interactive, shell-command editor with preview and safe execution | `pipr` | 0.1.0<br>2025-05-03 | ★ 553<br>↓ 11 | 4 contributors<br>3 open PRs | MIT<br>**Quiet** |
| [skim](https://github.com/skim-rs/skim) | Fuzzy finder in Rust — an alternative to fzf | `sk` | 5.9.0<br>2026-10-27 | ★ 7k<br>↓ 92.6k | 117 contributors<br>4 open PRs | MIT |
| [starship](https://github.com/starship/starship) | The minimal, blazing-fast, and infinitely customizable prompt for any shell | `starship` | 1.28.1<br>2026-12-19 | ★ 61.3k<br>↓ 12.5k | 715 contributors<br>274 open PRs | ISC |
| [zellij](https://github.com/zellij-org/zellij) | A terminal workspace with batteries included — multiplexer alternative to tmux | `zellij` | 0.46.2<br>2026-12-23 | ★ 36.8k<br>↓ 4.1k | 243 contributors<br>452 open PRs | MIT |
| [zoxide](https://github.com/ajeetdsouza/zoxide) | A smarter `cd` command — jump to frecent directories | `zoxide` | 0.11.0<br>2026-12-03 | ★ 41.2k<br>↓ 6.7k | 123 contributors<br>72 open PRs | MIT |



<a id="git-and-version-control"></a>

## Git & Version Control

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [git-cliff](https://github.com/orhun/git-cliff) | A highly customizable changelog generator that follows conventional commits | `git-cliff` | 2.14.2<br>2026-09-18 | ★ 12.5k<br>↓ 16k | 177 contributors<br>55 open PRs | MIT OR Apache-2.0 |
| [git-delta](https://github.com/dandavison/delta) | A syntax-highlighting pager for git, diff, grep, and blame output | `delta` | 0.25.0<br>2026-12-18 | ★ 33.1k<br>↓ 5.8k | 183 contributors<br>185 open PRs | MIT |
| [gitui](https://github.com/gitui-org/gitui) | Blazing fast terminal-UI for git, written in Rust | `gitui` | 0.28.1<br>2026-03-24 | ★ 22.7k<br>↓ 589 | 150 contributors<br>128 open PRs | MIT |
| [jj-cli](https://github.com/jj-vcs/jj) | Jujutsu — a Git-compatible VCS that is both simple and powerful | `jj` | 0.48.0<br>2026-12-03 | ★ 32.9k<br>↓ 16.9k | 419 contributors<br>453 open PRs | Apache-2.0 |
| [onefetch](https://github.com/o2sh/onefetch) | Git repository summary on your terminal — languages, stats and commit info | `onefetch` | 3.5.0<br>2026-12-19 | ★ 12.1k<br>↓ 716 | 177 contributors<br>29 open PRs | MIT |


<details>
<summary>git-delta examples</summary>

Install git-delta (provides delta)

```sh
cargo install git-delta
```

View a highlighted diff

```sh
git diff | delta
```

</details>


<details>
<summary>jj-cli examples</summary>

Install jj-cli (provides jj)

```sh
cargo install jj-cli
```

Show the working-copy status in a Jujutsu repository

```sh
jj status
```

</details>



<a id="build-tools-and-task-runners"></a>

## Build Tools & Task Runners

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [bacon](https://github.com/Canop/bacon) | A background Rust code checker — fast and low-friction | `bacon` | 3.27.0<br>2026-12-12 | ★ 3.4k<br>↓ 35.3k | 62 contributors<br>3 open PRs | AGPL-3.0 |
| [just](https://github.com/casey/just) | A handy way to save and run project-specific commands — a modern `make` | `just` | 1.60.0<br>2026-12-20 | ★ 37.1k<br>↓ 241.9k | 226 contributors<br>0 open PRs | CC0-1.0 |
| [mask](https://github.com/jacobdeichert/mask) | A CLI task runner defined by a simple markdown file | `mask` | 0.11.7<br>2026-01-10 | ★ 1.6k<br>↓ 650 | 18 contributors<br>0 open PRs | MIT |
| [sccache](https://github.com/mozilla/sccache) | Shared compilation cache — a `ccache`-like compiler wrapper that avoids recompilation | `sccache` | 0.22.0<br>2026-12-19 | ★ 8.1k<br>↓ 53.2k | 366 contributors<br>110 open PRs | Apache-2.0 |
| [watchexec-cli](https://github.com/watchexec/watchexec) | Executes commands in response to file modifications | `watchexec` | 2.9.1<br>2026-12-12 | ★ 7.4k<br>↓ 3.6k | 108 contributors<br>16 open PRs | Apache-2.0 |


<details>
<summary>watchexec-cli examples</summary>

Install watchexec-cli (provides watchexec)

```sh
cargo install watchexec-cli
```

Run cargo check when files change

```sh
watchexec -- cargo check
```

</details>



<a id="cargo-subcommands"></a>

## Cargo Subcommands

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [cargo-afl](https://github.com/rust-fuzz/afl.rs) | Fuzz Rust programs with AFL++ to find crashes and security bugs | `cargo-afl` | 0.19.2<br>2026-12-05 | ★ 1.8k<br>↓ 16.2k | 47 contributors<br>2 open PRs | Apache-2.0 |
| [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit) | Audit `Cargo.lock` for crates with security vulnerabilities | `cargo-audit` | 0.23.0<br>2026-11-10 | ★ 2k<br>↓ 2M | 137 contributors<br>23 open PRs | Apache-2.0 OR MIT |
| [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable) | Make production Rust binaries auditable — embed dep info into the binary | `cargo-auditable` | 0.7.8<br>2026-11-25 | ★ 896<br>↓ 371.4k | 22 contributors<br>3 open PRs | MIT OR Apache-2.0 |
| [cargo-binstall](https://github.com/cargo-bins/cargo-binstall) | Install prebuilt Rust binaries without having to compile from source | `cargo-binstall` | 1.31.0<br>2026-12-20 | ★ 3k<br>↓ 69.2k | 96 contributors<br>22 open PRs | GPL-3.0-only |
| [cargo-bloat](https://github.com/RazrFalcon/cargo-bloat) | Find out what takes most of the space in your executable | `cargo-bloat` | 0.12.1<br>2024-05-10 | ★ 2.7k<br>↓ 22.7k | 21 contributors<br>4 open PRs | MIT<br>**Quiet** |
| [cargo-bundle](https://github.com/burtonageo/cargo-bundle) | Wrap Rust executables in OS-specific app bundles | `cargo-bundle` | 0.12.0<br>2026-09-20 | ★ 1.3k<br>↓ 9.5k | 45 contributors<br>7 open PRs | MIT OR Apache-2.0 |
| [cargo-cache](https://github.com/matthiaskrgr/cargo-cache) | Manage cargo cache (`~/.cargo/`), print sizes and remove directories | `cargo-cache` | 0.8.3<br>2022-09-11 | ★ 1k<br>↓ 14.2k | 8 contributors<br>3 open PRs | MIT OR Apache-2.0<br>**Quiet** |
| [cargo-chef](https://github.com/LukeMathWalker/cargo-chef) | A cargo-subcommand to speed up Rust Docker builds using Docker layer caching | `cargo-chef` | 0.1.79<br>2026-12-22 | ★ 2.7k<br>↓ 664.9k | 68 contributors<br>17 open PRs | Apache-2.0 OR MIT |
| [cargo-deadlinks](https://github.com/deadlinks/cargo-deadlinks) | Cargo subcommand for checking your `cargo doc` output for broken links | `cargo-deadlinks`, `deadlinks` | 0.8.1<br>2021-10-13 | ★ 158<br>↓ 2.5k | 13 contributors<br>1 open PR | MIT OR Apache-2.0<br>**Quiet** |
| [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) | Lint your dependencies: licenses, bans, advisories, sources | `cargo-deny` | 0.22.3<br>2026-12-03 | ★ 2.5k<br>↓ 1.3M | 97 contributors<br>8 open PRs | MIT OR Apache-2.0 |
| [cargo-dist](https://github.com/axodotdev/cargo-dist) | Shippable application packaging for Rust — prebuilt binary distribution | `dist` | 0.34.0<br>2026-11-02 | ★ 2.1k<br>↓ 6.9k | 91 contributors<br>49 open PRs | MIT OR Apache-2.0 |
| [cargo-edit](https://github.com/killercup/cargo-edit) | Upgrade dependency versions and set package versions from the command line | `cargo-upgrade`, `cargo-set-version` | 0.13.14<br>2026-10-21 | ★ 3.4k<br>↓ 178k | 96 contributors<br>5 open PRs | MIT OR Apache-2.0 |
| [cargo-expand](https://github.com/dtolnay/cargo-expand) | Shows the result of macro expansion and `#[derive]` expansion | `cargo-expand` | 1.0.130<br>2026-12-09 | ★ 3.1k<br>↓ 225.5k | 15 contributors<br>3 open PRs | MIT OR Apache-2.0 |
| [cargo-generate](https://github.com/cargo-generate/cargo-generate) | A developer tool to help you get up and running quickly with a new Rust project | `cargo-generate` | 0.26.1<br>2026-12-08 | ★ 2.5k<br>↓ 112.8k | 124 contributors<br>5 open PRs | MIT OR Apache-2.0 |
| [cargo-gpu](https://github.com/Rust-GPU/rust-gpu/tree/main/crates/cargo-gpu) | Compile Rust GPU shaders to SPIR-V and manage the experimental rust-gpu toolchain | `cargo-gpu` | 0.11.0<br>2026-10-13 | ★ 3.4k<br>↓ 470 | 100 contributors<br>33 open PRs | MIT OR Apache-2.0 |
| [cargo-hack](https://github.com/taiki-e/cargo-hack) | A cargo subcommand for testing feature flag combinations | `cargo-hack` | 0.6.48<br>2026-12-09 | ★ 891<br>↓ 82.2k | 17 contributors<br>13 open PRs | Apache-2.0 OR MIT |
| [cargo-info](https://gitlab.com/imp/cargo-info) | Show crate information from the terminal, pulled from crates.io | `cargo-info` | 0.7.7<br>2024-09-06 | ↓ 240 | — | Apache-2.0 OR MIT<br>**Quiet** |
| [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) | Cargo subcommand to easily use LLVM source-based code coverage | `cargo-llvm-cov` | 0.9.4<br>2026-12-06 | ★ 1.5k<br>↓ 872.7k | 56 contributors<br>10 open PRs | Apache-2.0 OR MIT |
| [cargo-machete](https://github.com/bnjbvr/cargo-machete) | Find and remove unused dependencies in your `Cargo.toml` | `cargo-machete` | 0.10.1<br>2026-11-16 | ★ 1.4k<br>↓ 258.4k | 42 contributors<br>6 open PRs | MIT |
| [cargo-make](https://github.com/sagiegurari/cargo-make) | Rust task runner and build tool — supports tasks, dependencies, and conditions | `cargo-make`, `makers` | 0.37.24<br>2025-01-18 | ★ 2.9k<br>↓ 78.6k | 79 contributors<br>27 open PRs | Apache-2.0<br>**Quiet** |
| [cargo-modules](https://github.com/regexident/cargo-modules) | A cargo plugin for showing a tree-like overview of a crate's modules | `cargo-modules` | 0.28.0<br>2026-10-18 | ★ 1.3k<br>↓ 7.2k | 27 contributors<br>6 open PRs | MPL-2.0 |
| [cargo-msrv](https://github.com/foresterre/cargo-msrv) | Find the Minimum Supported Rust Version for your project | `cargo-msrv` | 0.19.6<br>2026-10-21 | ★ 1.2k<br>↓ 11.3k | 42 contributors<br>11 open PRs | Apache-2.0 OR MIT |
| [cargo-mutants](https://github.com/sourcefrog/cargo-mutants) | Find gaps in test suites by injecting mutations and checking whether tests catch them | `cargo-mutants` | 27.1.0<br>2026-06-02 | ★ 1.4k<br>↓ 350.1k | 35 contributors<br>15 open PRs | MIT |
| [cargo-nextest](https://github.com/nextest-rs/nextest) | A test runner for Rust with parallel execution and test profiles | `cargo-nextest` | 0.9.154<br>2026-12-14 | ★ 3.4k<br>↓ 819.3k | 113 contributors<br>32 open PRs | Apache-2.0 OR MIT |
| [cargo-outdated](https://github.com/kbknapp/cargo-outdated) | Displays when Rust dependencies are out of date | `cargo-outdated` | 0.20.0<br>2026-11-23 | ★ 1.4k<br>↓ 25.7k | 74 contributors<br>2 open PRs | MIT |
| [cargo-pgrx](https://github.com/pgcentralfoundation/pgrx/tree/develop/cargo-pgrx) | Create, test, and package PostgreSQL extensions written in Rust | `cargo-pgrx` | 0.20.1<br>2026-11-22 | ★ 4.8k<br>↓ 287.8k | 147 contributors<br>14 open PRs | MIT |
| [cargo-release](https://github.com/crate-ci/cargo-release) | Cargo subcommand for smoothly releasing a new version of your crate | `cargo-release` | 1.1.7<br>2026-10-21 | ★ 1.6k<br>↓ 6.8k | 72 contributors<br>12 open PRs | MIT OR Apache-2.0 |
| [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) | Scan your Rust crate for semver violations | `cargo-semver-checks` | 0.52.0<br>2026-12-02 | ★ 1.7k<br>↓ 79.1k | 87 contributors<br>31 open PRs | Apache-2.0 OR MIT |
| [cargo-sort](https://github.com/DevinR528/cargo-sort) | Check that tables and items in `Cargo.toml` are lexically sorted | `cargo-sort` | 2.1.5<br>2026-11-19 | ★ 296<br>↓ 58.1k | 20 contributors<br>5 open PRs | MIT OR Apache-2.0 |
| [cargo-sweep](https://github.com/holmgr/cargo-sweep) | A cargo subcommand for cleaning unused build files created by Cargo | `cargo-sweep` | 0.8.0<br>2025-10-11 | ★ 1k<br>↓ 57.8k | 28 contributors<br>2 open PRs | MIT<br>**Quiet** |
| [cargo-tarpaulin](https://github.com/xd009642/tarpaulin) | A code coverage tool for Rust projects | `cargo-tarpaulin` | 0.39.0<br>2026-12-20 | ★ 3k<br>↓ 100.7k | 120 contributors<br>7 open PRs | MIT OR Apache-2.0 |
| [cargo-udeps](https://github.com/est31/cargo-udeps) | Find unused dependencies in your Cargo.toml | `cargo-udeps` | 0.1.61<br>2026-04-29 | ★ 2.1k<br>↓ 20.7k | 37 contributors<br>9 open PRs | MIT OR Apache-2.0 |
| [cargo-update](https://github.com/nabijaczleweli/cargo-update) | Cargo subcommand for checking and applying updates to installed executables | `cargo-install-update` | 22.1.7<br>2026-12-07 | ★ 1.6k<br>↓ 38.1k | 38 contributors<br>2 open PRs | MIT |
| [cargo-vet](https://mozilla.github.io/cargo-vet/) | Track and share human dependency audits for Rust supply-chain review | `cargo-vet` | 0.10.5<br>2026-12-11 | ★ 1k<br>↓ 97k | 35 contributors<br>36 open PRs | Apache-2.0 OR MIT |
| [cargo-workspaces](https://github.com/pksunkara/cargo-workspaces) | A tool for managing cargo workspaces and their crates | `cargo-workspaces`, `cargo-ws` | 0.4.2<br>2025-12-03 | ★ 607<br>↓ 7k | 37 contributors<br>4 open PRs | MIT<br>**Quiet** |
| [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) | Cross-compile Rust projects using Zig as the linker | `cargo-zigbuild` | 0.25.1<br>2026-12-19 | ★ 2.7k<br>↓ 702.2k | 53 contributors<br>3 open PRs | MIT |
| [cargox-cli](https://github.com/pkgxdev/cargox) | Run Rust binaries on demand, installing them automatically with cargo-binstall or cargo install | `cargox` | 0.1.0<br>2025-10-15 | ★ 13<br>↓ 1 | 4 contributors<br>1 open PR | Apache-2.0<br>**Quiet** |
| [flamegraph](https://github.com/flamegraph-rs/flamegraph) | Easy flamegraphs for Rust projects and anything else, without Perl or pipes | `cargo-flamegraph`, `flamegraph` | 0.6.15<br>2026-11-02 | ★ 6k<br>↓ 15.2k | 100 contributors<br>6 open PRs | MIT OR Apache-2.0 |


<details>
<summary>cargo-afl examples</summary>

Build a Rust fuzz target with AFL++ instrumentation

```sh
cargo afl build
```

Fuzz a target binary using seed inputs in `in` and write results to `out`

```sh
cargo afl fuzz -i in -o out target/debug/url-fuzz-target
```

</details>


<details>
<summary>cargo-edit examples</summary>

Install cargo-edit (provides cargo-upgrade, cargo-set-version)

```sh
cargo install cargo-edit
```

Upgrade dependency requirements

```sh
cargo upgrade
```

</details>


<details>
<summary>cargo-gpu examples</summary>

Compile the current shader crate to SPIR-V using the required nightly Rust toolchain

```sh
cargo gpu build
```

Compile a shader crate and choose where to write its SPIR-V files

```sh
cargo gpu build --shader-crate ./shaders --output-dir ./compiled-shaders
```

</details>


<details>
<summary>cargo-llvm-cov examples</summary>

Install cargo-llvm-cov (provides cargo-llvm-cov)

```sh
cargo install cargo-llvm-cov
```

Measure Rust test coverage

```sh
cargo llvm-cov
```

</details>


<details>
<summary>cargo-mutants examples</summary>

Run mutation testing on the current Rust project

```sh
cargo mutants
```

</details>


<details>
<summary>cargo-nextest examples</summary>

Install cargo-nextest (provides cargo-nextest)

```sh
cargo install cargo-nextest
```

Run the Rust test suite

```sh
cargo nextest run
```

</details>


<details>
<summary>cargo-pgrx examples</summary>

Download and build supported PostgreSQL versions for the development environment

```sh
cargo pgrx init
```

Create a new Rust PostgreSQL extension project

```sh
cargo pgrx new my_extension
```

Run the extension's tests in the initialized PostgreSQL environment

```sh
cd my_extension && cargo pgrx test
```

</details>


<details>
<summary>cargo-vet examples</summary>

Install the Cargo subcommand

```sh
cargo install --locked cargo-vet
```

Initialize audit policy in an existing Cargo project with a Cargo.lock; initial exemptions are not completed audits

```sh
cargo vet init
```

Check dependencies against the project audit policy and trusted audits

```sh
cargo vet
```

</details>


<details>
<summary>cargo-zigbuild examples</summary>

Build for ARM64 Linux after installing Zig and adding the target with rustup

```sh
cargo zigbuild --release --target aarch64-unknown-linux-gnu
```

Build for ARM64 Linux with a minimum glibc version of 2.17 (requires Zig and the Rust target)

```sh
cargo zigbuild --release --target aarch64-unknown-linux-gnu.2.17
```

</details>


<details>
<summary>cargox-cli examples</summary>

Install cargox-cli (provides the `cargox` binary)

```sh
cargo install cargox-cli
```

Run bat, installing it if needed

```sh
cargox bat ./README.md
```

</details>



<a id="documentation-and-writing"></a>

## Documentation & Writing

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [lychee](https://github.com/lycheeverse/lychee) | Check links in Markdown, HTML, local files, and websites | `lychee` | 0.24.2<br>2026-05-01 | ★ 4.2k<br>↓ 13.8k | 128 contributors<br>27 open PRs | Apache-2.0 OR MIT |
| [mdbook](https://github.com/rust-lang/mdBook) | Create book-style documentation from Markdown files | `mdbook` | 0.5.4<br>2026-07-06 | ★ 22.4k<br>↓ 1.4M | 388 contributors<br>77 open PRs | MPL-2.0 |
| [mdbook-linkcheck](https://github.com/Michael-F-Bryan/mdbook-linkcheck) | A backend for mdbook that validates links | `mdbook-linkcheck` | 0.7.7<br>2022-10-03 | ★ 170<br>↓ 11.4k | 12 contributors<br>7 open PRs | MIT<br>**Quiet** |
| [mdbook-mermaid](https://github.com/badboy/mdbook-mermaid) | A preprocessor for mdbook that renders Mermaid diagrams | `mdbook-mermaid` | 0.17.1<br>2026-08-14 | ★ 456<br>↓ 42.2k | 12 contributors<br>0 open PRs | MPL-2.0 |
| [presenterm](https://github.com/mfontanini/presenterm) | A markdown terminal slideshow tool | `presenterm` | 0.16.1<br>2026-02-20 | ★ 9k<br>↓ 204 | 72 contributors<br>9 open PRs | BSD-2-Clause |
| [typst-cli](https://github.com/typst/typst) | A new markup-based typesetting system for the sciences | `typst` | 0.15.1<br>2026-07-17 | ★ 58k<br>↓ 5.4k | 482 contributors<br>68 open PRs | Apache-2.0 |


<details>
<summary>lychee examples</summary>

Install the link checker; current releases require Rust 1.88 or newer

```sh
cargo install --locked lychee
```

Check links; protected sites, rate limits, and network restrictions may need exclusions

```sh
lychee README.md
```

Check local links without making network requests

```sh
lychee --offline README.md
```

</details>


<details>
<summary>typst-cli examples</summary>

Install typst-cli (provides typst)

```sh
cargo install typst-cli
```

Compile a Typst document to PDF

```sh
typst compile document.typ
```

</details>



<a id="networking-and-http"></a>

## Networking & HTTP

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [bandwhich](https://github.com/imsnif/bandwhich) | Terminal bandwidth utilization tool | `bandwhich` | 0.23.1<br>2024-10-08 | ★ 12.1k<br>↓ 430 | 54 contributors<br>25 open PRs | MIT<br>**Quiet** |
| [gping](https://github.com/orf/gping) | Ping, but with a graph | `gping` | 1.21.0<br>2026-08-31 | ★ 12.7k<br>↓ 443 | 73 contributors<br>12 open PRs | MIT |
| [oha](https://github.com/hatoo/oha) | HTTP load generator with a TUI, inspired by rakyll/hey | `oha` | 1.17.0<br>2026-11-14 | ★ 10.8k<br>↓ 4.5k | 64 contributors<br>20 open PRs | MIT |
| [speedtest-rs](https://github.com/nelsonjchen/speedtest-rs) | Speedtest.net testing utility implemented in Rust | `speedtest-rs` | 0.2.0<br>2024-07-28 | ★ 172<br>↓ 114 | 11 contributors<br>10 open PRs | MIT OR Apache-2.0<br>**Quiet** |
| [trippy](https://trippy.rs/) | Trace network routes and measure per-hop latency and packet loss | `trip` | 0.13.0<br>2025-05-05 | ★ 8.2k<br>↓ 1.1k | 24 contributors<br>28 open PRs | Apache-2.0<br>**Quiet** |
| [xh](https://github.com/ducaale/xh) | A friendly and fast tool for sending HTTP requests — HTTPie clone in Rust | `xh` | 0.26.3<br>2026-10-21 | ★ 8.3k<br>↓ 1k | 56 contributors<br>5 open PRs | MIT |


<details>
<summary>trippy examples</summary>

Install the crate, which provides the trip executable

```sh
cargo install --locked trippy
```

Trace without elevated privileges on supported platforms; other modes/platforms may require raw-socket privileges

```sh
trip --unprivileged --mode json --report-cycles 1 example.com
```

</details>


<details>
<summary>xh examples</summary>

Use an explicit HTTPS URL; cargo install provides xh, not an xhs alias

```sh
xh GET https://httpbin.org/get
```

</details>



<a id="system-monitoring-and-infrastructure"></a>

## System Monitoring & Infrastructure

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [bottom](https://github.com/ClementTsang/bottom) | Yet another cross-platform graphical process/system monitor | `btm` | 0.15.0<br>2026-11-01 | ★ 14.4k<br>↓ 2.6k | 99 contributors<br>7 open PRs | MIT |
| [procs](https://github.com/dalance/procs) | A modern replacement for `ps` written in Rust | `procs` | 0.14.12<br>2026-06-25 | ★ 6.3k<br>↓ 1.3k | 65 contributors<br>34 open PRs | MIT |



<a id="security-and-auditing"></a>

## Security & Auditing

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [feroxbuster](https://github.com/epi052/feroxbuster) | A fast, simple, recursive content discovery tool written in Rust | `feroxbuster` | 2.14.0<br>2026-11-12 | ★ 8.2k<br>↓ 2.5k | 49 contributors<br>13 open PRs | MIT |
| [rustscan](https://github.com/RustScan/RustScan) | The modern port scanner — fast and extensible with a scripting engine | `rustscan` | 2.4.1<br>2025-02-23 | ★ 21k<br>↓ 3.3k | 111 contributors<br>0 open PRs | GPL-3.0-only<br>**Quiet** |



<a id="environment-and-package-management"></a>

## Environment & Package Management

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [bob-nvim](https://github.com/MordechaiHadad/bob) | A version manager for neovim written in Rust | `bob` | 4.3.0<br>2026-10-30 | ★ 2.1k<br>↓ 3.7k | 46 contributors<br>0 open PRs | MIT |
| [topgrade](https://github.com/topgrade-rs/topgrade) | Upgrade all the things — a unified upgrade runner for many package managers | `topgrade` | 18.0.0<br>2026-12-06 | ★ 4.9k<br>↓ 3.8k | 338 contributors<br>50 open PRs | GPL-3.0-or-later |



<a id="images-and-media"></a>

## Images & Media

| Name | Description | Executable(s) | Latest release | Popularity | Activity | License and labels |
|:-----|:------------|:--------------|:---------------|:-----------|:---------|:-------------------|
| [oxipng](https://github.com/shssoichiro/oxipng) | A multithreaded lossless PNG compression optimizer | `oxipng` | 10.2.1<br>2026-09-02 | ★ 4.3k<br>↓ 325.6k | 63 contributors<br>16 open PRs | MIT |
| [pastel](https://github.com/sharkdp/pastel) | A command-line tool to generate, analyze, convert and manipulate colors | `pastel` | 0.12.0<br>2026-02-14 | ★ 6.6k<br>↓ 27.2k | 51 contributors<br>23 open PRs | MIT OR Apache-2.0 |




## Contributing

Feel free to contribute by opening a pull request with your favorite Rust CLI tools that can be
installed via `cargo install`!
Please make sure to follow the <a href="CONTRIBUTING.md">contribution guidelines</a> and adhere to the <a href="CODE_OF_CONDUCT.md">code of conduct</a>.
Please also check the <a href="https://github.com/carlosferreyra/awesome-cargo-install/issues">issues</a> for any open issues or discussions related to the project.

## License

This project is licensed under the MIT License - see the <a href="LICENSE">LICENSE</a> file for details.