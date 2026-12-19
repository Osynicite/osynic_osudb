#[allow(dead_code)]
mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use common::{sample_collectiondb, sample_osudb, sample_replay, sample_scoresdb};
use osynic_osudb::prelude::*;

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let id = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "osynic-osudb-write-safety-test-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create write safety test directory");
        Self(path)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.path(name);
        fs::write(&path, bytes).expect("write write-safety fixture");
        path
    }

    fn temp_files(&self) -> Vec<String> {
        fs::read_dir(&self.0)
            .expect("read test directory")
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name.ends_with(".tmp"))
            .collect()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_roundtrip<T>(path: &Path, original: &T, read: impl FnOnce(&Path) -> T)
where
    T: PartialEq + std::fmt::Debug,
{
    assert_eq!(&read(path), original);
}

#[test]
fn all_save_entry_points_roundtrip_and_replace_existing_files() {
    let temp = TempDir::new();

    let osu_path = temp.file("osu!.db", b"old osu data");
    let osu = sample_osudb(20250107);
    osu.save(&osu_path).expect("save OsuDB");
    assert_ne!(
        fs::read(&osu_path).expect("read saved OsuDB"),
        b"old osu data"
    );
    assert_roundtrip(&osu_path, &osu, |path| {
        OsuDB::from_file(path).expect("parse saved OsuDB")
    });

    let collections_path = temp.file("collection.db", b"old collection data");
    let collections = sample_collectiondb();
    collections
        .to_file(&collections_path)
        .expect("save CollectionDB");
    assert_ne!(
        fs::read(&collections_path).expect("read saved CollectionDB"),
        b"old collection data"
    );
    assert_roundtrip(&collections_path, &collections, |path| {
        CollectionDB::from_file(path).expect("parse saved CollectionDB")
    });

    let scores_path = temp.file("scores.db", b"old scores data");
    let scores = sample_scoresdb();
    scores.save(&scores_path).expect("save ScoresDB");
    assert_ne!(
        fs::read(&scores_path).expect("read saved ScoresDB"),
        b"old scores data"
    );
    assert_roundtrip(&scores_path, &scores, |path| {
        ScoresDB::from_file(path).expect("parse saved ScoresDB")
    });

    let replay_path = temp.file("sample.osr", b"old replay data");
    let replay = sample_replay(true);
    replay.save(&replay_path, Some(3)).expect("save Replay");
    assert_ne!(
        fs::read(&replay_path).expect("read saved Replay"),
        b"old replay data"
    );
    let saved_replay = Replay::from_file(&replay_path).expect("parse saved Replay");
    assert_eq!(saved_replay.replay_data, replay.replay_data);
    assert_eq!(saved_replay.timestamp, replay.timestamp);
    assert_eq!(saved_replay.score, replay.score);
    assert_eq!(saved_replay.player_name, replay.player_name);
    assert!(
        saved_replay
            .raw_replay_data
            .as_ref()
            .is_some_and(|bytes| !bytes.is_empty()),
        "saved standalone replay should contain compressed raw data"
    );

    assert!(
        temp.temp_files().is_empty(),
        "successful saves must not leave temporary files"
    );
}

#[test]
fn failed_save_to_directory_preserves_contents_and_cleans_up_temp_file() {
    let temp = TempDir::new();
    let target = temp.path("occupied.db");
    fs::create_dir(&target).expect("create occupied directory");
    fs::write(target.join("keep.txt"), b"keep").expect("write sentinel");

    let result = sample_osudb(20250107).save(&target);
    assert!(result.is_err(), "saving over a directory must fail");
    assert!(
        target.is_dir(),
        "the occupied directory must remain a directory"
    );
    assert_eq!(
        fs::read(target.join("keep.txt")).expect("read sentinel"),
        b"keep"
    );
    assert!(
        temp.temp_files().is_empty(),
        "failed save must remove its temporary file"
    );
}

#[test]
fn failed_save_to_missing_parent_does_not_create_destination() {
    let temp = TempDir::new();
    let target = temp.path("missing").join("osu!.db");

    let result = sample_osudb(20250107).save(&target);
    assert!(result.is_err(), "saving into a missing directory must fail");
    assert!(!target.exists(), "destination must not be created");
    assert!(
        temp.temp_files().is_empty(),
        "failed save must not leave temporary files"
    );
}
