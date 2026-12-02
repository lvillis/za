use super::integrations::{
    blesh_bash_init_bottom_block, blesh_bash_init_top_block, ide_terminal_bash_helper_block,
};
use super::policy::{GithubReleaseTrack, GithubReleaseVerification, ToolLayout};
use super::{
    BLESH_BASH_INIT_BOTTOM_END_MARKER, BLESH_BASH_INIT_BOTTOM_START_MARKER,
    BLESH_BASH_INIT_TOP_END_MARKER, BLESH_BASH_INIT_TOP_START_MARKER, BatchProgressStatus,
    IDE_TERMINAL_BASH_HELPER_END_MARKER, IDE_TERMINAL_BASH_HELPER_START_MARKER, InstallOutcome,
    LatestCheck, LatestResolutionMode, ManagedBlockPosition, ManagedFileChange,
    STARSHIP_BASH_INIT_END_MARKER, STARSHIP_BASH_INIT_START_MARKER, TOOL_UPDATE_CACHE_TTL_SECS,
    ToolBatchKind, ToolBatchSummary, ToolHome, ToolRef, ToolScope, ToolScopeRequest, ToolSpec,
    ToolUpdateChannel, automatic_update_is_downgrade, canonical_tool_name,
    classify_tool_executable_scope, cleanup_legacy_current_dir_artifacts,
    collect_managed_tool_names, command_candidates, compact_install_plan,
    extract_version_from_text, find_tool_policy, latest_resolution_mode_for_batch,
    list_update_status, load_sync_specs_from_manifest, normalize_requested_tool_names,
    normalize_version, prune_non_active_versions, render_batch_progress_header,
    render_batch_progress_line, render_batch_summary, resolve_update_channel_request,
    should_parallel_materialize_batch, source, split_supported_managed_tool_names,
    starship_bash_init_block, supported_tool_names_csv, tool_update_cache_entry_is_fresh,
    unsupported_tool_message, upsert_managed_block,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

fn temp_tool_home(label: &str) -> (PathBuf, ToolHome) {
    let root = std::env::temp_dir().join(format!(
        "za-test-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    let home = ToolHome {
        scope: ToolScope::User,
        store_dir: root.join("store"),
        current_dir: root.join("current"),
        bin_dir: root.join("bin"),
    };
    (root, home)
}

fn write_test_file(path: &Path, executable: bool) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    fs::write(path, b"test\n").expect("write file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let mode = if executable { 0o755 } else { 0o644 };
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod file");
    }
}

fn write_test_codex_package_payload(home: &ToolHome, tool: &ToolRef) {
    let payload = home.package_payload_dir(tool);
    write_test_file(&payload.join("codex-package.json"), false);
    write_test_file(&payload.join("bin/codex"), true);
    write_test_file(&payload.join("bin/codex-code-mode-host"), true);
    write_test_file(&payload.join("codex-path/rg"), true);
    #[cfg(target_os = "linux")]
    write_test_file(&payload.join("codex-resources/bwrap"), true);
    #[cfg(target_os = "windows")]
    {
        write_test_file(
            &payload.join("codex-resources/codex-command-runner.exe"),
            true,
        );
        write_test_file(
            &payload.join("codex-resources/codex-windows-sandbox-setup.exe"),
            true,
        );
    }
}

#[test]
fn parse_tool_ref_ok() {
    let tool = ToolRef::parse("codex-cli:0.20.0").expect("valid ref");
    assert_eq!(tool.name, "codex-cli");
    assert_eq!(tool.version, "0.20.0");

    let tool = ToolRef::parse("codex-cli@0.21.0").expect("valid ref");
    assert_eq!(tool.name, "codex-cli");
    assert_eq!(tool.version, "0.21.0");
}

#[test]
fn tool_scope_request_respects_explicit_flags() {
    assert_eq!(
        ToolScopeRequest::from_flags(false, false).expect("auto scope"),
        ToolScopeRequest::Auto
    );
    assert_eq!(
        ToolScopeRequest::from_flags(true, false).expect("user scope"),
        ToolScopeRequest::User
    );
    assert_eq!(
        ToolScopeRequest::from_flags(false, true).expect("global scope"),
        ToolScopeRequest::Global
    );
    assert!(ToolScopeRequest::from_flags(true, true).is_err());
}

#[test]
fn explicit_tool_scope_detects_expected_roots() {
    let global = ToolHome::detect(ToolScopeRequest::Global).expect("global home");
    assert_eq!(global.scope, ToolScope::Global);
    assert_eq!(
        global.store_dir,
        std::path::Path::new("/var/lib/za/tools/store")
    );
    assert_eq!(global.bin_dir, std::path::Path::new("/usr/local/bin"));

    let user = ToolHome::detect(ToolScopeRequest::User).expect("user home");
    assert_eq!(user.scope, ToolScope::User);
    assert!(user.store_dir.ends_with("za/tools/store"));
    assert!(user.current_dir.ends_with("za/tools/current"));
}

#[test]
fn self_update_scope_prefers_owner_of_current_executable() {
    let root = std::env::temp_dir().join(format!(
        "za-test-self-update-scope-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    let user_home = ToolHome {
        scope: ToolScope::User,
        store_dir: root.join("user/store"),
        current_dir: root.join("user/current"),
        bin_dir: root.join("user/bin"),
    };
    let global_home = ToolHome {
        scope: ToolScope::Global,
        store_dir: root.join("global/store"),
        current_dir: root.join("global/current"),
        bin_dir: root.join("global/bin"),
    };

    assert_eq!(
        classify_tool_executable_scope(&user_home.bin_path("za"), "za", &user_home, &global_home),
        Some(ToolScope::User)
    );
    assert_eq!(
        classify_tool_executable_scope(
            &global_home.name_dir("za").join("0.1.0/za"),
            "za",
            &user_home,
            &global_home
        ),
        Some(ToolScope::Global)
    );
    assert_eq!(
        classify_tool_executable_scope(
            &root.join("target/debug/za"),
            "za",
            &user_home,
            &global_home
        ),
        None
    );

    let _ = fs::remove_dir_all(root);
}

#[test]
fn parse_tool_ref_rejects_invalid() {
    assert!(ToolRef::parse("codex-cli").is_err());
    assert!(ToolRef::parse("codex/cli:0.1.0").is_err());
    assert!(ToolRef::parse("codex-cli:").is_err());
}

#[test]
fn command_candidates_include_cli_stripped_name() {
    let cands = command_candidates("codex-cli");
    assert!(cands.iter().any(|c| c == "codex-cli"));
    assert!(cands.iter().any(|c| c == "codex"));
    #[cfg(windows)]
    {
        assert!(cands.iter().any(|c| c == "codex-cli.exe"));
        assert!(cands.iter().any(|c| c == "codex.exe"));
    }
}

#[test]
fn download_filename_reads_url_basename() {
    let url = "https://github.com/openai/codex/releases/download/rust-v0.104.0/codex-x86_64-unknown-linux-musl.tar.gz?x=1";
    let name = source::download_filename(url).expect("valid URL");
    assert_eq!(name, "codex-x86_64-unknown-linux-musl.tar.gz");
}

#[test]
fn tar_asset_detection_works() {
    assert!(source::is_tar_gz_asset("a.tar.gz"));
    assert!(source::is_tar_gz_asset("A.TGZ"));
    assert!(source::is_tar_xz_asset("a.tar.xz"));
    assert!(source::is_tar_xz_asset("A.TXZ"));
    assert!(source::is_zip_asset("a.zip"));
    assert!(source::is_zip_asset("A.ZIP"));
    assert!(!source::is_tar_gz_asset("a.zip"));
    assert!(!source::is_tar_gz_asset("codex"));
    assert!(!source::is_tar_xz_asset("a.zip"));
    assert!(!source::is_tar_xz_asset("codex"));
    assert!(!source::is_zip_asset("a.tar.gz"));
    assert!(!source::is_zip_asset("codex"));
}

#[test]
fn zip_archive_extraction_supports_zip_v8() {
    let (root, _) = temp_tool_home("zip-v8-extraction");
    fs::create_dir_all(&root).expect("create test root");
    let archive_path = root.join("tool.zip");
    let output_dir = root.join("output");

    let file = fs::File::create(&archive_path).expect("create zip archive");
    let mut archive = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o755);
    archive
        .start_file("bin/demo", options)
        .expect("start zip entry");
    archive.write_all(b"demo\n").expect("write zip entry");
    archive.finish().expect("finish zip archive");

    source::extract_archive_into_dir(&archive_path, &output_dir).expect("extract zip archive");
    assert_eq!(
        fs::read(output_dir.join("bin/demo")).expect("read extracted file"),
        b"demo\n"
    );

    fs::remove_dir_all(root).expect("remove test root");
}

#[test]
fn parse_rolling_asset_version_extracts_blesh_nightly_version() {
    assert_eq!(
        source::parse_rolling_asset_version(
            "ble-nightly-20260310+8f3c1ab.tar.xz",
            "ble-nightly-",
            ".tar.xz",
            "nightly-"
        ),
        Some("nightly-20260310+8f3c1ab".to_string())
    );
    assert_eq!(
        source::parse_rolling_asset_version(
            "ble-nightly.tar.xz",
            "ble-nightly-",
            ".tar.xz",
            "nightly-"
        ),
        None
    );
}

#[test]
fn github_sha256_digest_parser_works() {
    assert_eq!(
        source::parse_github_sha256_digest(
            "sha256:74204b12a87031f8fa3ed4218e88d6b9b6879efec99e7ddac79e00a4205bbb28"
        ),
        Some("74204b12a87031f8fa3ed4218e88d6b9b6879efec99e7ddac79e00a4205bbb28".to_string())
    );
    assert!(source::parse_github_sha256_digest("sha512:abcd").is_none());
    assert!(source::parse_github_sha256_digest("sha256:xyz").is_none());
}

#[test]
fn parse_tool_spec_supports_optional_version() {
    let s1 = ToolSpec::parse("codex").expect("valid spec");
    assert_eq!(s1.name, "codex");
    assert!(s1.version.is_none());

    let s2 = ToolSpec::parse("codex:0.104.0").expect("valid spec");
    assert_eq!(s2.name, "codex");
    assert_eq!(s2.version.as_deref(), Some("0.104.0"));

    let s3 = ToolSpec::parse("codex@0.105.0").expect("valid spec");
    assert_eq!(s3.name, "codex");
    assert_eq!(s3.version.as_deref(), Some("0.105.0"));

    assert!(ToolSpec::parse("codex:").is_err());
    assert!(ToolSpec::parse("codex@").is_err());
}

#[test]
fn update_alpha_channel_accepts_codex_alias_only() {
    assert_eq!(
        resolve_update_channel_request(&["codex".to_string()], None, true).expect("codex alpha"),
        ToolUpdateChannel::CodexAlpha
    );
    assert_eq!(
        resolve_update_channel_request(&["codex-cli".to_string()], None, true)
            .expect("codex alias alpha"),
        ToolUpdateChannel::CodexAlpha
    );
}

#[test]
fn update_alpha_channel_rejects_ambiguous_or_non_codex_requests() {
    assert!(resolve_update_channel_request(&[], None, true).is_err());
    assert!(resolve_update_channel_request(&["codex".to_string()], Some("0.1.0"), true).is_err());
    assert!(
        resolve_update_channel_request(&["codex".to_string(), "rg".to_string()], None, true)
            .is_err()
    );
    assert!(resolve_update_channel_request(&["rg".to_string()], None, true).is_err());
}

#[test]
fn batch_latest_resolution_scans_only_single_codex_stable_request() {
    let single_codex = vec![ToolSpec::from_args("codex", None).expect("codex spec")];
    assert_eq!(
        latest_resolution_mode_for_batch(&single_codex, ToolUpdateChannel::Stable),
        LatestResolutionMode::Exact
    );

    let single_alias = vec![ToolSpec::from_args("codex-cli", None).expect("codex alias spec")];
    assert_eq!(
        latest_resolution_mode_for_batch(&single_alias, ToolUpdateChannel::Stable),
        LatestResolutionMode::Exact
    );

    let multi = vec![
        ToolSpec::from_args("codex", None).expect("codex spec"),
        ToolSpec::from_args("rg", None).expect("rg spec"),
    ];
    assert_eq!(
        latest_resolution_mode_for_batch(&multi, ToolUpdateChannel::Stable),
        LatestResolutionMode::Fast
    );

    let single_non_codex = vec![ToolSpec::from_args("rg", None).expect("rg spec")];
    assert_eq!(
        latest_resolution_mode_for_batch(&single_non_codex, ToolUpdateChannel::Stable),
        LatestResolutionMode::Fast
    );

    assert_eq!(
        latest_resolution_mode_for_batch(&single_codex, ToolUpdateChannel::CodexAlpha),
        LatestResolutionMode::Exact
    );
}

#[test]
fn batch_materialize_parallelism_is_limited_to_compact_real_batches() {
    assert!(should_parallel_materialize_batch(2, false, false));
    assert!(!should_parallel_materialize_batch(1, false, false));
    assert!(!should_parallel_materialize_batch(2, true, false));
    assert!(!should_parallel_materialize_batch(2, false, true));
}

#[test]
fn load_sync_specs_normalizes_and_deduplicates() {
    let root = std::env::temp_dir().join(format!(
        "za-test-sync-manifest-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("create temp root");
    let manifest_path = root.join("za.tools.toml");
    fs::write(
        &manifest_path,
        r#"
tools = [
  "codex-cli",
  "codex",
  "ripgrep",
  "rg",
  "docker-compose@v5.1.0",
]
"#,
    )
    .expect("write manifest");

    let specs = load_sync_specs_from_manifest(&manifest_path).expect("parse manifest");
    assert_eq!(specs, vec!["codex", "rg", "docker-compose:5.1.0"]);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn load_sync_specs_rejects_empty_tools() {
    let root = std::env::temp_dir().join(format!(
        "za-test-sync-manifest-empty-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("create temp root");
    let manifest_path = root.join("za.tools.toml");
    fs::write(&manifest_path, "tools = []\n").expect("write manifest");

    let err = load_sync_specs_from_manifest(&manifest_path).expect_err("must fail");
    assert!(err.to_string().contains("has no tools"));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn normalize_version_strips_leading_v() {
    assert_eq!(normalize_version("v0.104.0"), "0.104.0");
    assert_eq!(normalize_version("0.104.0"), "0.104.0");
}

#[test]
fn parse_release_version_handles_prefixes() {
    assert_eq!(
        source::parse_release_version("rust-v0.104.0", "rust-v").expect("valid tag"),
        "0.104.0"
    );
    assert_eq!(
        source::parse_release_version("v5.1.0", "v").expect("valid tag"),
        "5.1.0"
    );
    assert_eq!(
        source::parse_release_version("5.1.0", "v").expect("valid tag"),
        "5.1.0"
    );
}

#[test]
fn extract_version_from_tool_output() {
    assert_eq!(
        extract_version_from_text("codex-cli 0.104.0"),
        Some("0.104.0".to_string())
    );
    assert_eq!(
        extract_version_from_text("Codex version v0.105.1-beta.2"),
        Some("0.105.1-beta.2".to_string())
    );
}

#[test]
fn extract_version_returns_none_without_semver() {
    assert_eq!(extract_version_from_text("codex unknown"), None);
}

#[test]
fn list_update_status_marks_latest_and_outdated() {
    assert_eq!(
        list_update_status("0.104.0", &LatestCheck::Latest("0.104.0".to_string())),
        "latest"
    );
    assert_eq!(
        list_update_status("0.104.0", &LatestCheck::Latest("0.105.0".to_string())),
        "update -> 0.105.0"
    );
    assert_eq!(
        list_update_status("0.104.0", &LatestCheck::Unsupported),
        "n/a"
    );
    assert_eq!(
        list_update_status("0.104.0", &LatestCheck::Error("boom".to_string())),
        "check-failed"
    );
}

#[test]
fn tool_update_cache_freshness_rejects_stale_and_future_entries() {
    let now = TOOL_UPDATE_CACHE_TTL_SECS + 100;

    assert!(tool_update_cache_entry_is_fresh(now, now));
    assert!(tool_update_cache_entry_is_fresh(
        now - TOOL_UPDATE_CACHE_TTL_SECS,
        now
    ));
    assert!(!tool_update_cache_entry_is_fresh(now + 1, now));
    assert!(!tool_update_cache_entry_is_fresh(
        now - TOOL_UPDATE_CACHE_TTL_SECS - 1,
        now
    ));
}

#[test]
fn render_batch_summary_mentions_updates_repairs_and_failures() {
    let summary = ToolBatchSummary {
        installed: 0,
        updated: 2,
        repaired: 1,
        unchanged: 3,
        skipped: 0,
        failed: 1,
    };
    assert_eq!(
        render_batch_summary(ToolBatchKind::Update, summary, false),
        "2 updated, 1 repaired, 3 already latest, 1 failed"
    );
}

#[test]
fn render_batch_summary_uses_dry_run_wording() {
    let summary = ToolBatchSummary {
        installed: 0,
        updated: 2,
        repaired: 1,
        unchanged: 3,
        skipped: 0,
        failed: 0,
    };
    assert_eq!(
        render_batch_summary(ToolBatchKind::Update, summary, true),
        "2 would update, 1 would repair, 3 already latest"
    );
}

#[test]
fn render_batch_summary_mentions_skipped_unknown_tools() {
    let summary = ToolBatchSummary {
        installed: 0,
        updated: 0,
        repaired: 0,
        unchanged: 18,
        skipped: 1,
        failed: 0,
    };
    assert_eq!(
        render_batch_summary(ToolBatchKind::Update, summary, false),
        "18 already latest, 1 skipped"
    );
}

#[test]
fn render_batch_progress_header_matches_compose_style() {
    assert_eq!(
        render_batch_progress_header(ToolBatchKind::Update, 2, 5),
        "[+] Updating 2/5"
    );
    assert_eq!(
        render_batch_progress_header(ToolBatchKind::Install, 9, 5),
        "[+] Installing 5/5"
    );
}

#[test]
fn render_batch_progress_line_shows_per_tool_download_state() {
    assert_eq!(
        render_batch_progress_line("codex", BatchProgressStatus::Preparing),
        "codex        preparing"
    );

    let line = render_batch_progress_line(
        "codex",
        BatchProgressStatus::Downloading(source::DownloadProgress {
            downloaded: 42 * 1024 * 1024,
            total_bytes: Some(84 * 1024 * 1024),
            bytes_per_second: 4.2 * 1024.0 * 1024.0,
            retries: 2,
        }),
    );

    assert!(line.contains("codex"));
    assert!(line.contains("42.0 MiB / 84.0 MiB"));
    assert!(line.contains("4.2 MiB/s"));
    assert!(line.contains("2 retries"));
}

#[test]
fn compact_install_plan_shows_update_versions() {
    let tool = ToolRef {
        name: "codex".to_string(),
        version: "0.118.0".to_string(),
    };

    assert_eq!(
        compact_install_plan(&tool, Some("0.117.0"), InstallOutcome::Updated),
        Some(("update", "`codex` 0.117.0 -> 0.118.0".to_string()))
    );
}

#[test]
fn compact_install_plan_hides_unchanged_tools() {
    let tool = ToolRef {
        name: "codex".to_string(),
        version: "0.118.0".to_string(),
    };

    assert_eq!(
        compact_install_plan(&tool, Some("0.118.0"), InstallOutcome::Unchanged),
        None
    );
}

#[test]
fn proxy_env_keys_order_matches_scheme() {
    assert_eq!(
        source::proxy_env_keys_for_scheme("https"),
        &[
            "HTTPS_PROXY",
            "https_proxy",
            "ALL_PROXY",
            "all_proxy",
            "HTTP_PROXY",
            "http_proxy",
        ]
    );
    assert_eq!(
        source::proxy_env_keys_for_scheme("http"),
        &["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"]
    );
}

#[test]
fn split_no_proxy_rules_ignores_empty_entries() {
    let rules = source::split_no_proxy_rules("localhost, 127.0.0.1, ,.corp.local ,,");
    assert_eq!(rules, vec!["localhost", "127.0.0.1", ".corp.local"]);
}

#[test]
fn render_download_progress_with_total_includes_percentage() {
    let line = source::DownloadProgress {
        downloaded: 512,
        total_bytes: Some(1024),
        bytes_per_second: 512.0,
        retries: 0,
    }
    .to_string();
    assert!(line.contains("50.0%"));
    assert!(line.contains("/ 1.0 KiB"));
}

#[test]
fn render_download_progress_without_total_omits_percentage() {
    let line = source::DownloadProgress {
        downloaded: 512,
        total_bytes: None,
        bytes_per_second: 512.0,
        retries: 0,
    }
    .to_string();
    assert!(!line.contains('%'));
    assert_eq!(line, "512 B (512 B/s)");
}

#[test]
fn tool_policy_matches_alias_and_canonical() {
    let za = find_tool_policy("za").expect("canonical policy");
    assert_eq!(za.canonical_name, "za");
    let codex_alias = find_tool_policy("codex-cli").expect("alias policy");
    let codex = find_tool_policy("codex").expect("canonical policy");
    assert_eq!(codex_alias.canonical_name, "codex");
    assert_eq!(codex.canonical_name, "codex");
    assert_eq!(codex.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(codex.layout, ToolLayout::Package);
    let rg_alias = find_tool_policy("ripgrep").expect("alias policy");
    let rg = find_tool_policy("rg").expect("canonical policy");
    assert_eq!(rg_alias.canonical_name, "rg");
    assert_eq!(rg.canonical_name, "rg");
    let fd_alias = find_tool_policy("fdfind").expect("alias policy");
    let fd = find_tool_policy("fd").expect("canonical policy");
    assert_eq!(fd_alias.canonical_name, "fd");
    assert_eq!(fd.canonical_name, "fd");
    let tcping_alias = find_tool_policy("tcping-rs").expect("alias policy");
    let tcping = find_tool_policy("tcping").expect("canonical policy");
    assert_eq!(tcping_alias.canonical_name, "tcping");
    assert_eq!(tcping.canonical_name, "tcping");
    let motdyn = find_tool_policy("motdyn").expect("canonical policy");
    assert_eq!(motdyn.canonical_name, "motdyn");
    assert_eq!(motdyn.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        motdyn.github_release.expect("github policy").verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let bottom_alias = find_tool_policy("bottom").expect("alias policy");
    let bottom = find_tool_policy("btm").expect("canonical policy");
    assert_eq!(bottom_alias.canonical_name, "btm");
    assert_eq!(bottom.canonical_name, "btm");
    assert_eq!(bottom.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        bottom.github_release.expect("github policy").verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let bpftop = find_tool_policy("bpftop").expect("canonical policy");
    assert_eq!(bpftop.canonical_name, "bpftop");
    assert_eq!(bpftop.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        bpftop.github_release.expect("github policy").verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let hyperfine = find_tool_policy("hyperfine").expect("canonical policy");
    assert_eq!(hyperfine.canonical_name, "hyperfine");
    assert_eq!(hyperfine.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        hyperfine
            .github_release
            .expect("github policy")
            .verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let dust = find_tool_policy("dust").expect("canonical policy");
    assert_eq!(dust.canonical_name, "dust");
    let oha = find_tool_policy("oha").expect("canonical policy");
    assert_eq!(oha.canonical_name, "oha");
    let actionlint = find_tool_policy("actionlint").expect("canonical policy");
    assert_eq!(actionlint.canonical_name, "actionlint");
    assert_eq!(actionlint.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        actionlint
            .github_release
            .expect("github policy")
            .verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let sccache = find_tool_policy("sccache").expect("canonical policy");
    assert_eq!(sccache.canonical_name, "sccache");
    assert_eq!(sccache.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        sccache.github_release.expect("github policy").verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let protobuf_alias = find_tool_policy("protobuf").expect("alias policy");
    let protoc = find_tool_policy("protoc").expect("canonical policy");
    assert_eq!(protobuf_alias.canonical_name, "protoc");
    assert_eq!(protoc.canonical_name, "protoc");
    assert_eq!(protoc.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        protoc.github_release.expect("github policy").verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let yazi = find_tool_policy("yazi").expect("canonical policy");
    assert_eq!(yazi.canonical_name, "yazi");
    assert_eq!(yazi.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        yazi.github_release.expect("github policy").verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let starship = find_tool_policy("starship").expect("canonical policy");
    assert_eq!(starship.canonical_name, "starship");
    assert_eq!(starship.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        starship.github_release.expect("github policy").verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let git_cliff = find_tool_policy("git-cliff").expect("canonical policy");
    assert_eq!(git_cliff.canonical_name, "git-cliff");
    assert_eq!(git_cliff.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        git_cliff
            .github_release
            .expect("github policy")
            .verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let cargo_release = find_tool_policy("cargo-release").expect("canonical policy");
    assert_eq!(cargo_release.canonical_name, "cargo-release");
    assert_eq!(
        cargo_release.source_label,
        "GitHub Release (SHA-256 verified)"
    );
    assert_eq!(
        cargo_release
            .github_release
            .expect("github policy")
            .verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    assert_eq!(
        cargo_release.github_release.expect("github policy").track,
        GithubReleaseTrack::VersionedTagsBySemver
    );
    let nextest = find_tool_policy("cargo-nextest").expect("canonical policy");
    assert_eq!(nextest.canonical_name, "cargo-nextest");
    assert_eq!(nextest.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        nextest.github_release.expect("github policy").verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let cargo_fuzz = find_tool_policy("cargo-fuzz").expect("canonical policy");
    assert_eq!(cargo_fuzz.canonical_name, "cargo-fuzz");
    assert_eq!(cargo_fuzz.source_label, "GitHub Release (SHA-256 verified)");
    assert_eq!(
        cargo_fuzz
            .github_release
            .expect("github policy")
            .verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let cross = find_tool_policy("cross").expect("canonical policy");
    assert_eq!(cross.canonical_name, "cross");
    assert_eq!(
        cross.source_label,
        "GitHub Release (SHA-256 unavailable; unverified)"
    );
    assert_eq!(
        cross.github_release.expect("github policy").verification,
        GithubReleaseVerification::NoSha256Digest
    );
    let blesh_alias = find_tool_policy("blesh").expect("alias policy");
    let blesh = find_tool_policy("ble.sh").expect("canonical policy");
    assert_eq!(blesh_alias.canonical_name, "ble.sh");
    assert_eq!(blesh.canonical_name, "ble.sh");
    assert!(!blesh.package.expect("package policy").entry_executable);
    assert_eq!(
        blesh.source_label,
        "GitHub nightly rolling release (commit-tracked; SHA-256 unavailable)"
    );
    assert_eq!(
        blesh.github_release.expect("github policy").verification,
        GithubReleaseVerification::NoSha256Digest
    );
    assert!(find_tool_policy("unknown-tool").is_none());
}

#[test]
fn automatic_update_rejects_semver_downgrades_only() {
    assert!(automatic_update_is_downgrade("1.1.2", "1.1.0"));
    assert!(!automatic_update_is_downgrade("1.1.2", "1.1.2"));
    assert!(!automatic_update_is_downgrade("1.1.2", "1.2.0"));
    assert!(!automatic_update_is_downgrade(
        "nightly-20260711+d69e4d5",
        "nightly-20260712+abcdef0"
    ));
}

#[test]
fn codex_policy_uses_official_package_layout() {
    let codex = find_tool_policy("codex").expect("codex policy");
    let package = codex.package.expect("codex package policy");
    assert_eq!(codex.layout, ToolLayout::Package);
    assert_eq!(package.entry_relpath, "bin/codex");
    assert_eq!(package.bin_relpath, Some("bin/codex"));
    assert!(
        package
            .required_relpaths
            .contains(&"bin/codex-code-mode-host")
    );
    assert!(package.required_relpaths.contains(&"codex-path/rg"));
    assert!(
        package
            .required_linux_relpaths
            .contains(&"codex-resources/bwrap")
    );

    let resolver = codex
        .github_release
        .expect("github policy")
        .expected_asset_name
        .expect("asset resolver");
    let asset = resolver("0.144.1");

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    assert_eq!(
        asset.expect("linux x86_64 asset"),
        "codex-package-x86_64-unknown-linux-musl.tar.gz"
    );
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    assert_eq!(
        asset.expect("linux aarch64 asset"),
        "codex-package-aarch64-unknown-linux-musl.tar.gz"
    );
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    assert_eq!(
        asset.expect("macos x86_64 asset"),
        "codex-package-x86_64-apple-darwin.tar.gz"
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    assert_eq!(
        asset.expect("macos aarch64 asset"),
        "codex-package-aarch64-apple-darwin.tar.gz"
    );
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64")
    )))]
    assert!(asset.is_err());
}

#[test]
fn canonical_tool_name_resolves_aliases() {
    assert_eq!(canonical_tool_name("codex-cli"), "codex");
    assert_eq!(canonical_tool_name("ripgrep"), "rg");
    assert_eq!(canonical_tool_name("fdfind"), "fd");
    assert_eq!(canonical_tool_name("tcping-rs"), "tcping");
    assert_eq!(canonical_tool_name("motdyn"), "motdyn");
    assert_eq!(canonical_tool_name("bottom"), "btm");
    assert_eq!(canonical_tool_name("btm"), "btm");
    assert_eq!(canonical_tool_name("bpftop"), "bpftop");
    assert_eq!(canonical_tool_name("hyperfine"), "hyperfine");
    assert_eq!(canonical_tool_name("docker-compose"), "docker-compose");
    assert_eq!(canonical_tool_name("oha"), "oha");
    assert_eq!(canonical_tool_name("actionlint"), "actionlint");
    assert_eq!(canonical_tool_name("sccache"), "sccache");
    assert_eq!(canonical_tool_name("protobuf"), "protoc");
    assert_eq!(canonical_tool_name("protoc"), "protoc");
    assert_eq!(canonical_tool_name("yazi"), "yazi");
    assert_eq!(canonical_tool_name("starship"), "starship");
    assert_eq!(canonical_tool_name("git-cliff"), "git-cliff");
    assert_eq!(canonical_tool_name("cargo-release"), "cargo-release");
    assert_eq!(canonical_tool_name("cargo-nextest"), "cargo-nextest");
    assert_eq!(canonical_tool_name("cargo-fuzz"), "cargo-fuzz");
    assert_eq!(canonical_tool_name("cross"), "cross");
    assert_eq!(canonical_tool_name("blesh"), "ble.sh");
}

#[test]
fn supported_tool_names_csv_contains_all_aliases() {
    let csv = supported_tool_names_csv();
    assert!(csv.contains("agent-browser"));
    assert!(csv.contains("quayside"));
    assert!(csv.contains("za"));
    assert!(csv.contains("codex"));
    assert!(csv.contains("codex-cli"));
    assert!(csv.contains("docker-compose"));
    assert!(csv.contains("rg"));
    assert!(csv.contains("ripgrep"));
    assert!(csv.contains("fd"));
    assert!(csv.contains("fdfind"));
    assert!(csv.contains("tcping"));
    assert!(csv.contains("tcping-rs"));
    assert!(csv.contains("motdyn"));
    assert!(csv.contains("btm"));
    assert!(csv.contains("bottom"));
    assert!(csv.contains("bpftop"));
    assert!(csv.contains("hyperfine"));
    assert!(csv.contains("dust"));
    assert!(csv.contains("just"));
    assert!(csv.contains("oha"));
    assert!(csv.contains("actionlint"));
    assert!(csv.contains("sccache"));
    assert!(csv.contains("protoc"));
    assert!(csv.contains("protobuf"));
    assert!(csv.contains("yazi"));
    assert!(csv.contains("starship"));
    assert!(csv.contains("git-cliff"));
    assert!(csv.contains("cargo-release"));
    assert!(csv.contains("cargo-nextest"));
    assert!(csv.contains("cargo-fuzz"));
    assert!(csv.contains("cross"));
    assert!(csv.contains("ble.sh"));
    assert!(csv.contains("blesh"));
}

#[test]
fn agent_browser_policy_resolves_verified_standalone_binary() {
    let tool = ToolSpec::parse("agent-browser@v0.38.1").expect("tool spec");
    assert_eq!(tool.name, "agent-browser");
    assert_eq!(tool.version.as_deref(), Some("0.38.1"));
    let policy = find_tool_policy(&tool.name).expect("agent-browser policy");
    assert_eq!(policy.layout, ToolLayout::Binary);
    assert!(policy.package.is_none());
    let release = policy.github_release.expect("github policy");
    assert_eq!(
        (release.owner, release.repo, release.tag_prefix),
        ("vercel-labs", "agent-browser", "v")
    );
    assert_eq!(release.track, GithubReleaseTrack::VersionedTags);
    assert_eq!(
        release.verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let target = super::policy::agent_browser_target(
        std::env::consts::OS,
        std::env::consts::ARCH,
        cfg!(target_env = "musl"),
    );
    let asset = (release.expected_asset_name.expect("asset resolver"))("0.38.1");
    match target {
        Ok(target) => assert_eq!(
            asset.expect("asset name"),
            format!("agent-browser-{target}")
        ),
        Err(_) => assert!(asset.is_err()),
    }
}

#[test]
fn agent_browser_targets_match_upstream_release_assets() {
    for (os, arch, musl, expected) in [
        ("linux", "x86_64", false, "linux-x64"),
        ("linux", "aarch64", false, "linux-arm64"),
        ("linux", "x86_64", true, "linux-musl-x64"),
        ("linux", "aarch64", true, "linux-musl-arm64"),
        ("macos", "x86_64", false, "darwin-x64"),
        ("macos", "aarch64", false, "darwin-arm64"),
        ("windows", "x86_64", false, "win32-x64.exe"),
    ] {
        assert_eq!(
            super::policy::agent_browser_target(os, arch, musl).unwrap(),
            expected
        );
    }
    for (os, arch) in [
        ("linux", "arm"),
        ("windows", "aarch64"),
        ("freebsd", "x86_64"),
    ] {
        assert!(super::policy::agent_browser_target(os, arch, false).is_err());
    }
}

#[test]
fn unsupported_tool_message_suggests_nearest_supported_name() {
    let message = unsupported_tool_message("startship");

    assert!(message.contains("unsupported tool `startship`"));
    assert!(message.contains("did you mean `starship`?"));
    assert!(!message.contains("supported tools:"));
}

#[test]
fn normalize_requested_tool_names_rejects_unknown_names_with_suggestion() {
    let err = normalize_requested_tool_names(&["startship".to_string()])
        .expect_err("unknown tool must fail");

    let message = err.to_string();
    assert!(message.contains("unsupported tool `startship`"));
    assert!(message.contains("did you mean `starship`?"));
    assert!(!message.contains("supported tools:"));
}

#[test]
fn split_supported_managed_tool_names_keeps_unknown_for_skip() {
    let (known, unknown) =
        split_supported_managed_tool_names(vec!["codex".to_string(), "future-tool".to_string()]);

    assert_eq!(known, vec!["codex"]);
    assert_eq!(unknown, vec!["future-tool"]);
}

#[test]
fn ide_terminal_bash_helper_supports_jetbrains_and_zed() {
    let block = ide_terminal_bash_helper_block();
    assert!(block.contains(r#"[ "${TERMINAL_EMULATOR-}" = "JetBrains-JediTerm" ]"#));
    assert!(block.contains(r#"[ "${ZED_TERM-}" = "true" ] && [ "${TERM_PROGRAM-}" = "zed" ]"#));
    assert!(block.contains("_za_is_supported_ide_terminal()"));
}

#[test]
fn starship_bash_init_block_uses_supported_ide_terminal_helper() {
    let block = starship_bash_init_block(std::path::Path::new("/home/alice/.local/bin/starship"));
    assert!(block.contains(r#"if _za_is_supported_ide_terminal && [[ $- == *i* ]]"#));
    assert!(block.contains(r#"[ -x '/home/alice/.local/bin/starship' ]"#));
    assert!(block.contains(r#"eval "$('/home/alice/.local/bin/starship' init bash)""#));
    assert!(!block.contains("command -v starship"));
}

#[test]
fn starship_bash_init_block_shell_quotes_active_path() {
    let block = starship_bash_init_block(std::path::Path::new("/tmp/a'b/starship"));
    assert!(block.contains(r#"[ -x '/tmp/a'"'"'b/starship' ]"#));
    assert!(block.contains(r#"eval "$('/tmp/a'"'"'b/starship' init bash)""#));
}

#[test]
fn blesh_bash_init_top_block_sets_supported_ide_options() {
    let block = blesh_bash_init_top_block(std::path::Path::new("/tmp/blesh/ble.sh"));
    assert!(block.contains(r#"if _za_is_supported_ide_terminal && [[ $- == *i* ]]; then"#));
    assert!(block.contains(r#"if source -- '/tmp/blesh/ble.sh' --attach=none; then"#));
    assert!(block.contains("bleopt prompt_command_changes_layout=1"));
    assert!(block.contains("bleopt internal_suppress_bash_output="));
}

#[test]
fn blesh_bash_init_top_block_shell_quotes_active_path() {
    let block = blesh_bash_init_top_block(std::path::Path::new("/tmp/a'b/ble.sh"));
    assert!(block.contains(r#"if source -- '/tmp/a'"'"'b/ble.sh' --attach=none; then"#));
}

#[test]
fn blesh_bash_init_bottom_block_uses_immediate_attach_compatibility_shim() {
    let block = blesh_bash_init_bottom_block();
    assert!(block.contains(r#"if _za_is_supported_ide_terminal && [[ ${BLE_VERSION-} ]]; then"#));
    assert!(block.contains("VSCODE_INJECTION=1 ble-attach"));
}

#[test]
fn starship_bash_init_managed_block_is_idempotent() {
    let root = std::env::temp_dir().join(format!(
        "za-test-starship-bashrc-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("create temp root");
    let rc_path = root.join(".bashrc");
    fs::write(&rc_path, "export PATH=/tmp\n").expect("write rc");

    let first = upsert_managed_block(
        &rc_path,
        STARSHIP_BASH_INIT_START_MARKER,
        STARSHIP_BASH_INIT_END_MARKER,
        ManagedBlockPosition::BeforeMarker(BLESH_BASH_INIT_BOTTOM_START_MARKER),
        &starship_bash_init_block(std::path::Path::new("/tmp/starship")),
    )
    .expect("insert block");
    let second = upsert_managed_block(
        &rc_path,
        STARSHIP_BASH_INIT_START_MARKER,
        STARSHIP_BASH_INIT_END_MARKER,
        ManagedBlockPosition::BeforeMarker(BLESH_BASH_INIT_BOTTOM_START_MARKER),
        &starship_bash_init_block(std::path::Path::new("/tmp/starship")),
    )
    .expect("update block");

    let content = fs::read_to_string(&rc_path).expect("read rc");
    assert_eq!(first, ManagedFileChange::Created);
    assert_eq!(second, ManagedFileChange::Unchanged);
    assert!(content.contains("export PATH=/tmp"));
    assert!(content.contains("_za_is_supported_ide_terminal"));
    assert_eq!(content.matches(STARSHIP_BASH_INIT_START_MARKER).count(), 1);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn ide_terminal_helper_is_inserted_before_tool_blocks() {
    let root = std::env::temp_dir().join(format!(
        "za-test-ide-terminal-helper-order-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("create temp root");
    let rc_path = root.join(".bashrc");
    fs::write(&rc_path, "export PATH=/tmp\n").expect("write rc");

    upsert_managed_block(
        &rc_path,
        IDE_TERMINAL_BASH_HELPER_START_MARKER,
        IDE_TERMINAL_BASH_HELPER_END_MARKER,
        ManagedBlockPosition::Top,
        ide_terminal_bash_helper_block(),
    )
    .expect("insert helper");
    upsert_managed_block(
        &rc_path,
        STARSHIP_BASH_INIT_START_MARKER,
        STARSHIP_BASH_INIT_END_MARKER,
        ManagedBlockPosition::BeforeMarker(BLESH_BASH_INIT_BOTTOM_START_MARKER),
        &starship_bash_init_block(std::path::Path::new("/tmp/starship")),
    )
    .expect("insert starship");

    let content = fs::read_to_string(&rc_path).expect("read rc");
    let helper_index = content
        .find(IDE_TERMINAL_BASH_HELPER_START_MARKER)
        .expect("helper marker");
    let starship_index = content
        .find(STARSHIP_BASH_INIT_START_MARKER)
        .expect("starship marker");

    assert!(helper_index < starship_index);
    assert_eq!(
        content
            .matches(IDE_TERMINAL_BASH_HELPER_START_MARKER)
            .count(),
        1
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn blesh_top_block_is_inserted_after_ide_terminal_helper() {
    let root = std::env::temp_dir().join(format!(
        "za-test-blesh-after-helper-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("create temp root");
    let rc_path = root.join(".bashrc");
    fs::write(&rc_path, "export PATH=/tmp\n").expect("write rc");

    upsert_managed_block(
        &rc_path,
        IDE_TERMINAL_BASH_HELPER_START_MARKER,
        IDE_TERMINAL_BASH_HELPER_END_MARKER,
        ManagedBlockPosition::Top,
        ide_terminal_bash_helper_block(),
    )
    .expect("insert helper");
    upsert_managed_block(
        &rc_path,
        BLESH_BASH_INIT_TOP_START_MARKER,
        BLESH_BASH_INIT_TOP_END_MARKER,
        ManagedBlockPosition::AfterMarker(IDE_TERMINAL_BASH_HELPER_END_MARKER),
        &blesh_bash_init_top_block(std::path::Path::new("/tmp/blesh/ble.sh")),
    )
    .expect("insert ble top");

    let content = fs::read_to_string(&rc_path).expect("read rc");
    let helper_index = content
        .find(IDE_TERMINAL_BASH_HELPER_START_MARKER)
        .expect("helper marker");
    let top_index = content
        .find(BLESH_BASH_INIT_TOP_START_MARKER)
        .expect("ble top marker");
    let path_index = content.find("export PATH=/tmp").expect("path line");

    assert!(helper_index < top_index);
    assert!(top_index < path_index);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn blesh_top_block_update_repairs_legacy_order_before_helper() {
    let root = std::env::temp_dir().join(format!(
        "za-test-blesh-reorder-helper-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("create temp root");
    let rc_path = root.join(".bashrc");
    fs::write(
        &rc_path,
        format!(
            r#"{top_start}
legacy ble top
{top_end}

{helper_start}
{helper_body}
{helper_end}

export PATH=/tmp
"#,
            top_start = BLESH_BASH_INIT_TOP_START_MARKER,
            top_end = BLESH_BASH_INIT_TOP_END_MARKER,
            helper_start = IDE_TERMINAL_BASH_HELPER_START_MARKER,
            helper_body = ide_terminal_bash_helper_block(),
            helper_end = IDE_TERMINAL_BASH_HELPER_END_MARKER,
        ),
    )
    .expect("write rc");

    let change = upsert_managed_block(
        &rc_path,
        BLESH_BASH_INIT_TOP_START_MARKER,
        BLESH_BASH_INIT_TOP_END_MARKER,
        ManagedBlockPosition::AfterMarker(IDE_TERMINAL_BASH_HELPER_END_MARKER),
        &blesh_bash_init_top_block(std::path::Path::new("/tmp/blesh/ble.sh")),
    )
    .expect("update ble top");

    let content = fs::read_to_string(&rc_path).expect("read rc");
    let helper_index = content
        .find(IDE_TERMINAL_BASH_HELPER_START_MARKER)
        .expect("helper marker");
    let top_index = content
        .find(BLESH_BASH_INIT_TOP_START_MARKER)
        .expect("ble top marker");
    let path_index = content.find("export PATH=/tmp").expect("path line");

    assert_eq!(change, ManagedFileChange::Updated);
    assert!(helper_index < top_index);
    assert!(top_index < path_index);
    assert_eq!(content.matches(BLESH_BASH_INIT_TOP_START_MARKER).count(), 1);
    assert!(content.contains(r#"source -- '/tmp/blesh/ble.sh' --attach=none"#));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn starship_bash_init_is_inserted_before_blesh_attach_block() {
    let root = std::env::temp_dir().join(format!(
        "za-test-starship-before-blesh-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("create temp root");
    let rc_path = root.join(".bashrc");
    fs::write(
        &rc_path,
        format!(
            r#"export PATH=/tmp

{top_start}
source ble.sh --attach=none
{top_end}

alias ll='ls -l'

{bottom_start}
ble-attach
{bottom_end}
"#,
            top_start = BLESH_BASH_INIT_TOP_START_MARKER,
            top_end = BLESH_BASH_INIT_TOP_END_MARKER,
            bottom_start = BLESH_BASH_INIT_BOTTOM_START_MARKER,
            bottom_end = BLESH_BASH_INIT_BOTTOM_END_MARKER,
        ),
    )
    .expect("write rc");

    let change = upsert_managed_block(
        &rc_path,
        STARSHIP_BASH_INIT_START_MARKER,
        STARSHIP_BASH_INIT_END_MARKER,
        ManagedBlockPosition::BeforeMarker(BLESH_BASH_INIT_BOTTOM_START_MARKER),
        &starship_bash_init_block(std::path::Path::new("/tmp/starship")),
    )
    .expect("insert block");

    let content = fs::read_to_string(&rc_path).expect("read rc");
    let top_index = content
        .find(BLESH_BASH_INIT_TOP_START_MARKER)
        .expect("ble top marker");
    let starship_index = content
        .find(STARSHIP_BASH_INIT_START_MARKER)
        .expect("starship marker");
    let bottom_index = content
        .find(BLESH_BASH_INIT_BOTTOM_START_MARKER)
        .expect("ble bottom marker");

    assert_eq!(change, ManagedFileChange::Created);
    assert!(top_index < starship_index);
    assert!(starship_index < bottom_index);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn starship_bash_init_update_moves_block_above_blesh_attach_block() {
    let root = std::env::temp_dir().join(format!(
        "za-test-starship-reorder-blesh-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("create temp root");
    let rc_path = root.join(".bashrc");
    fs::write(
        &rc_path,
        format!(
            r#"export PATH=/tmp

{top_start}
source ble.sh --attach=none
{top_end}

{bottom_start}
ble-attach
{bottom_end}

{starship_start}
legacy starship block
{starship_end}
"#,
            top_start = BLESH_BASH_INIT_TOP_START_MARKER,
            top_end = BLESH_BASH_INIT_TOP_END_MARKER,
            bottom_start = BLESH_BASH_INIT_BOTTOM_START_MARKER,
            bottom_end = BLESH_BASH_INIT_BOTTOM_END_MARKER,
            starship_start = STARSHIP_BASH_INIT_START_MARKER,
            starship_end = STARSHIP_BASH_INIT_END_MARKER,
        ),
    )
    .expect("write rc");

    let change = upsert_managed_block(
        &rc_path,
        STARSHIP_BASH_INIT_START_MARKER,
        STARSHIP_BASH_INIT_END_MARKER,
        ManagedBlockPosition::BeforeMarker(BLESH_BASH_INIT_BOTTOM_START_MARKER),
        &starship_bash_init_block(std::path::Path::new("/tmp/starship")),
    )
    .expect("update block");

    let content = fs::read_to_string(&rc_path).expect("read rc");
    let starship_index = content
        .find(STARSHIP_BASH_INIT_START_MARKER)
        .expect("starship marker");
    let bottom_index = content
        .find(BLESH_BASH_INIT_BOTTOM_START_MARKER)
        .expect("ble bottom marker");

    assert_eq!(change, ManagedFileChange::Updated);
    assert!(starship_index < bottom_index);
    assert_eq!(content.matches(STARSHIP_BASH_INIT_START_MARKER).count(), 1);
    assert!(content.contains(r#"eval "$('/tmp/starship' init bash)""#));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn starship_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("starship")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("1.24.2").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(asset_name, format!("starship-{expected_target}.tar.gz"));
}

#[test]
fn sccache_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("sccache")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("0.15.0").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(
        asset_name,
        format!("sccache-v0.15.0-{expected_target}.tar.gz")
    );
}

#[test]
fn protoc_policy_expected_asset_name_matches_supported_zip() {
    let policy = find_tool_policy("protoc")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("35.1").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "linux-x86_64",
        ("linux", "aarch64") => "linux-aarch_64",
        ("macos", "x86_64") => "osx-x86_64",
        ("macos", "aarch64") => "osx-aarch_64",
        ("windows", "x86_64") => "win64",
        ("windows", "x86") => "win32",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(asset_name, format!("protoc-35.1-{expected_target}.zip"));
}

#[test]
fn yazi_policy_expected_asset_name_matches_supported_zip() {
    let policy = find_tool_policy("yazi")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("26.5.6").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("windows", "aarch64") => "aarch64-pc-windows-msvc",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(asset_name, format!("yazi-{expected_target}.zip"));
}

#[test]
fn actionlint_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("actionlint")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("1.7.12").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "linux_amd64",
        ("linux", "aarch64") => "linux_arm64",
        ("macos", "x86_64") => "darwin_amd64",
        ("macos", "aarch64") => "darwin_arm64",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(
        asset_name,
        format!("actionlint_1.7.12_{expected_target}.tar.gz")
    );
}

#[test]
fn git_cliff_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("git-cliff")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("2.12.0").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(
        asset_name,
        format!("git-cliff-2.12.0-{expected_target}.tar.gz")
    );
}

#[test]
fn cargo_release_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("cargo-release")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("1.1.1").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(
        asset_name,
        format!("cargo-release-v1.1.1-{expected_target}.tar.gz")
    );
}

#[test]
fn nextest_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("cargo-nextest")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("0.9.132").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("windows", "aarch64") => "aarch64-pc-windows-msvc",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(
        asset_name,
        format!("cargo-nextest-0.9.132-{expected_target}.tar.gz")
    );
}

#[test]
fn cargo_fuzz_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("cargo-fuzz")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("0.13.1").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(
        asset_name,
        format!("cargo-fuzz-0.13.1-{expected_target}.tar.gz")
    );
}

#[test]
fn motdyn_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("motdyn")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("1.0.8").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(asset_name, format!("motdyn-1.0.8-{expected_target}.tar.gz"));
}

#[test]
fn bottom_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("btm")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("0.12.3").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(asset_name, format!("bottom_{expected_target}.tar.gz"));
}

#[test]
fn bpftop_policy_expected_asset_name_matches_supported_binary() {
    let policy = find_tool_policy("bpftop")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("0.7.1").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(asset_name, format!("bpftop-{expected_target}"));
}

#[test]
fn hyperfine_policy_expected_asset_name_matches_supported_tarball() {
    let policy = find_tool_policy("hyperfine")
        .expect("policy")
        .github_release
        .expect("github policy");
    let asset_name =
        (policy.expected_asset_name.expect("asset resolver"))("1.20.0").expect("asset name");
    let expected_target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        other => panic!("unsupported local test platform: {other:?}"),
    };
    assert_eq!(
        asset_name,
        format!("hyperfine-v1.20.0-{expected_target}.tar.gz")
    );
}

#[test]
fn prune_non_active_versions_keeps_only_target_version() {
    let root = std::env::temp_dir().join(format!(
        "za-test-prune-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    let home = ToolHome {
        scope: ToolScope::User,
        store_dir: root.join("store"),
        current_dir: root.join("current"),
        bin_dir: root.join("bin"),
    };

    let old = ToolRef {
        name: "codex".to_string(),
        version: "0.104.0".to_string(),
    };
    let active = ToolRef {
        name: "codex".to_string(),
        version: "0.105.0".to_string(),
    };

    fs::create_dir_all(home.version_dir(&old)).expect("create old version dir");
    fs::create_dir_all(home.version_dir(&active)).expect("create active version dir");

    let removed = prune_non_active_versions(&home, &active).expect("prune versions");
    assert_eq!(removed, vec!["0.104.0".to_string()]);
    assert!(!home.version_dir(&old).exists());
    assert!(home.version_dir(&active).exists());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn activate_tool_rejects_non_executable_binary_payload() {
    let root = std::env::temp_dir().join(format!(
        "za-test-activate-broken-binary-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    let home = ToolHome {
        scope: ToolScope::User,
        store_dir: root.join("store"),
        current_dir: root.join("current"),
        bin_dir: root.join("bin"),
    };
    let previous = ToolRef {
        name: "rg".to_string(),
        version: "14.1.0".to_string(),
    };
    let broken = ToolRef {
        name: "rg".to_string(),
        version: "99.0.0".to_string(),
    };

    fs::create_dir_all(home.install_path(&previous).parent().expect("parent"))
        .expect("create previous dir");
    fs::write(home.install_path(&previous), "#!/bin/sh\n").expect("write previous binary");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        fs::set_permissions(
            home.install_path(&previous),
            fs::Permissions::from_mode(0o755),
        )
        .expect("chmod previous binary");
    }
    super::state::activate_tool(&home, &previous).expect("activate previous version");

    fs::create_dir_all(home.install_path(&broken)).expect("create broken payload directory");
    let err = super::state::activate_tool(&home, &broken).expect_err("reject directory payload");

    assert!(
        format!("{err:#}").contains("not an executable file"),
        "unexpected error: {err:#}"
    );
    assert_eq!(
        fs::read_to_string(home.current_file("rg")).expect("read current version"),
        "14.1.0\n"
    );
    assert!(
        home.active_path("rg").exists(),
        "previous active entry should remain available"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn activate_tool_links_package_payload_and_exposed_command() {
    let (root, home) = temp_tool_home("activate-codex-package");
    let tool = ToolRef {
        name: "codex".to_string(),
        version: "0.144.1".to_string(),
    };
    write_test_codex_package_payload(&home, &tool);

    super::state::activate_tool(&home, &tool).expect("activate codex package");

    assert_eq!(home.active_path("codex"), home.bin_path("codex"));
    assert!(
        home.current_package_path("codex").exists(),
        "package payload should be linked into current"
    );
    assert!(
        super::state::is_executable_file(&home.active_path("codex")),
        "codex command should be executable"
    );
    assert_eq!(
        fs::read_to_string(home.current_file("codex")).expect("read current version"),
        "0.144.1\n"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn validate_package_payload_rejects_incomplete_codex_package() {
    let (root, home) = temp_tool_home("validate-incomplete-codex-package");
    let tool = ToolRef {
        name: "codex".to_string(),
        version: "0.144.1".to_string(),
    };
    write_test_file(&home.package_payload_dir(&tool).join("bin/codex"), true);

    let err = super::validate_package_payload(&home, &tool).expect_err("reject incomplete package");

    assert!(
        format!("{err:#}").contains("bin/codex-code-mode-host"),
        "unexpected error: {err:#}"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn validate_package_payload_accepts_non_executable_blesh_entry() {
    let (root, home) = temp_tool_home("validate-blesh-source-entry");
    let tool = ToolRef {
        name: "ble.sh".to_string(),
        version: "nightly-20260711+d69e4d5".to_string(),
    };
    write_test_file(&home.package_payload_dir(&tool).join("ble.sh"), false);

    super::validate_package_payload(&home, &tool).expect("accept source-only package entry");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn collect_managed_tool_names_ignores_legacy_current_artifacts() {
    let root = std::env::temp_dir().join(format!(
        "za-test-current-artifacts-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    let home = ToolHome {
        scope: ToolScope::User,
        store_dir: root.join("store"),
        current_dir: root.join("current"),
        bin_dir: root.join("bin"),
    };

    fs::create_dir_all(&home.current_dir).expect("create current dir");
    fs::create_dir_all(home.name_dir("codex")).expect("create store dir");
    fs::write(home.current_file("rg"), "14.1.0\n").expect("write current version");
    fs::write(home.current_dir.join("za-self-backup-123"), [0_u8, 159]).expect("write backup");
    fs::write(home.current_dir.join("codex.tmp-current-123"), "0.1.0\n").expect("write temp");

    let names = collect_managed_tool_names(&home).expect("collect names");
    assert_eq!(names, vec!["codex".to_string(), "rg".to_string()]);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cleanup_legacy_current_dir_artifacts_removes_backup_and_temp_files() {
    let root = std::env::temp_dir().join(format!(
        "za-test-cleanup-current-artifacts-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos()
    ));
    let home = ToolHome {
        scope: ToolScope::User,
        store_dir: root.join("store"),
        current_dir: root.join("current"),
        bin_dir: root.join("bin"),
    };

    fs::create_dir_all(&home.current_dir).expect("create current dir");
    fs::create_dir_all(home.self_update_backup_dir()).expect("create backup dir");
    fs::write(home.current_dir.join("za-self-backup-123"), [0_u8, 159]).expect("write backup");
    fs::write(home.current_dir.join("codex.tmp-current-123"), "0.1.0\n").expect("write temp");
    fs::write(home.current_file("rg"), "14.1.0\n").expect("write current version");
    fs::write(
        home.self_update_backup_dir().join("za-self-backup-999"),
        [1_u8, 2_u8],
    )
    .expect("write nested backup");

    cleanup_legacy_current_dir_artifacts(&home).expect("cleanup artifacts");

    assert!(home.current_file("rg").exists());
    assert!(!home.current_dir.join("za-self-backup-123").exists());
    assert!(!home.current_dir.join("codex.tmp-current-123").exists());
    assert!(!home.self_update_backup_dir().exists());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn quayside_policy_matches_verified_release_archive() {
    let tool = ToolSpec::parse("quayside@0.1.9").unwrap();
    let policy = find_tool_policy(&tool.name).unwrap();
    assert_eq!(policy.layout, ToolLayout::Binary);
    assert!(policy.package.is_none());
    let release = policy.github_release.unwrap();
    assert_eq!(
        (release.owner, release.repo, release.tag_prefix),
        ("oksyd", "quayside", "")
    );
    assert_eq!(release.track, GithubReleaseTrack::VersionedTags);
    assert_eq!(
        release.verification,
        GithubReleaseVerification::RequiredSha256Digest
    );
    let asset = release.expected_asset_name.unwrap()(tool.version.as_deref().unwrap());
    match super::policy::quayside_target(std::env::consts::OS, std::env::consts::ARCH) {
        Ok(target) => assert_eq!(asset.unwrap(), format!("quayside-0.1.9-{target}.tar.gz")),
        Err(_) => assert!(asset.is_err()),
    }
}

#[test]
fn quayside_targets_match_published_platforms() {
    for (os, arch, expected) in [
        ("linux", "x86_64", "linux-x86_64-musl"),
        ("linux", "aarch64", "linux-aarch64-musl"),
        ("macos", "aarch64", "darwin-aarch64"),
    ] {
        assert_eq!(super::policy::quayside_target(os, arch).unwrap(), expected);
    }
    for (os, arch) in [
        ("macos", "x86_64"),
        ("windows", "x86_64"),
        ("linux", "arm"),
        ("freebsd", "x86_64"),
    ] {
        assert!(super::policy::quayside_target(os, arch).is_err());
    }
}

#[test]
fn tcping_release_asset_name_does_not_include_version() {
    let release = find_tool_policy("tcping").unwrap().github_release.unwrap();
    assert_eq!((release.owner, release.repo), ("oksyd", "tcping-rs"));
    let resolve = release.expected_asset_name.unwrap();
    let target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-musl",
        ("linux", "aarch64") => "aarch64-unknown-linux-musl",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        _ => {
            assert!(resolve("1.3.4").is_err());
            return;
        }
    };
    for version in ["1.3.4", "2.0.0"] {
        assert_eq!(resolve(version).unwrap(), format!("tcping-{target}.tar.gz"));
    }
}
