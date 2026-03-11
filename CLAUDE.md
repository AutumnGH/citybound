# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Citybound is a city building game with a focus on realism, collaborative planning, and microscopic simulation details. It uses a Rust backend with a browser-based UI.

## Build Commands

### Prerequisites
```bash
npm run ensure-tooling
```

### Development
Run these in parallel in two separate terminals:
- `npm run watch-browser` - Continuously builds the browser UI (recompile after changes, reload browser)
- `npm start` - Builds and runs the server

### Full Build
```bash
npm run build
```

### Linting
```bash
npm run lint        # Auto-fix formatting issues
npm run lint-check # Check without fixing
```

The lint process runs both `cargo clippy` (best practices) and `cargo fmt` (formatting) on the server code and cb_browser_ui.

### Other Commands
- `npm run build-server` - Build server only (debug)
- `npm run build-server-bundle` - Build with embedded assets
- `npm run clean-codegen` - Delete generated `kay_auto.rs` files

## Architecture

### Crate Structure

The project is a Rust workspace with these crates:

- **cb_simulation** - Core simulation engine containing: transport, planning, economy, land_use, environment, and dimensions modules
- **cb_planning** - City planning system and construction management
- **cb_util** - Utilities including logging
- **cb_time** - Time system
- **cb_browser_ui** - Browser UI compiled to WASM (excluded from workspace)

### Key Technologies

- **kay** - Actor system for concurrent simulation (version 0.5.1)
- **descartes** - 2D/3D geometry library
- **compact** - Memory-efficient serialization
- **stdweb** - Rust-to-WASM compilation for browser UI

### Code Generation

The project uses `kay_codegen` which generates `kay_auto.rs` files. These are auto-generated and should be regenerated after modifying actor definitions:
```bash
npm run clean-codegen  # Delete old generated files
# Then rebuild - build.rs will regenerate them
```

### Entry Points

- **Server**: [cb_server/main.rs](cb_server/main.rs) - Main server binary
- **Browser UI**: [cb_browser_ui/src/lib.rs](cb_browser_ui/src/lib.rs) - WASM entry point
- **Simulation setup**: [cb_simulation/src/lib.rs](cb_simulation/src/lib.rs) - `setup_common()` and `spawn_for_server()` functions

### Frontend Stack

The browser UI uses:
- React with TypeScript
- Compiled to WASM via stdweb
- Served by the Rust server using rouille