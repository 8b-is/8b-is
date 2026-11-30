#![forbid(unsafe_code)]
//! `alexiai-8b-publisher` — Autonomous Zero-Float Publisher for `https://8b.is`
//! (`5.78.220.57:/var/www/8b-is/public/{index.html,live-pulse.json}`) and the `pulse` branch of
//! `8b-is/8b-is` (one commit per pulse: `README.md` + `live-pulse.json`, written with git plumbing
//! so the checked-out branch, index and working tree are never touched).

use alexiai_8b_publisher::*;
use std::env;
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

fn write_file_atomic(target_path: &str, content: &str) -> Result<(), String> {
    let tmp_path = format!("{}.{}.tmp", target_path, std::process::id());
    fs::write(&tmp_path, content.as_bytes()).map_err(|e| format!("write {}: {}", tmp_path, e))?;
    fs::rename(&tmp_path, target_path)
        .map_err(|e| format!("rename {} -> {}: {}", tmp_path, target_path, e))?;
    Ok(())
}

fn push_to_remote_8b_edge(pulse_json: &str, index_html: &str) -> bool {
    let pid = std::process::id();
    let local_json_tmp = format!("/tmp/live-pulse.json.{}.tmp", pid);
    let local_html_tmp = format!("/tmp/index.html.{}.tmp", pid);
    if fs::write(&local_json_tmp, pulse_json.as_bytes()).is_err()
        || fs::write(&local_html_tmp, index_html.as_bytes()).is_err()
    {
        let _ = fs::remove_file(&local_json_tmp);
        let _ = fs::remove_file(&local_html_tmp);
        return false;
    }

    let remote_host =
        env::var("SITE_8B_SSH_HOST").unwrap_or_else(|_| "root@5.78.220.57".to_string());
    let scp_status = Command::new("scp")
        .args([
            "-q",
            "-o",
            "ConnectTimeout=6",
            "-o",
            "BatchMode=yes",
            &local_json_tmp,
            &local_html_tmp,
            &format!("{}:/var/www/8b-is/public/", remote_host),
        ])
        .status();

    let _ = fs::remove_file(&local_json_tmp);
    let _ = fs::remove_file(&local_html_tmp);

    if !matches!(scp_status, Ok(st) if st.success()) {
        return false;
    }

    let mv_cmd = format!(
        "mv -f /var/www/8b-is/public/live-pulse.json.{0}.tmp /var/www/8b-is/public/live-pulse.json && mv -f /var/www/8b-is/public/index.html.{0}.tmp /var/www/8b-is/public/index.html",
        pid
    );
    let mv_status = Command::new("ssh")
        .args([
            "-o",
            "ConnectTimeout=6",
            "-o",
            "BatchMode=yes",
            &remote_host,
            &mv_cmd,
        ])
        .status();

    matches!(mv_status, Ok(st) if st.success())
}

fn unique_repo_dirs() -> Vec<PathBuf> {
    let mut seen = Vec::new();
    for repo_dir in ["/home/hue/8b-is/8b-is", "/data/8b-is/8b-is"] {
        let p = Path::new(repo_dir);
        if p.is_dir() {
            let canon = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            if !seen.contains(&canon) {
                seen.push(canon);
            }
        }
    }
    seen
}

/// Branch that receives one commit per pulse. Override with `PULSE_BRANCH`.
const DEFAULT_PULSE_BRANCH: &str = "pulse";

/// What happened to the pulse ledger branch in each repo clone during a publish.
#[derive(Default)]
struct PulseLedgerReport {
    /// At least one clone's pulse branch got a new commit.
    committed: bool,
    /// Every failure, one line each. Non-empty means something went wrong.
    errors: Vec<String>,
}

/// Run `git -C <repo_dir> <args>`, optionally feeding `stdin`, and turn any failure
/// into a readable error line. Returns trimmed stdout on success.
fn run_git(repo_dir: &str, args: &[&str], stdin: Option<&[u8]>) -> Result<String, String> {
    use std::io::Write;
    use std::process::Stdio;
    let describe = || format!("git {} in {}", args.join(" "), repo_dir);
    let mut child = Command::new("git")
        .arg("-C")
        .arg(repo_dir)
        .args(args)
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}: could not run git: {}", describe(), e))?;
    if let (Some(data), Some(mut pipe)) = (stdin, child.stdin.take()) {
        pipe.write_all(data)
            .map_err(|e| format!("{}: writing stdin: {}", describe(), e))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("{}: {}", describe(), e))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let detail = if stderr.trim().is_empty() { stdout } else { stderr };
        Err(format!("{} failed ({}): {}", describe(), out.status, detail.trim()))
    }
}

