# Mise Commands Reference

Quick reference for all available mise tasks. Run `mise tasks` to see all available commands.

## Installation

```bash
# Install mise if you haven't already
curl https://mise.run | sh

# Install project tools (Rust)
mise install
```

## Common Commands

### Building

```bash
mise run build              # Build the library
mise run build-release      # Build in release mode
mise run check              # Quick compile check
mise run clean              # Clean build artifacts
```

### Testing

```bash
mise run test                   # Run all tests
mise run test:verbose           # Run tests with output
mise run test:integration       # Run integration tests only
```

### Code Quality

```bash
mise run lint               # Run clippy linter
mise run lint:fix           # Auto-fix clippy warnings
mise run format             # Format code
mise run format:check       # Check formatting
mise run fix                # Auto-fix format + clippy
```

### Verification

```bash
mise run verify             # Run all checks (check, test, lint, format)
mise run ci                 # Run full CI pipeline locally
mise run dev                # Quick dev checks (check, test, clippy)
```

### Examples

```bash
mise run example            # Run with Claude fixture
mise run example:codex      # Run with Codex fixture
mise run example:copilot    # Run with Copilot fixture
```

Or with custom file:
```bash
cargo run --example extract path/to/session.jsonl
```

### Documentation

```bash
mise run doc                # Generate and open docs
mise run doc:build          # Generate docs only
```

### Dependencies

```bash
mise run audit              # Check for security vulnerabilities
mise run outdated           # Check for outdated dependencies
mise run tree               # Show dependency tree
```

### Development Workflow

```bash
mise run watch              # Watch for changes and run tests
mise run watch:check        # Watch for changes and run check
```

### Installation

```bash
mise run install            # Install the library locally
```

### Optional Tools

Some commands require additional cargo tools:

```bash
# Install optional tools
cargo install cargo-watch      # For watch commands
cargo install cargo-tarpaulin  # For coverage
cargo install cargo-audit      # For security audits
cargo install cargo-outdated   # For dependency checks
```

## Quick Workflows

### Before Committing
```bash
mise run fix     # Auto-fix issues
mise run verify  # Run all checks
```

### Full CI Check
```bash
mise run ci
```

### Development Loop
```bash
mise run watch   # In one terminal
```

## Environment Variables

The following environment variables are set automatically:

- `RUST_BACKTRACE=1` - Enable backtraces for debugging
