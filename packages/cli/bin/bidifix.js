#!/usr/bin/env node
// BidiFix npm installer: download the latest Windows setup executable from
// GitHub Releases, verify it against the published SHA256SUMS.txt, and
// launch it. The installed app itself is fully offline; this script is the
// only network step and it only talks to github.com.
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const REPO = "islam-abdo-1/BidiFix";
const SETUP_NAME = "BidiFix-setup.exe";
const SETUP_URL = `https://github.com/${REPO}/releases/latest/download/${SETUP_NAME}`;
const SUMS_URL = `https://github.com/${REPO}/releases/latest/download/SHA256SUMS.txt`;

const here = path.dirname(fileURLToPath(import.meta.url));
const KNOWN_FLAGS = new Set(["--help", "-h", "--version", "-v", "--dry-run", "--no-launch"]);
const args = new Set(process.argv.slice(2));
const unknownFlags = [...args].filter((flag) => !KNOWN_FLAGS.has(flag));
if (unknownFlags.length > 0) {
  console.error(`Unknown option(s): ${unknownFlags.join(", ")}. Run with --help for usage.`);
  process.exit(1);
}

function pkgVersion() {
  try {
    return JSON.parse(readFileSync(path.join(here, "..", "package.json"), "utf8")).version;
  } catch {
    return "unknown";
  }
}

function printHelp() {
  console.log(`BidiFix installer (version ${pkgVersion()})

Downloads the latest BidiFix Windows installer from GitHub Releases,
verifies its SHA-256 checksum against the published SHA256SUMS.txt,
and launches it.

Usage: npx bidifix [options]

Options:
  --dry-run     Print the download/checksum URLs and the expected hash, then exit
  --no-launch   Download and verify, but do not launch the installer
  --help        Show this help
  --version     Show the installer package version

Note: BidiFix releases are currently unsigned, so Windows SmartScreen may
warn about an unknown publisher. Choose "More info" -> "Run anyway", or
install the signed build from the Microsoft Store when available.
`);
}

async function fetchText(url) {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`GET ${url} failed with HTTP ${response.status}`);
  }
  return response.text();
}

async function expectedHash() {
  const sums = await fetchText(SUMS_URL);
  for (const line of sums.split(/\r?\n/)) {
    const match = /^([0-9a-f]{64})\s+\*?(\S+)$/i.exec(line.trim());
    if (match && match[2] === SETUP_NAME) {
      return match[1].toLowerCase();
    }
  }
  throw new Error(`No ${SETUP_NAME} entry found in SHA256SUMS.txt`);
}

async function main() {
  if (args.has("--help") || args.has("-h")) {
    printHelp();
    return;
  }
  if (args.has("--version") || args.has("-v")) {
    console.log(pkgVersion());
    return;
  }

  const dryRun = args.has("--dry-run");
  if (!dryRun && process.platform !== "win32") {
    console.error("BidiFix is a Windows app; this installer only runs on Windows.");
    process.exit(1);
  }

  const hash = await expectedHash();
  if (dryRun) {
    console.log(`Installer: ${SETUP_URL}`);
    console.log(`Checksums: ${SUMS_URL}`);
    console.log(`Expected SHA-256 (${SETUP_NAME}): ${hash}`);
    return;
  }

  console.log("Downloading BidiFix...");
  const response = await fetch(SETUP_URL);
  if (!response.ok) {
    throw new Error(`GET ${SETUP_URL} failed with HTTP ${response.status}`);
  }
  const bytes = Buffer.from(await response.arrayBuffer());

  const actual = createHash("sha256").update(bytes).digest("hex");
  if (actual !== hash) {
    console.error(`Checksum mismatch! Expected ${hash}, got ${actual}. Aborting.`);
    process.exit(1);
  }
  console.log("Checksum verified.");

  const dir = path.join(os.tmpdir(), "bidifix-installer");
  await mkdir(dir, { recursive: true });
  const dest = path.join(dir, SETUP_NAME);
  await writeFile(dest, bytes);
  console.log(`Saved to ${dest}`);

  if (args.has("--no-launch")) {
    console.log("Skipping launch (--no-launch). Run the saved installer when ready.");
    return;
  }

  const child = spawn(dest, [], { detached: true, stdio: "ignore" });
  child.on("error", (error) => {
    console.error(`bidifix: could not launch the installer: ${error.message}`);
    process.exit(1);
  });
  child.unref();
  console.log("Installer launched. Follow the setup wizard to finish.");
}

main().catch((error) => {
  console.error(`bidifix: ${error.message}`);
  process.exit(1);
});
