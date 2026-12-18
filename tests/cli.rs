mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use common::{encode_collectiondb, encode_osudb, encode_replay, encode_scoresdb};
use serde_json::Value;

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let id = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("osynic-osudb-cli-test-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).expect("create CLI test directory");
        Self(path)
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, bytes).expect("write CLI test fixture");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_osynic-osudb-cli"))
        .args(args)
        .output()
        .expect("run CLI binary")
}

fn path_arg(path: &Path) -> &str {
    path.to_str().expect("test path is UTF-8")
}

fn json_output(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("stdout is valid JSON")
}

fn failed_stderr(output: &Output) -> String {
    assert!(!output.status.success(), "CLI unexpectedly succeeded");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn help_lists_all_commands() {
    let output = run(&["--help"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for command in [
        "inspect",
        "beatmaps",
        "collections",
        "scores",
        "replay",
        "validate",
        "export",
        "interactive",
    ] {
        assert!(stdout.contains(command), "help missing {command}");
    }
}

#[test]
fn inspect_osudb_json_and_human_output() {
    let temp = TempDir::new();
    let path = temp.file("osu!.db", &encode_osudb(20250107));

    let json = json_output(&run(&["inspect", path_arg(&path), "--json"]));
    assert_eq!(json["kind"], "osu_db");
    assert_eq!(json["version"], 20250107_u32);
    assert_eq!(json["beatmap_count"], 1);
    assert_eq!(json["player_name"], "Test Player");
    assert_eq!(json["modes"]["Mania"], 1);

    let human = run(&["inspect", path_arg(&path)]);
    assert!(human.status.success());
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(text.contains("kind: osu_db"));
    assert!(text.contains("beatmaps: 1"));
}

#[test]
fn beatmaps_support_filters_and_pagination() {
    let temp = TempDir::new();
    let path = temp.file("osu!.db", &encode_osudb(20250107));

    let filtered = json_output(&run(&[
        "beatmaps",
        path_arg(&path),
        "--json",
        "--artist",
        "アーティスト",
        "--title",
        "タイトル",
        "--creator",
        "mapper",
        "--mode",
        "mania",
        "--min-stars",
        "4.2",
        "--limit",
        "1",
    ]));
    assert_eq!(filtered["total"], 1);
    assert_eq!(filtered["returned"], 1);
    assert_eq!(filtered["items"][0]["artist"], "アーティスト");
    assert_eq!(filtered["items"][0]["stars"], 4.25);

    let searched = json_output(&run(&[
        "beatmaps",
        path_arg(&path),
        "--json",
        "--search",
        "mapper",
    ]));
    assert_eq!(searched["total"], 1);

    let empty = json_output(&run(&[
        "beatmaps",
        path_arg(&path),
        "--json",
        "--creator",
        "nobody",
    ]));
    assert_eq!(empty["total"], 0);
    assert_eq!(empty["items"].as_array().map(Vec::len), Some(0));

    let beyond = json_output(&run(&[
        "beatmaps",
        path_arg(&path),
        "--json",
        "--offset",
        "99",
    ]));
    assert_eq!(beyond["returned"], 0);
    assert_eq!(beyond["offset"], 1);
}

#[test]
fn collections_and_scores_report_machine_readable_data() {
    let temp = TempDir::new();
    let collections_path = temp.file("collection.db", &encode_collectiondb());
    let collections = json_output(&run(&[
        "collections",
        path_arg(&collections_path),
        "--json",
        "--hashes",
    ]));
    assert_eq!(collections["kind"], "collection_db");
    assert_eq!(collections["total"], 2);
    assert_eq!(collections["items"][0]["name"], "Favourites 🎵");
    assert_eq!(
        collections["items"][0]["hashes"][0].as_str().map(str::len),
        Some(32)
    );
    assert!(collections["items"][1]["name"].is_null());

    let scores_path = temp.file("scores.db", &encode_scoresdb());
    let scores = json_output(&run(&[
        "scores",
        path_arg(&scores_path),
        "--json",
        "--limit",
        "1",
        "--limit-scores",
        "1",
    ]));
    assert_eq!(scores["kind"], "scores_db");
    assert_eq!(scores["beatmap_count"], 2);
    assert_eq!(scores["total_scores"], 1);
    assert_eq!(scores["returned"], 1);
    assert_eq!(scores["items"][0]["score_count"], 1);
    assert_eq!(
        scores["items"][0]["scores"][0]["player_name"],
        "Test Player"
    );
}

#[test]
fn replay_actions_can_be_paged() {
    let temp = TempDir::new();
    let path = temp.file("sample.osr", &encode_replay());

    let first = json_output(&run(&["replay", path_arg(&path), "--json", "--limit", "1"]));
    assert_eq!(first["kind"], "replay");
    assert_eq!(first["action_count"], 2);
    assert_eq!(first["returned_actions"], 1);
    assert_eq!(first["actions_truncated"], true);
    assert_eq!(first["actions"][0]["delta"], 0);
    assert_eq!(first["actions"][0]["z"], 3.0);

    let second = json_output(&run(&[
        "replay",
        path_arg(&path),
        "--json",
        "--limit",
        "1",
        "--offset",
        "1",
    ]));
    assert_eq!(second["returned_actions"], 1);
    assert_eq!(second["actions_truncated"], false);
    assert_eq!(second["actions"][0]["delta"], -16);
}

#[test]
fn validate_accepts_valid_files_and_rejects_trailing_bytes() {
    let temp = TempDir::new();
    let valid_path = temp.file("osu!.db", &encode_osudb(20250107));
    let valid = json_output(&run(&["validate", path_arg(&valid_path), "--json"]));
    assert_eq!(valid["valid"], true);
    assert_eq!(valid["kind"], "osu_db");

    let mut invalid_bytes = encode_osudb(20250107);
    invalid_bytes.push(0);
    let invalid_path = temp.file("broken.db", &invalid_bytes);
    let invalid = run(&["validate", path_arg(&invalid_path)]);
    let stderr = failed_stderr(&invalid);
    assert!(stderr.contains("error:"));
}

#[test]
fn unknown_filename_uses_content_detection_and_type_override() {
    let temp = TempDir::new();
    let path = temp.file("data.bin", &encode_collectiondb());
    let detected = json_output(&run(&["inspect", path_arg(&path), "--json"]));
    assert_eq!(detected["kind"], "collection_db");

    let mut empty = Vec::new();
    empty.extend_from_slice(&20250107_u32.to_le_bytes());
    empty.extend_from_slice(&0_u32.to_le_bytes());
    let ambiguous_path = temp.file("empty.bin", &empty);
    let ambiguous = run(&["inspect", path_arg(&ambiguous_path), "--json"]);
    let stderr = failed_stderr(&ambiguous);
    assert!(stderr.contains("multiple formats"));

    let overridden = json_output(&run(&[
        "inspect",
        path_arg(&ambiguous_path),
        "--json",
        "--type",
        "scores",
    ]));
    assert_eq!(overridden["kind"], "scores_db");
}

#[test]
fn commands_reject_the_wrong_database_kind() {
    let temp = TempDir::new();
    let path = temp.file("osu!.db", &encode_osudb(20250107));
    let output = run(&["collections", path_arg(&path)]);
    let stderr = failed_stderr(&output);
    assert!(stderr.contains("expected collection.db"));
}

#[test]
fn export_writes_json_and_refuses_to_overwrite_by_default() {
    let temp = TempDir::new();
    let input = temp.file("osu!.db", &encode_osudb(20250107));
    let original_input = fs::read(&input).expect("read original fixture");
    let output_path = temp.0.join("export.json");

    let first = run(&[
        "export",
        path_arg(&input),
        "--output",
        path_arg(&output_path),
        "--pretty",
    ]);
    assert!(
        first.status.success(),
        "export failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    let exported: Value =
        serde_json::from_slice(&fs::read(&output_path).expect("read export")).expect("export JSON");
    assert_eq!(exported["version"], 20250107_u32);
    assert_eq!(exported["beatmaps"].as_array().map(Vec::len), Some(1));

    let second = run(&[
        "export",
        path_arg(&input),
        "--output",
        path_arg(&output_path),
    ]);
    let stderr = failed_stderr(&second);
    assert!(stderr.contains("already exists"));

    let overwrite = run(&[
        "export",
        path_arg(&input),
        "--output",
        path_arg(&output_path),
        "--force",
    ]);
    assert!(overwrite.status.success());

    let same_file = run(&[
        "export",
        path_arg(&input),
        "--output",
        path_arg(&input),
        "--force",
    ]);
    let stderr = failed_stderr(&same_file);
    assert!(stderr.contains("must not overwrite the input file"));
    assert_eq!(fs::read(&input).expect("re-read input"), original_input);
}

#[test]
fn scripts_never_block_on_missing_arguments_or_interactive_mode() {
    let missing_command = Command::new(env!("CARGO_BIN_EXE_osynic-osudb-cli"))
        .output()
        .expect("run CLI without arguments");
    assert_eq!(missing_command.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&missing_command.stderr);
    assert!(stderr.contains("Usage:"));

    let interactive = run(&["interactive"]);
    let stderr = failed_stderr(&interactive);
    assert!(stderr.contains("interactive mode requires a terminal"));

    let json_interactive = run(&["--json", "interactive"]);
    let stderr = failed_stderr(&json_interactive);
    assert!(stderr.contains("interactive mode is for humans"));
}
