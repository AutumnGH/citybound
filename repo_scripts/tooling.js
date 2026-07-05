const util = require('util');
const { execSync, spawnSync } = require('child_process');

// Add cargo bin to PATH for Apple Silicon
process.env.PATH = process.env.HOME + '/.cargo/bin:' + process.env.PATH;

const NIGHTLY_VERSION = "nightly";
const NIGHTLY_VERSION_BROWSER = "nightly";
const CARGO_WEB_VERSION = "0.6.26";
let quiet = process.argv[2] == "-q";

let rustupV;
try {
    rustupV = execSync('rustup --version', { encoding: 'utf8' });
} catch (e) {
    rustupV = undefined
}

if (rustupV && rustupV.startsWith("rustup")) {
    !quiet && console.log("Rustup installed ✅ (OK)");
} else {
    console.log("Rustup missing! 🛑 (FAIL)");
    console.log("Please install from https://rustup.rs");
    process.exit(1);
}

function ensureRustNightly(nightly) {
    let rustupShow = execSync('rustup show', { encoding: 'utf8' });

    let activeToolchains = (rustupShow.match(/^(.+?)\s+\((?:directory override|active)(.+?)$/m) || [null, null])[1];

    if (activeToolchains && activeToolchains.includes(nightly)) {
        !quiet && console.log("Correct rust nightly set up ✅ (OK)");
        correctToolchain = true;
    } else {
        console.log("Wrong version of rust set up ❗️(!)");
        console.log(rustupShow.split(/\n/g).map(s => " | " + s).join("\n"));
        console.log("🔧 Overriding with correct nightly (only for this directory)...");

        // For Apple Silicon, use native aarch64 toolchain
        const nightlySuffix = process.platform === "win32"
            ? "-x86_64-pc-windows-msvc"
            : (process.platform === "darwin"
                ? (process.arch === "arm64"
                    ? "-aarch64-apple-darwin"
                    : "-x86_64-apple-darwin")
                : "-x86_64-unknown-linux-gnu");
        const fullVersion = nightly + nightlySuffix;

        console.log("> rustup override set " + fullVersion);
        spawnSync("rustup", ["override", "set", fullVersion], { stdio: 'inherit' });
        quiet = false;

        let rustupShow2 = execSync('rustup show', { encoding: 'utf8' });

        let activeToolchains2 = (rustupShow2.match(/^(.+?)\s+\((?:directory override|active)(.+?)$/m) || [null, null])[1];
        if (activeToolchains2 && activeToolchains2.includes(nightly)) {
            !quiet && console.log("Correct rust nightly set up ✅ (OK)");
        } else {
            console.log("Failed to install correct toolchain 🛑 (FAIL)");
            console.log("rustup show output:");
            console.log(rustupShow2);
            process.exit(1);
        }
    }
}

!quiet && console.log("Checking rust nightly for simulation");
ensureRustNightly(NIGHTLY_VERSION);

process.chdir('./cb_browser_ui');

!quiet && console.log("Checking rust nightly for browser");
ensureRustNightly(NIGHTLY_VERSION_BROWSER);

!quiet && console.log("Checking cargo-web version");

function checkCargoWeb(requiredVersion) {
    try {
        let cargoWebVersion = execSync('cargo-web --version', { encoding: 'utf8' });
        if (cargoWebVersion.includes(requiredVersion)) {
            return true;
        }
        return false;
    } catch (e) {
        console.log("Couldn't run cargo-web", e.message);
        return false;
    }
}

if (checkCargoWeb(CARGO_WEB_VERSION)) {
    !quiet && console.log("Correct cargo-web set up ✅ (OK)");
} else {
    !quiet && console.log("Correct cargo-web not installed yet ❗️(!)");
    console.log("🔧 Installing cargo-web from source (for Apple Silicon support)");

    // Install from source for Apple Silicon support
    spawnSync("cargo", ["install", "cargo-web", "--version", CARGO_WEB_VERSION, "--force"],
        { stdio: quiet ? 'ignore' : 'inherit' }
    );

    if (checkCargoWeb(CARGO_WEB_VERSION)) {
        !quiet && console.log("Correct cargo-web set up ✅ (OK)");
    } else {
        console.log("Failed to install cargo-web 🛑 (FAIL)");
        process.exit(1);
    }
}

process.chdir('..');

!quiet && console.log("🔧 Ensuring linting tools are installed...");
spawnSync("rustup", ["component", "add", "rustfmt-preview", "--toolchain", NIGHTLY_VERSION],
    { stdio: quiet ? 'ignore' : 'inherit' }
);
spawnSync("rustup", ["component", "add", "clippy-preview", "--toolchain", NIGHTLY_VERSION],
    { stdio: quiet ? 'ignore' : 'inherit' }
);
!quiet && console.log("Linting tools set up ✅ (OK)");