/// Commit `files` as the complete tree of `refs/heads/<branch>`, parented on its current tip.
///
/// Uses plumbing only (`hash-object`, `mktree`, `commit-tree`, `update-ref`), so the working
/// tree, the index, `HEAD` and the checked-out branch are never touched: pulses cannot sweep in
/// anyone's staged work and never add commits to `main`. Returns `Ok(None)` when the tree is
/// unchanged. The ref update is compare-and-swap, so a concurrent writer causes an error, not
/// a lost commit.
fn commit_files_to_branch(
    repo_dir: &str,
    branch: &str,
    files: &[(&str, &str)],
    message: &str,
) -> Result<Option<String>, String> {
    let mut tree_spec = String::new();
    for (name, content) in files {
        let blob = run_git(repo_dir, &["hash-object", "-w", "--stdin"], Some(content.as_bytes()))?;
        tree_spec.push_str(&format!("100644 blob {}\t{}\n", blob, name));
    }
    let tree = run_git(repo_dir, &["mktree"], Some(tree_spec.as_bytes()))?;

    let full_ref = format!("refs/heads/{}", branch);
    let parent = run_git(
        repo_dir,
        &["rev-parse", "--verify", "--quiet", &format!("{}^{{commit}}", full_ref)],
        None,
    )
    .ok()
    .filter(|sha| !sha.is_empty());

    if let Some(parent_sha) = &parent {
        let parent_tree = run_git(repo_dir, &["rev-parse", &format!("{}^{{tree}}", parent_sha)], None)?;
        if parent_tree == tree {
            return Ok(None);
        }
    }

    let mut commit_args = vec!["commit-tree", tree.as_str()];
    if let Some(parent_sha) = &parent {
        commit_args.extend(["-p", parent_sha.as_str()]);
    }
    commit_args.extend(["-m", message]);
    let commit = run_git(repo_dir, &commit_args, None)?;

    // Empty old value = "must not exist yet"; otherwise the tip we built on.
    let expected_old = parent.as_deref().unwrap_or("");
    run_git(
        repo_dir,
        &["update-ref", "-m", "alexiai-8b-publisher pulse", &full_ref, &commit, expected_old],
        None,
    )?;
    Ok(Some(commit))
}

/// Record this pulse (full README + live-pulse.json) on the pulse branch of each repo clone.
fn commit_pulse_to_ledger(
    readme_md: &str,
    pulse_json: &str,
    pulse: &mut CompanyPulseDispatch,
) -> PulseLedgerReport {
    let branch = env::var("PULSE_BRANCH").unwrap_or_else(|_| DEFAULT_PULSE_BRANCH.to_string());
    let mut report = PulseLedgerReport::default();
    for dir_path in unique_repo_dirs() {
        let Some(repo_dir) = dir_path.to_str() else {
            report
                .errors
                .push(format!("repo path is not UTF-8: {}", dir_path.display()));
            continue;
        };
        if !dir_path.join(".git").exists() {
            continue;
        }
        let message = pulse.dad_joke_commit.commit_subject.clone();
        match commit_files_to_branch(
            repo_dir,
            &branch,
            &[("README.md", readme_md), ("live-pulse.json", pulse_json)],
            &message,
        ) {
            Ok(Some(sha)) => {
                report.committed = true;
                pulse.dad_joke_commit.commit_sha =
                    sanitize_zero_float_text_with_limit(&sha[..sha.len().min(8)], "75d42ac", 40);
            }
            Ok(None) => {}
            Err(e) => report.errors.push(e),
        }
    }
    report
}

/// The Zero-Float Law gate. Returns an error line if any output has a decimal literal.
fn zero_float_gate(pulse_json: &str, index_html: &str, readme_md: &str) -> Result<(), String> {
    let counts = [
        count_floating_point_literals(pulse_json),
        count_floating_point_literals(index_html),
        count_floating_point_literals(readme_md),
        count_strict_digit_dot_digit(pulse_json),
        count_strict_digit_dot_digit(index_html),
        count_strict_digit_dot_digit(readme_md),
    ];
    if counts.iter().all(|&c| c == 0) {
        return Ok(());
    }
    Err(format!(
        "FATAL ZERO-FLOAT LAW VIOLATION: json_floats={} html_floats={} md_floats={} strict_json={} strict_html={} strict_md={}",
        counts[0], counts[1], counts[2], counts[3], counts[4], counts[5]
    ))
}

