# CLI Tools Collection

[![CI](https://github.com/cleisson-labs/cli_tools/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/cleisson-labs/cli_tools/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/cleisson-labs/cli_tools)](LICENSE)
[![Coverage report](https://img.shields.io/badge/coverage-C%20report-blue)](https://github.com/cleisson-labs/cli_tools/actions/workflows/tests.yml)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/cleisson-labs/cli_tools/badge)](https://scorecard.dev/viewer/?uri=github.com/cleisson-labs/cli_tools)

A multi-language set of focused command-line tools for everyday workflows.

## Tools

| Tool | Language | What it does | Build | Test |
| --- | --- | --- | --- | --- |
| `imgconvert` | Rust | Converts images to a target format with safe output-path validation. | `cd imgconvert && make build` | `cd imgconvert && make test` |
| `imgcrop` | Rust | Crops images to exact dimensions with optional proportion/framing controls. | `cd imgcrop && make build` | `cd imgcrop && make test` |
| `pypaste` | Rust | Compacts Python scripts for terminal pasting and copies output to clipboard. | `cd pypaste && make build` | `cd pypaste && make test` |
| `raw_http` | C (libcurl) | Sends raw HTTP requests from `.txt` files and prints/saves full responses. | `cd raw_http && make build` | `cd raw_http && make test` |
| `salarytable` | Rust | Builds a USD to BRL gross salary table from an hourly range via AwesomeAPI. | `cd salarytable && make build` | `cd salarytable && make test` |
| `workpay` | C (libcurl) | Calculates earnings from worked time and converts currencies via AwesomeAPI. | `cd workpay && make build` | `cd workpay && make test` |

Detailed per-tool docs:
- [imgconvert/README.md](imgconvert/README.md)
- [imgcrop/README.md](imgcrop/README.md)
- [pypaste/README.md](pypaste/README.md)
- [raw_http/README.md](raw_http/README.md)
- [salarytable/README.md](salarytable/README.md)
- [workpay/README.md](workpay/README.md)

## Prerequisites

### macOS
- Xcode Command Line Tools (`clang`, `make`, `install`)
- `curl`, `tar`
- Rust toolchain (`cargo`, `rustc`) for Rust tools (`imgconvert`, `imgcrop`, `pypaste`, `salarytable`)

Quick setup with Homebrew:

```bash
brew install rust
```

### C dependencies
- `raw_http` and `workpay` are linked with `libcurl`.
- On macOS, `libcurl` is typically available through system toolchains.

## Build and Test

Use the repository scripts from the repository root:

```bash
./.scripts/build_all.sh
./.scripts/test_all.sh
```

CI runs the same lint, build and test scripts on Linux and checks changed C
lines with clang-format's GNU style. For either C tool,
`make -C raw_http analyze` runs Cppcheck, `make -C raw_http sanitize CC=clang`
runs the tests with AddressSanitizer and UndefinedBehaviorSanitizer, and
`make -C raw_http coverage CC=gcc` prints a gcovr report. Replace `raw_http`
with `workpay` to check that tool. Coverage requires GCC and gcovr.

Install built binaries from a local clone:

```bash
./.scripts/add_to_local.sh -y "$HOME/.local/bin/"
```

## Public macOS install (no clone)

Use the installer script directly from GitHub:

```bash
curl -fsSL https://raw.githubusercontent.com/cleisson-labs/cli_tools/main/install-macos.sh | \
  bash -s -- -y
```

Install only selected tools into a user-local bin directory:

```bash
curl -fsSL https://raw.githubusercontent.com/cleisson-labs/cli_tools/main/install-macos.sh | \
  bash -s -- -y --tools imgcrop,pypaste
```

Installer behavior:
- Downloads a tarball from GitHub (no `git clone` required)
- Builds selected tools through `./.scripts/build_all.sh`
- Installs binaries to `--prefix` (default: `/usr/local/bin`)
- Uses `sudo` only when destination requires elevated permissions

Installer help:

```bash
bash install-macos.sh --help
```

## Quick Usage

`imgconvert`:

```bash
imgconvert ./photo.jpg webp ./out/photo.webp
```

`imgcrop`:

```bash
imgcrop ./photo.jpg --size 800x600
```

`pypaste`:

```bash
pypaste --stdout ./script.py
```

`raw_http`:

```bash
raw_http raw_http/example.txt
```

`salarytable`:

```bash
salarytable 35..45
```

`workpay`:

```bash
workpay --from USD --to BRL 25 08:30:45
```

## Repository Layout

```text
.
├── .scripts/      # helper scripts (test orchestration and local install utilities)
├── imgconvert/    # Rust image converter
├── imgcrop/       # Rust image cropper with framing controls
├── pypaste/       # Rust python compactor + clipboard integration
├── raw_http/      # C raw HTTP request sender using libcurl
├── salarytable/   # Rust USD to BRL salary table generator
└── workpay/       # C earnings + currency conversion CLI
```

## License

Apache License 2.0. See [LICENSE](LICENSE).
