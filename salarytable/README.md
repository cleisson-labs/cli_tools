# Salarytable

## Overview

`salarytable` is a Rust CLI that fetches the current commercial USD to BRL exchange rate from AwesomeAPI (`https://economia.awesomeapi.com.br/json/last/USD-BRL`) and prints a gross salary table for an inclusive hourly USD range.

It prints a summary header with the exchange rate (including source and timestamp when fetched from AwesomeAPI) and the calculation schedule, followed by five right-aligned columns:

1. `Dólar / hora (US$)`
2. `Dólar / mês (US$)`
3. `Reais / mês (R$)`
4. `Dólar / ano (US$)`
5. `Reais / ano (R$)`

Monetary values are formatted with two decimal places and consistent `pt-BR` separators (for example, `US$ 4.333,33` and `R$ 24.974,73`).

## Build

```bash
make build
```

This creates the executable at:

- `salarytable/salarytable`

## Test

```bash
make test
```

## Install

From the repository root, after building:

```bash
install -m 0755 salarytable/salarytable "$HOME/.local/bin/salarytable"
```

Or install via the macOS installer script:

```bash
curl -fsSL https://raw.githubusercontent.com/cleisson-labs/cli_tools/main/install-macos.sh | \
  bash -s -- -y --tools salarytable --prefix "$HOME/.local/bin"
```

## Usage

```bash
salarytable <START..END> [--rate <VALUE>] [--step <VALUE>] [--hours-per-week <VALUE>] [--weeks-per-year <VALUE>] [--format <table|markdown|json>]
```

- `<START..END>` is inclusive and accepts both `START..END` and `START...END` (for example, `35..45` generates 11 rows from US$ 35 to US$ 45).
- Bounds and numeric options must be finite numbers greater than `0`, with `START <= END`.
- Invalid inputs exit with a non-zero status and a clear error message on `stderr`.

## Options and Defaults

| Option | Description | Default |
| --- | --- | --- |
| `--rate <VALUE>` | Manual USD/BRL exchange rate (skips the HTTP request for offline use or simulations). | Live AwesomeAPI `bid` |
| `--step <VALUE>` | Increment between hourly USD rows. | `1` |
| `--hours-per-week <VALUE>` | Hours worked per week. | `40` |
| `--weeks-per-year <VALUE>` | Weeks worked per year. | `52` |
| `--format <FORMAT>` | Output format: `table`, `markdown`, or `json`. | `table` |
| `-h`, `--help` | Show usage help and exit. | — |

## Formulas

Using the gross salary schedule convention (`40h/semana × 52 semanas = 2.080h/ano`, `173,33h/mês` by default):

- `usd_year = usd_hour * hours_per_week * weeks_per_year`
- `usd_month = usd_year / 12`
- `brl_year = usd_year * rate`
- `brl_month = usd_month * rate`

Values are computed in full precision and rounded only when formatted.

## Examples

```bash
# Live USD/BRL quote from AwesomeAPI
salarytable 35..45

# Offline simulation with a fixed exchange rate
salarytable 25..45 --rate 5.7634

# Copy-friendly Markdown table
salarytable 35..45 --format markdown

# Three-dot syntax, custom increment, and JSON output
salarytable 35...45 --rate 5.7634 --step 2.5 --format json
```

## Repository Workflow

From the repository root:

```bash
./.scripts/lint_all.sh salarytable
./.scripts/build_all.sh salarytable
./.scripts/test_all.sh
```

## License

This project is licensed under the Apache License 2.0.

- Commercial and non-commercial use, modification, and redistribution are allowed under the license terms.
- Full terms: [../LICENSE](../LICENSE)