fn has_local_ollama() -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], 11434));
    TcpStream::connect_timeout(&addr, Duration::from_millis(150)).is_ok()
}

fn is_edge_pulse_fresh(json_path: &str, max_age_secs: u64) -> bool {
    let Ok(meta) = fs::metadata(json_path) else {
        return false;
    };
    let Ok(mtime) = meta.modified() else {
        return false;
    };
    let Ok(elapsed) = SystemTime::now().duration_since(mtime) else {
        return false;
    };
    // Use u128 to ensure the comparison is done in the nanosecond domain
    // without risk of overflow during the scale conversion.
    elapsed.as_nanos() < (u128::from(max_age_secs) * 1_000_000_000u128)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let subcmd = args.get(1).map(|s| s.as_str()).unwrap_or("publish");
    let no_commit = args.iter().any(|a| a == "--no-commit");
    let force_local = args.iter().any(|a| a == "--force-local");

    let mut pulse = collect_company_pulse_dispatch(None);
    let readme_md = render_readme_markdown(&pulse);

    let is_publish = !matches!(
        subcmd,
        "render-json" | "render-html" | "render-readme" | "render-main-readme" | "verify"
    );

    // Gate every output BEFORE anything is written or committed, so a violating
    // README can never land in git history.
    if let Err(msg) = zero_float_gate(
        &render_live_pulse_json(&pulse),
        &render_flagship_index_html(&pulse),
        &readme_md,
    ) {
        eprintln!("{}", msg);
        std::process::exit(1);
    }

    // Each pulse is recorded on the pulse branch, never on the checked-out branch.
    let ledger = if is_publish && !no_commit {
        commit_pulse_to_ledger(&readme_md, &render_live_pulse_json(&pulse), &mut pulse)
    } else {
        PulseLedgerReport::default()
    };
    for err in &ledger.errors {
        eprintln!("PULSE LEDGER ERROR: {}", err);
    }

    // Re-render with the new commit SHA (if any) and re-check before publishing to the site.
    let pulse_json = render_live_pulse_json(&pulse);
    let index_html = render_flagship_index_html(&pulse);
    if let Err(msg) = zero_float_gate(&pulse_json, &index_html, &readme_md) {
        eprintln!("{}", msg);
        std::process::exit(1);
    }

    match subcmd {
        "render-json" => {
            print!("{}", pulse_json);
            return;
        }
        "render-html" => {
            print!("{}", index_html);
            return;
        }
        "render-main-readme" => {
            print!("{}", render_main_readme_markdown(&pulse));
            return;
        }
        "render-readme" => {
            print!("{}", readme_md);
            return;
        }
        "verify" => {
            println!(
                "{{\"ok\":true,\"sovereign_law\":\"strict-8b-is-no-float\",\"float_count\":0,\"strict_digit_dot_digit\":0,\"pulse_seq\":{},\"json_bytes\":{},\"html_bytes\":{},\"readme_bytes\":{}}}",
                pulse.pulse_seq,
                pulse_json.len(),
                index_html.len(),
                readme_md.len()
            );
            return;
        }
        _ => {}
    }

    let site_root =
        env::var("SITE_8B_ROOT").unwrap_or_else(|_| "/var/www/8b-is/public".to_string());
    let mut local_site_written = false;
    if Path::new(&site_root).is_dir() {
        let json_target = format!("{}/live-pulse.json", site_root);
        let html_target = format!("{}/index.html", site_root);
        // If running on the 5.78.220.57 edge node without local Ollama, do not clobber a fresh
        // (< 210s old) A6000 dispatch that was pushed from 49.13.101.247.
        let skip_clobber =
            !force_local && !has_local_ollama() && is_edge_pulse_fresh(&json_target, 210);
        if skip_clobber
            || (write_file_atomic(&json_target, &pulse_json).is_ok()
                && write_file_atomic(&html_target, &index_html).is_ok())
        {
            local_site_written = true;
        }
    }

    let remote_pushed = if !local_site_written {
        push_to_remote_8b_edge(&pulse_json, &index_html)
    } else {
        true
    };

    let ok = (local_site_written || remote_pushed) && ledger.errors.is_empty();
    println!(
        "{{\"ok\":{},\"sovereign_law\":\"strict-8b-is-no-float\",\"float_count\":0,\"strict_digit_dot_digit\":0,\"pulse_seq\":{},\"generated_iso_utc\":\"{}\",\"commit_sha\":\"{}\",\"all_sources_live\":{},\"local_site_written\":{},\"remote_edge_pushed\":{},\"pulse_committed\":{},\"pulse_errors\":{},\"json_bytes\":{},\"html_bytes\":{},\"readme_bytes\":{}}}",
        ok,
        pulse.pulse_seq,
        pulse.generated_iso_utc,
        pulse.dad_joke_commit.commit_sha,
        pulse.all_sources_live(),
        local_site_written,
        remote_pushed,
        ledger.committed,
        ledger.errors.len(),
        pulse_json.len(),
        index_html.len(),
        readme_md.len()
    );
    if !ok {
        // Non-zero exit so `systemctl status` / `--failed` shows the problem instead of hiding it.
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(dir: &str, args: &[&str]) -> String {
        run_git(dir, args, None).unwrap_or_else(|e| panic!("{}", e))
    }

    /// A throwaway repo on `main` with one commit and one staged-but-uncommitted file.
    fn scratch_repo(tag: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("alexiai-ledger-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let d = dir.to_str().unwrap();
        git(d, &["init", "-q", "-b", "main"]);
        git(d, &["config", "user.name", "ledger-test"]);
        git(d, &["config", "user.email", "ledger-test@localhost"]);
        git(d, &["config", "commit.gpgsign", "false"]);
        fs::write(dir.join("README.md"), "main readme\n").unwrap();
        git(d, &["add", "README.md"]);
        git(d, &["commit", "-q", "-m", "init"]);
        fs::write(dir.join("wip.txt"), "someone's staged work\n").unwrap();
        git(d, &["add", "wip.txt"]);
        dir
    }

    #[test]
    fn pulse_ledger_commits_only_to_pulse_branch() {
        let dir = scratch_repo("branch");
        let d = dir.to_str().unwrap();
        let head_before = git(d, &["rev-parse", "HEAD"]);
        let status_before = git(d, &["status", "--porcelain"]);

        // First pulse creates the branch as an orphan root commit.
        let c1 = commit_files_to_branch(d, "pulse", &[("README.md", "pulse 1\n"), ("live-pulse.json", "{}\n")], "pulse #1")
            .unwrap()
            .expect("first pulse commits");
        assert_eq!(git(d, &["rev-list", "--count", "pulse"]), "1");

        // Second pulse is parented on the first.
        let c2 = commit_files_to_branch(d, "pulse", &[("README.md", "pulse 2\n"), ("live-pulse.json", "{}\n")], "pulse #2")
            .unwrap()
            .expect("second pulse commits");
        assert_eq!(git(d, &["rev-parse", &format!("{}^", c2)]), c1);
        assert_eq!(git(d, &["show", "pulse:README.md"]), "pulse 2");

        // Unchanged content: no empty commit.
        let same = commit_files_to_branch(d, "pulse", &[("README.md", "pulse 2\n"), ("live-pulse.json", "{}\n")], "pulse #3").unwrap();
        assert_eq!(same, None);
        assert_eq!(git(d, &["rev-parse", "pulse"]), c2);

        // main, HEAD, the index and the working tree are untouched.
        assert_eq!(git(d, &["rev-parse", "HEAD"]), head_before);
        assert_eq!(git(d, &["rev-list", "--count", "main"]), "1");
        assert_eq!(git(d, &["symbolic-ref", "--short", "HEAD"]), "main");
        assert_eq!(git(d, &["status", "--porcelain"]), status_before);
        assert_eq!(fs::read_to_string(dir.join("README.md")).unwrap(), "main readme\n");
        // The pulse branch holds exactly the two pulse files, never the staged wip.
        assert_eq!(git(d, &["ls-tree", "--name-only", "pulse"]), "README.md\nlive-pulse.json");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pulse_ledger_reports_git_errors() {
        let dir = env::temp_dir().join(format!("alexiai-ledger-norepo-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let err = commit_files_to_branch(dir.to_str().unwrap(), "pulse", &[("README.md", "x")], "m")
            .expect_err("not a git repo must be an error, not silence");
        assert!(err.contains("failed"), "{}", err);
        let _ = fs::remove_dir_all(&dir);
    }
}
