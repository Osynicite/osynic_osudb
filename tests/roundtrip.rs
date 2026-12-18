mod common;

use common::{
    encode_collectiondb, encode_osudb, encode_replay, encode_scoresdb, sample_collectiondb,
    sample_osudb, sample_replay, sample_scoresdb,
};
use osynic_osudb::prelude::*;

fn assert_osudb_roundtrip(version: u32) {
    let original = sample_osudb(version);
    let encoded = encode_osudb(version);
    let decoded = OsuDB::from_bytes(&encoded).expect("encoded OsuDB should decode");

    assert_eq!(decoded, original, "OsuDB round-trip failed for {version}");
}

#[test]
fn osudb_roundtrips_with_current_star_rating_format() {
    assert_osudb_roundtrip(20250107);
}

#[test]
fn osudb_roundtrips_with_legacy_star_rating_format() {
    assert_osudb_roundtrip(20240101);
}

#[test]
fn osudb_roundtrips_before_star_ratings_were_introduced() {
    assert_osudb_roundtrip(20140101);
}

#[test]
fn collectiondb_roundtrips() {
    let encoded = encode_collectiondb();
    let decoded = CollectionDB::from_bytes(&encoded).expect("encoded CollectionDB should decode");
    assert_eq!(decoded, sample_collectiondb());
}

#[test]
fn scoresdb_roundtrips() {
    let encoded = encode_scoresdb();
    let decoded = ScoresDB::from_bytes(&encoded).expect("encoded ScoresDB should decode");
    assert_eq!(decoded, sample_scoresdb());
}

#[test]
fn standalone_replay_roundtrips_and_decompresses_actions() {
    let original = sample_replay(true);
    let encoded = encode_replay();
    let decoded = Replay::from_bytes(&encoded).expect("encoded replay should decode");

    assert_eq!(decoded.mode, original.mode);
    assert_eq!(decoded.version, original.version);
    assert_eq!(decoded.beatmap_hash, original.beatmap_hash);
    assert_eq!(decoded.player_name, original.player_name);
    assert_eq!(decoded.score, original.score);
    assert_eq!(decoded.mods, original.mods);
    assert_eq!(decoded.timestamp, original.timestamp);
    assert_eq!(decoded.online_score_id, original.online_score_id);
    assert_eq!(decoded.replay_data, original.replay_data);
    assert!(decoded.raw_replay_data.is_some());
}
