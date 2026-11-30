#![forbid(unsafe_code)]
//! `alexiai-8b-publisher` — Autonomous Zero-Float Publisher for `https://8b.is`
//! (`5.78.220.57:/var/www/8b-is/public/{index.html,live-pulse.json}`) and `/home/hue/8b-is/8b-is/README.md`.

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

/// What happened to `README.md` in each repo clone during a publish.
#[derive(Default)]
struct ReadmeReport {
    /// At least one clone's `README.md` was written to disk.
    written: bool,
    /// At least one clone got a new commit.
    committed: bool,
    /// Every failure, one line each. Non-empty means something went wrong.
    errors: Vec<String>,
}

/// Run `git -C <repo_dir> <args>` and turn any failure into a readable error line.
fn run_git(repo_dir: &str, args: &[&str]) -> Result<std::process::Output, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo_dir)
        .args(args)
        .output()
        .map_err(|e| format!("git {} in {}: could not run git: {}", args.join(" "), repo_dir, e))?;
    if out.status.success() {
        Ok(out)
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let detail = if stderr.trim().is_empty() { stdout } else { stderr };
        Err(format!(
            "git {} in {} failed ({}): {}",
            args.join(" "),
            repo_dir,
            out.status,
            detail.trim()
        ))
    }
}

fn update_and_commit_readme(
    readme_md: &str,
    pulse: &mut CompanyPulseDispatch,
    do_commit: bool,
) -> ReadmeReport {
    let mut report = ReadmeReport::default();
    for dir_path in unique_repo_dirs() {
        let Some(repo_dir) = dir_path.to_str() else {
            report
                .errors
                .push(format!("repo path is not UTF-8: {}", dir_path.display()));
            continue;
        };
        let readme_path = format!("{}/README.md", repo_dir);
        if let Err(e) = write_file_atomic(&readme_path, readme_md) {
            report.errors.push(e);
            continue;
        }
        report.written = true;

        if !do_commit || !dir_path.join(".git").exists() {
            continue;
        }
        if let Err(e) = run_git(repo_dir, &["add", "README.md"]) {
            report.errors.push(e);
            continue;
        }
        // `git diff --cached --quiet` exits 0 when nothing is staged: not an error, just nothing to commit.
        let nothing_staged = Command::new("git")
            .args(["-C", repo_dir, "diff", "--cached", "--quiet", "--", "README.md"])
            .status()
            .map(|st| st.success())
            .unwrap_or(false);
        if nothing_staged {
            continue;
        }
        let commit_msg = pulse.dad_joke_commit.commit_subject.clone();
        if let Err(e) = run_git(repo_dir, &["commit", "-m", &commit_msg, "--", "README.md"]) {
            report.errors.push(e);
            continue;
        }
        report.committed = true;
        match run_git(repo_dir, &["rev-parse", "--short", "HEAD"]) {
            Ok(out) => {
                let new_sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !new_sha.is_empty() {
                    pulse.dad_joke_commit.commit_sha =
                        sanitize_zero_float_text_with_limit(&new_sha, "75d42ac", 40);
                }
            }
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
        "render-json" | "render-html" | "render-readme" | "verify"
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

    let readme = if is_publish && !no_commit {
        update_and_commit_readme(&readme_md, &mut pulse, true)
    } else {
        ReadmeReport::default()
    };
    for err in &readme.errors {
        eprintln!("README UPDATE ERROR: {}", err);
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

    let ok = (local_site_written || remote_pushed) && readme.errors.is_empty();
    println!(
        "{{\"ok\":{},\"sovereign_law\":\"strict-8b-is-no-float\",\"float_count\":0,\"strict_digit_dot_digit\":0,\"pulse_seq\":{},\"generated_iso_utc\":\"{}\",\"commit_sha\":\"{}\",\"all_sources_live\":{},\"local_site_written\":{},\"remote_edge_pushed\":{},\"readme_written\":{},\"readme_committed\":{},\"readme_errors\":{},\"json_bytes\":{},\"html_bytes\":{},\"readme_bytes\":{}}}",
        ok,
        pulse.pulse_seq,
        pulse.generated_iso_utc,
        pulse.dad_joke_commit.commit_sha,
        pulse.all_sources_live(),
        local_site_written,
        remote_pushed,
        readme.written,
        readme.committed,
        readme.errors.len(),
        pulse_json.len(),
        index_html.len(),
        readme_md.len()
    );
    if !ok {
        // Non-zero exit so `systemctl status` / `--failed` shows the problem instead of hiding it.
        std::process::exit(2);
    }
}
