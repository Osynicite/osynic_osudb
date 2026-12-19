#[allow(dead_code)]
mod common;

use common::{sample_collectiondb, sample_osudb, sample_scoresdb};

fn wasm_osu_fixture() -> Vec<u8> {
    let mut osu = sample_osudb(20250107);
    osu.unban_date = None;
    let beatmap = &mut osu.beatmaps[0];
    beatmap.last_played = None;
    beatmap.tags = None;
    beatmap.title_font = None;
    let mut bytes = Vec::new();
    osu.to_writer(&mut bytes)
        .expect("encode WASM OsuDB fixture");
    bytes
}

fn wasm_collection_fixture() -> Vec<u8> {
    let mut bytes = Vec::new();
    sample_collectiondb()
        .to_writer(&mut bytes)
        .expect("encode WASM CollectionDB fixture");
    bytes
}

fn wasm_scores_fixture() -> Vec<u8> {
    let mut bytes = Vec::new();
    sample_scoresdb()
        .to_writer(&mut bytes)
        .expect("encode WASM ScoresDB fixture");
    bytes
}

#[test]
fn committed_wasm_fixtures_match_their_generators() {
    assert_eq!(
        include_bytes!("../wasm/tests/fixtures/osu.db").as_slice(),
        wasm_osu_fixture().as_slice(),
        "regenerate wasm/tests/fixtures/osu.db when the fixture shape changes"
    );
    assert_eq!(
        include_bytes!("../wasm/tests/fixtures/collection.db").as_slice(),
        wasm_collection_fixture().as_slice(),
        "regenerate wasm/tests/fixtures/collection.db when the fixture shape changes"
    );
    assert_eq!(
        include_bytes!("../wasm/tests/fixtures/scores.db").as_slice(),
        wasm_scores_fixture().as_slice(),
        "regenerate wasm/tests/fixtures/scores.db when the fixture shape changes"
    );
}
