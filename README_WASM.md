# Delta WASM Build Instructions

This project has been prepared to work with WebAssembly (WASM), though the full integration requires additional work due to system-specific dependencies.

## Current Status

This fork of delta has been modified to:
- Extract core diff processing functionality into a library
- Add conditional compilation for WASM compatibility
- Add necessary WASM dependencies and features
- Create a JavaScript interface for the WASM build

## Dependencies Required for WASM Build

To build the WASM version, you need to install:

```bash
# Install wasm-pack if you haven't already
cargo install wasm-pack

# Also ensure you have node.js and npm
```

## Build Commands

```bash
# To build for WASM:
npm run build-wasm

# To build an optimized version:
npm run build-wasm-optimized
```

## Example Usage

After building, you can run a local server to test the WASM demo:

```bash
npm run serve
```

Then open your browser to http://localhost:8000/example_wasm.html

## Files Added for WASM Support

- `package.json` - Contains build scripts and dependencies
- `example_wasm.html` - Demonstrates the WASM functionality
- `src/lib.rs` - Contains the WASM-exported functions
- Updates to `Cargo.toml` - WASM dependencies and features

## Challenges with WASM Port

Delta has several system-dependent features that make WASM porting challenging:
- Process tree inspection for determining calling process
- File system access for git configuration
- Terminal interaction and paging
- External command execution

For a full WASM build, some functionality would need to be disabled or replaced with WASM-appropriate alternatives.

## Implementation Notes

The `process_diff` function provides the core functionality for processing diffs without requiring system-specific features, making it suitable for WASM environments.