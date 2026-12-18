use chrono::{DateTime, TimeZone, Utc};
use osynic_osudb::entity::osu::field::modification::ModSet;
use osynic_osudb::entity::osu::field::time::TimingPoint;
use osynic_osudb::prelude::*;

pub fn timestamp(second: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 5, 6, 7, 8, second)
        .single()
        .expect("test timestamp is valid")
}

pub fn sample_actions() -> Vec<Action> {
    vec![
        Action {
            delta: 0,
            x: 12.5,
            y: 0.25,
            z: 3.0,
        },
        Action {
            delta: -16,
            x: -4.0,
            y: 384.0,
            z: 0.0,
        },
    ]
}

pub fn sample_replay(standalone: bool) -> Replay {
    Replay {
        mode: Mode::Mania,
        version: 20250107,
        beatmap_hash: Some("0123456789abcdef0123456789abcdef".to_owned()),
        player_name: Some("Test Player".to_owned()),
        replay_hash: Some("fedcba9876543210fedcba9876543210".to_owned()),
        count_300: 300,
        count_100: 25,
        count_50: 3,
        count_geki: 80,
        count_katsu: 40,
        count_miss: 1,
        score: 987_654,
        max_combo: 512,
        perfect_combo: false,
        mods: ModSet::empty().with(Mod::Hidden).with(Mod::DoubleTime),
        life_graph: Some("0|1|2".to_owned()),
        timestamp: timestamp(9),
        replay_data: standalone.then(sample_actions),
        raw_replay_data: None,
        online_score_id: 42,
    }
}

pub fn sample_collectiondb() -> CollectionDB {
    CollectionDB {
        version: 20250107,
        collections: vec![
            Collection {
                name: Some("Favourites 🎵".to_owned()),
                beatmap_hashes: vec![Some("a".repeat(32)), None],
            },
            Collection {
                name: None,
                beatmap_hashes: Vec::new(),
            },
        ],
    }
}

pub fn sample_scoresdb() -> ScoresDB {
    let mut replay = sample_replay(false);
    replay.raw_replay_data = None;
    ScoresDB {
        version: 20250107,
        beatmaps: vec![
            Scores {
                hash: Some("0123456789abcdef0123456789abcdef".to_owned()),
                scores: vec![replay],
            },
            Scores {
                hash: None,
                scores: Vec::new(),
            },
        ],
    }
}

fn sample_ratings(version: u32) -> Vec<(ModSet, f64)> {
    if version < 20140609 {
        Vec::new()
    } else {
        vec![
            (ModSet::empty(), 4.25),
            (
                ModSet::empty().with(Mod::Hidden).with(Mod::DoubleTime),
                6.75,
            ),
        ]
    }
}

pub fn sample_osudb(version: u32) -> OsuDB {
    let mut beatmap = Beatmap {
        artist_ascii: Some("Artist".to_owned()),
        artist_unicode: Some("アーティスト".to_owned()),
        title_ascii: Some("Title".to_owned()),
        title_unicode: Some("タイトル".to_owned()),
        creator: Some("Mapper".to_owned()),
        difficulty_name: Some("Expert".to_owned()),
        audio: Some("audio.mp3".to_owned()),
        hash: Some("0123456789abcdef0123456789abcdef".to_owned()),
        file_name: Some("Artist - Title (Mapper) [Expert].osu".to_owned()),
        status: RankedStatus::Ranked,
        hitcircle_count: 123,
        slider_count: 45,
        spinner_count: 2,
        last_modified: timestamp(1),
        approach_rate: 9.0,
        circle_size: 4.0,
        hp_drain: 6.0,
        overall_difficulty: 8.0,
        slider_velocity: 1.4,
        std_ratings: sample_ratings(version),
        taiko_ratings: sample_ratings(version),
        ctb_ratings: sample_ratings(version),
        mania_ratings: sample_ratings(version),
        drain_time: 180,
        total_time: 240,
        preview_time: 10_000,
        timing_points: vec![TimingPoint {
            bpm: 180.0,
            offset: 1_250.0,
            inherits: false,
        }],
        beatmap_id: -12,
        beatmapset_id: -34,
        thread_id: 56,
        std_grade: Grade::A,
        taiko_grade: Grade::B,
        ctb_grade: Grade::C,
        mania_grade: Grade::D,
        local_beatmap_offset: 7,
        stack_leniency: 0.7,
        mode: Mode::Mania,
        song_source: Some("Source".to_owned()),
        tags: Some("tag one tag two".to_owned()),
        online_offset: 8,
        title_font: Some("Font".to_owned()),
        last_played: Some(timestamp(2)),
        is_osz2: true,
        folder_name: Some("folder".to_owned()),
        last_online_check: timestamp(3),
        ignore_sounds: true,
        ignore_skin: false,
        disable_storyboard: true,
        disable_video: false,
        visual_override: true,
        mysterious_short: (version < 20140609).then_some(7),
        mysterious_last_modified: 99,
        mania_scroll_speed: 20,
    };
    if version < 20140609 {
        beatmap.approach_rate = 5.0;
        beatmap.circle_size = 4.0;
        beatmap.hp_drain = 6.0;
        beatmap.overall_difficulty = 8.0;
    }

    OsuDB {
        version,
        folder_count: 1,
        unban_date: Some(timestamp(4)),
        player_name: Some("Test Player".to_owned()),
        beatmaps: vec![beatmap],
        user_permissions: 1024,
    }
}

pub fn encode_osudb(version: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    sample_osudb(version)
        .to_writer(&mut bytes)
        .expect("sample OsuDB should encode");
    bytes
}

pub fn encode_collectiondb() -> Vec<u8> {
    let mut bytes = Vec::new();
    sample_collectiondb()
        .to_writer(&mut bytes)
        .expect("sample CollectionDB should encode");
    bytes
}

pub fn encode_scoresdb() -> Vec<u8> {
    let mut bytes = Vec::new();
    sample_scoresdb()
        .to_writer(&mut bytes)
        .expect("sample ScoresDB should encode");
    bytes
}

pub fn encode_replay() -> Vec<u8> {
    let mut bytes = Vec::new();
    sample_replay(true)
        .to_writer(&mut bytes, None)
        .expect("sample replay should encode");
    bytes
}
