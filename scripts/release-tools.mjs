export const CRATE_NAME = "osynic_osudb";
export const WASM_PACKAGE_NAME = "osynic-osudb";
export const NPM_PACKAGE_NAME = "@osynicite/osynic-osudb";

const STABLE_VERSION = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;
const NPM_FILES = [
  "osynic_osudb.js",
  "osynic_osudb_bg.js",
  "osynic_osudb_bg.wasm",
  "osynic_osudb.d.ts",
];

export function assertStableVersion(value) {
  const version = String(value ?? "").trim();
  if (!STABLE_VERSION.test(version)) {
    throw new Error(
      `Invalid release version "${value}". Use a stable version such as 0.1.6.`,
    );
  }
  return version;
}

function versionParts(version) {
  return assertStableVersion(version).split(".").map(Number);
}

export function compareStableVersions(left, right) {
  const a = versionParts(left);
  const b = versionParts(right);
  for (let index = 0; index < a.length; index += 1) {
    if (a[index] !== b[index]) {
      return a[index] < b[index] ? -1 : 1;
    }
  }
  return 0;
}

export function extractReleaseNotes(changelog, version) {
  const expectedVersion = assertStableVersion(version);
  const lines = String(changelog).replace(/\r\n?/g, "\n").split("\n");
  const prefix = `## [${expectedVersion}] - `;
  const start = lines.findIndex(
    (line) =>
      line.startsWith(prefix) &&
      /^\d{4}-\d{2}-\d{2}$/.test(line.slice(prefix.length).trim()),
  );
  if (start === -1) {
    throw new Error(
      `CHANGELOG.md has no dated "## [${expectedVersion}] - YYYY-MM-DD" section.`,
    );
  }

  let end = start + 1;
  while (end < lines.length && !lines[end].startsWith("## ")) {
    end += 1;
  }
  const notes = lines.slice(start + 1, end).join("\n").trim();
  if (!notes) {
    throw new Error(`CHANGELOG.md section for ${expectedVersion} is empty.`);
  }
  return notes;
}

export function assertNpmPackageMetadata(metadata, version) {
  const expectedVersion = assertStableVersion(version);
  if (metadata.name !== NPM_PACKAGE_NAME) {
    throw new Error(
      `Unexpected npm package name "${metadata.name}"; expected "${NPM_PACKAGE_NAME}".`,
    );
  }
  if (metadata.version !== expectedVersion) {
    throw new Error(
      `npm package version "${metadata.version}" does not match requested version "${expectedVersion}".`,
    );
  }
  if (metadata.license !== "MIT") {
    throw new Error(`Unexpected npm package license "${metadata.license}".`);
  }
  const repositoryUrl = String(metadata.repository?.url ?? "");
  if (!/^https:\/\/github\.com\/osynicite\/osynic_osudb(?:\.git)?\/?$/i.test(repositoryUrl)) {
    throw new Error(`Unexpected npm repository URL "${repositoryUrl}".`);
  }
  const files = Array.isArray(metadata.files) ? metadata.files : [];
  for (const required of NPM_FILES) {
    if (!files.includes(required)) {
      throw new Error(`Generated npm package is missing "${required}" in files.`);
    }
  }
}
