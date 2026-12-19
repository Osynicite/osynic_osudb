use jiff::Timestamp;
use osynic_osudb::io::read::{datetime, datetime_to_windows_ticks, windows_ticks_to_datetime};

#[test]
fn windows_ticks_and_unix_epoch_use_the_correct_epoch_offset() {
    let unix_epoch = Timestamp::from_second(0).expect("Unix epoch is representable");
    let ticks = datetime_to_windows_ticks(&unix_epoch);
    assert_eq!(ticks, 621_355_968_000_000_000);
    assert_eq!(
        windows_ticks_to_datetime(ticks).expect("Unix epoch ticks are representable"),
        unix_epoch
    );
}

#[test]
fn windows_ticks_roundtrip_at_jiff_precision() {
    for source in [
        "2024-05-06T07:08:09.1234567Z",
        "1970-01-01T00:00:00.0000001Z",
        "9999-12-30T22:00:00Z",
    ] {
        let timestamp: Timestamp = source.parse().expect("timestamp parses");
        let ticks = datetime_to_windows_ticks(&timestamp);
        assert_eq!(
            windows_ticks_to_datetime(ticks).expect("roundtrip timestamp is representable"),
            timestamp,
            "roundtrip failed for {source}"
        );
    }
}

#[test]
fn windows_ticks_rounding_truncates_below_100_nanoseconds() {
    let timestamp: Timestamp = "2024-05-06T07:08:09.123456789Z"
        .parse()
        .expect("timestamp parses");
    let ticks = datetime_to_windows_ticks(&timestamp);
    let expected: Timestamp = "2024-05-06T07:08:09.1234567Z"
        .parse()
        .expect("truncated timestamp parses");
    assert_eq!(
        windows_ticks_to_datetime(ticks).expect("truncated timestamp is representable"),
        expected
    );
}

#[test]
fn timestamps_before_windows_epoch_are_clamped_to_zero() {
    let before_windows_epoch: Timestamp = "0000-12-31T23:59:59Z"
        .parse()
        .expect("year zero timestamp parses");
    assert_eq!(datetime_to_windows_ticks(&before_windows_epoch), 0);
}

#[test]
fn windows_ticks_outside_jiff_range_return_an_error() {
    assert!(windows_ticks_to_datetime(u64::MAX).is_err());
    assert!(datetime(&u64::MAX.to_le_bytes()).is_err());
}

#[test]
fn timestamps_still_serialize_as_rfc3339_strings() {
    let timestamp: Timestamp = "2024-05-06T07:08:09.123Z"
        .parse()
        .expect("timestamp parses");
    assert_eq!(
        serde_json::to_value(timestamp).expect("Timestamp serializes"),
        "2024-05-06T07:08:09.123Z"
    );
}
