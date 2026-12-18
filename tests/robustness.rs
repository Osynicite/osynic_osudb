mod common;

use std::io::Write;

use common::{encode_collectiondb, encode_osudb, encode_replay, encode_scoresdb, sample_replay};
use liblzma::write::XzEncoder;
use nom::Err as NomErr;
use osynic_osudb::io::read::uleb;
use osynic_osudb::prelude::*;

fn assert_all_truncated_prefixes_rejected(bytes: &[u8], parse: impl Fn(&[u8]) -> bool) {
    for prefix_len in 0..bytes.len() {
        assert!(
            !parse(&bytes[..prefix_len]),
            "a truncated prefix of {prefix_len} bytes was accepted"
        );
    }
}

#[test]
fn osudb_from_bytes_rejects_trailing_bytes_and_truncation() {
    let mut encoded = encode_osudb(20250107);
    assert!(OsuDB::from_bytes(&encoded).is_ok());
    assert_all_truncated_prefixes_rejected(&encoded, |bytes| OsuDB::from_bytes(bytes).is_ok());
    encoded.push(0);
    assert!(OsuDB::from_bytes(&encoded).is_err());
}

#[test]
fn collectiondb_from_bytes_rejects_trailing_bytes_and_truncation() {
    let mut encoded = encode_collectiondb();
    assert!(CollectionDB::from_bytes(&encoded).is_ok());
    assert_all_truncated_prefixes_rejected(&encoded, |bytes| {
        CollectionDB::from_bytes(bytes).is_ok()
    });
    encoded.extend_from_slice(b"junk");
    assert!(CollectionDB::from_bytes(&encoded).is_err());
}

#[test]
fn scoresdb_from_bytes_rejects_trailing_bytes_and_truncation() {
    let mut encoded = encode_scoresdb();
    assert!(ScoresDB::from_bytes(&encoded).is_ok());
    assert_all_truncated_prefixes_rejected(&encoded, |bytes| ScoresDB::from_bytes(bytes).is_ok());
    encoded.push(0xff);
    assert!(ScoresDB::from_bytes(&encoded).is_err());
}

#[test]
fn replay_from_bytes_rejects_trailing_bytes_and_truncation() {
    let mut encoded = encode_replay();
    assert!(Replay::from_bytes(&encoded).is_ok());
    assert_all_truncated_prefixes_rejected(&encoded, |bytes| Replay::from_bytes(bytes).is_ok());
    encoded.push(0);
    assert!(Replay::from_bytes(&encoded).is_err());
}

#[test]
fn scoresdb_with_huge_declared_score_count_fails_without_large_allocation() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&20250107_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u32.to_le_bytes());
    bytes.push(0x00); // None beatmap hash
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());

    assert!(ScoresDB::from_bytes(&bytes).is_err());
}

#[test]
fn scoresdb_with_huge_declared_beatmap_count_fails_without_large_allocation() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&20250107_u32.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());

    assert!(ScoresDB::from_bytes(&bytes).is_err());
}

#[test]
fn uleb_accepts_maximum_value_and_known_encoding() {
    let (remaining, value) = uleb(&[0xe5, 0x8e, 0x26]).expect("valid ULEB128");
    assert_eq!(value, 624_485);
    assert!(remaining.is_empty());

    let mut encoded = Vec::new();
    let mut value = usize::MAX;
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        encoded.push(byte);
        if value == 0 {
            break;
        }
    }
    let (remaining, decoded) = uleb(&encoded).expect("usize::MAX is encodable");
    assert!(remaining.is_empty());
    assert_eq!(decoded, usize::MAX);
}

#[test]
fn uleb_rejects_overflow_and_reports_truncation() {
    let overflow = [0xff; 12];
    assert!(matches!(uleb(&overflow), Err(NomErr::Failure(_))));
    assert!(matches!(uleb(&[0x80]), Err(NomErr::Incomplete(_))));
}

#[test]
fn replay_rejects_trailing_garbage_after_compressed_actions() {
    let mut encoder = XzEncoder::new(Vec::new(), 1);
    encoder
        .write_all(b"1|2|3|0,not-an-action")
        .expect("compress malformed action data");
    let compressed = encoder.finish().expect("finish compression");

    let mut replay = sample_replay(true);
    replay.replay_data = None;
    replay.raw_replay_data = Some(compressed);

    let mut bytes = Vec::new();
    replay
        .to_writer(&mut bytes, None)
        .expect("encode replay with raw data");

    assert!(Replay::from_bytes(&bytes).is_err());
}
