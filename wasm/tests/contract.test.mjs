import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const pkgDir = process.env.WASM_PKG_DIR;
assert.ok(pkgDir, "WASM_PKG_DIR must point to the wasm-pack --target nodejs output");
const wasm = require(path.join(pkgDir, "osynic_osudb.js"));
const readFixture = (name) =>
  fs.readFileSync(fileURLToPath(new URL(`./fixtures/${name}`, import.meta.url)));

test("OsuDB.toObject uses null for None and RFC 3339 strings for timestamps", () => {
  const db = new wasm.OsuDB(new Uint8Array(readFixture("osu.db")));
  try {
    const data = db.toObject();
    assert.ok(Array.isArray(data.beatmaps));
    assert.equal(data.unban_date, null);
    assert.equal(Object.hasOwn(data, "unban_date"), true);

    const beatmap = data.beatmaps[0];
    assert.equal(beatmap.last_modified, "2024-05-06T07:08:01Z");
    assert.equal(beatmap.last_online_check, "2024-05-06T07:08:03Z");
    assert.equal(typeof beatmap.last_modified, "string");
    assert.equal(beatmap.last_played, null);
    assert.equal(Object.hasOwn(beatmap, "last_played"), true);
    assert.equal(beatmap.tags, null);
    assert.equal(beatmap.title_font, null);
  } finally {
    db.free();
  }
});

test("CollectionDB.toObject uses null for None names and hash entries", () => {
  const db = new wasm.CollectionDB(new Uint8Array(readFixture("collection.db")));
  try {
    const data = db.toObject();
    assert.ok(Array.isArray(data.collections));
    assert.equal(data.collections[0].name, "Favourites 🎵");
    assert.equal(data.collections[1].name, null);
    assert.equal(data.collections[0].beatmap_hashes[0].length, 32);
    assert.equal(data.collections[0].beatmap_hashes[1], null);
  } finally {
    db.free();
  }
});

test("ScoresDB.toObject keeps timestamps as strings and None hashes as null", () => {
  const db = new wasm.ScoresDB(new Uint8Array(readFixture("scores.db")));
  try {
    const data = db.toObject();
    assert.ok(Array.isArray(data.beatmaps));
    assert.equal(data.beatmaps[1].hash, null);
    const replay = data.beatmaps[0].scores[0];
    assert.equal(replay.timestamp, "2024-05-06T07:08:09Z");
    assert.equal(replay.life_graph, "0|1|2");
    assert.equal(replay.raw_replay_data, null);
  } finally {
    db.free();
  }
});

test("generated TypeScript declarations keep nullable Option and timestamp types", () => {
  const dts = fs.readFileSync(path.join(pkgDir, "osynic_osudb.d.ts"), "utf8");
  assert.match(dts, /unban_date: string \| null;/);
  assert.match(dts, /last_played: string \| null;/);
  assert.match(dts, /last_modified: string;/);
  assert.match(dts, /tags: string \| null;/);
  assert.match(dts, /beatmap_hashes: \(string \| null\)\[\];/);
});
