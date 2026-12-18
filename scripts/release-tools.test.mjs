import assert from "node:assert/strict";
import test from "node:test";

import {
  NPM_PACKAGE_NAME,
  assertNpmPackageMetadata,
  assertStableVersion,
  compareStableVersions,
  extractReleaseNotes,
} from "./release-tools.mjs";

test("accepts stable SemVer release versions only", () => {
  assert.equal(assertStableVersion("0.1.6"), "0.1.6");
  assert.equal(assertStableVersion("1.0.0"), "1.0.0");
  for (const invalid of ["", "v0.1.6", "0.1", "0.1.6-rc.1", "01.2.3"]) {
    assert.throws(() => assertStableVersion(invalid), /Invalid release version/);
  }
});

test("orders stable versions numerically", () => {
  assert.equal(compareStableVersions("0.1.6", "0.1.5"), 1);
  assert.equal(compareStableVersions("0.2.0", "0.10.0"), -1);
  assert.equal(compareStableVersions("1.2.3", "1.2.3"), 0);
});

test("extracts the dated changelog section for the requested version", () => {
  const changelog = [
    "# Change Log",
    "",
    "## [Unreleased]",
    "",
    "- not released yet",
    "",
    "## [0.1.6] - 2026-12-18",
    "",
    "### Fixed",
    "- a bug",
    "",
    "## [0.1.5] - 2026-04-08",
    "",
    "- previous release",
  ].join("\n");

  const notes = extractReleaseNotes(changelog, "0.1.6");
  assert.match(notes, /### Fixed/);
  assert.match(notes, /- a bug/);
  assert.doesNotMatch(notes, /previous release/);
  assert.throws(() => extractReleaseNotes(changelog, "0.1.7"), /no dated/);
});

test("validates generated npm package metadata", () => {
  const metadata = {
    name: NPM_PACKAGE_NAME,
    version: "0.1.6",
    license: "MIT",
    repository: { url: "https://github.com/osynicite/osynic_osudb" },
    files: [
      "osynic_osudb_bg.wasm",
      "osynic_osudb.js",
      "osynic_osudb_bg.js",
      "osynic_osudb.d.ts",
    ],
  };
  assert.doesNotThrow(() => assertNpmPackageMetadata(metadata, "0.1.6"));
  assert.throws(
    () => assertNpmPackageMetadata({ ...metadata, version: "0.1.5" }, "0.1.6"),
    /does not match/,
  );
  assert.throws(
    () => assertNpmPackageMetadata({ ...metadata, files: [] }, "0.1.6"),
    /missing "osynic_osudb.js"/,
  );
});
