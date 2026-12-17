use std::env;

use salarytable::{
    build_report, fetch_usd_brl_rate, parse_range, render_report, AppError, ExchangeRate,
    HourlyRange, OutputFormat, WorkSchedule, DEFAULT_HOURS_PER_WEEK, DEFAULT_STEP,
    DEFAULT_WEEKS_PER_YEAR,
};

#[derive(Debug, PartialEq)]
struct CliArgs {
    range: HourlyRange,
    rate: Option<f64>,
    step: f64,
    schedule: WorkSchedule,
    format: OutputFormat,
}

#[derive(Default)]
struct RawOptions {
    range: Option<HourlyRange>,
    rate: Option<f64>,
    step: Option<f64>,
    hours_per_week: Option<f64>,
    weeks_per_year: Option<f64>,
    format: Option<OutputFormat>,
}

#[derive(Debug, PartialEq, Eq)]
enum ParseError {
    Help(String),
    Message(String),
}

fn main() {
    match parse_args(env::args()) {
        Ok(args) => {
            if let Err(error) = execute(args) {
                eprintln!("Error: {error}");
                std::process::exit(1);
            }
        }
        Err(ParseError::Help(help_text)) => println!("{help_text}"),
        Err(ParseError::Message(message)) => {
            eprintln!("Error: {message}");
            eprintln!("{}", usage("salarytable"));
            std::process::exit(1);
        }
    }
}

fn execute(args: CliArgs) -> Result<(), AppError> {
    let exchange = match args.rate {
        Some(rate) => ExchangeRate::manual(rate),
        None => fetch_usd_brl_rate()?,
    };
    let report = build_report(args.range, args.step, args.schedule, exchange)?;
    let rendered = render_report(&report, args.format)?;
    println!("{rendered}");
    Ok(())
}

fn parse_args<I>(args: I) -> Result<CliArgs, ParseError>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    let executable = args.next().unwrap_or_else(|| "salarytable".to_string());
    let mut raw = RawOptions::default();

    while let Some(arg) = args.next() {
        handle_arg(&arg, &mut args, &mut raw, &executable)?;
    }

    let range = raw.range.ok_or_else(|| {
        ParseError::Message("missing required <START..END> range (example: 35..45)".to_string())
    })?;

    Ok(CliArgs {
        range,
        rate: raw.rate,
        step: raw.step.unwrap_or(DEFAULT_STEP),
        schedule: WorkSchedule {
            hours_per_week: raw.hours_per_week.unwrap_or(DEFAULT_HOURS_PER_WEEK),
            weeks_per_year: raw.weeks_per_year.unwrap_or(DEFAULT_WEEKS_PER_YEAR),
        },
        format: raw.format.unwrap_or(OutputFormat::Table),
    })
}

fn handle_arg<I>(
    arg: &str,
    args: &mut I,
    raw: &mut RawOptions,
    executable: &str,
) -> Result<(), ParseError>
where
    I: Iterator<Item = String>,
{
    match arg {
        "-h" | "--help" => Err(ParseError::Help(usage(executable))),
        "--rate" => set_positive_f64(&mut raw.rate, "--rate", args),
        "--step" => set_positive_f64(&mut raw.step, "--step", args),
        "--hours-per-week" => set_positive_f64(&mut raw.hours_per_week, "--hours-per-week", args),
        "--weeks-per-year" => set_positive_f64(&mut raw.weeks_per_year, "--weeks-per-year", args),
        "--format" => set_format(&mut raw.format, args),
        _ if arg.starts_with('-') && !arg.contains("..") => {
            Err(ParseError::Message(format!("unknown option: {arg}")))
        }
        _ => set_range(&mut raw.range, arg),
    }
}

fn set_range(slot: &mut Option<HourlyRange>, raw: &str) -> Result<(), ParseError> {
    if slot.is_some() {
        return Err(ParseError::Message(format!(
            "unexpected positional argument: {raw}. expected a single <START..END> range"
        )));
    }
    let parsed = parse_range(raw).map_err(|error| ParseError::Message(error.to_string()))?;
    *slot = Some(parsed);
    Ok(())
}

fn set_positive_f64<I>(
    slot: &mut Option<f64>,
    option: &'static str,
    args: &mut I,
) -> Result<(), ParseError>
where
    I: Iterator<Item = String>,
{
    if slot.is_some() {
        return Err(ParseError::Message(format!(
            "{option} provided more than once"
        )));
    }
    let raw = next_value(args, option)?;
    let value: f64 = raw.trim().parse().map_err(|_| {
        ParseError::Message(format!(
            "invalid value for {option} '{raw}': expected a number"
        ))
    })?;
    if !value.is_finite() || value <= 0.0 {
        return Err(ParseError::Message(format!(
            "invalid value for {option} '{raw}': must be a finite number greater than 0"
        )));
    }
    *slot = Some(value);
    Ok(())
}

fn set_format<I>(slot: &mut Option<OutputFormat>, args: &mut I) -> Result<(), ParseError>
where
    I: Iterator<Item = String>,
{
    if slot.is_some() {
        return Err(ParseError::Message(
            "--format provided more than once".to_string(),
        ));
    }
    let raw = next_value(args, "--format")?;
    let parsed =
        OutputFormat::parse(&raw).map_err(|error| ParseError::Message(error.to_string()))?;
    *slot = Some(parsed);
    Ok(())
}

fn next_value<I>(args: &mut I, option: &str) -> Result<String, ParseError>
where
    I: Iterator<Item = String>,
{
    args.next()
        .ok_or_else(|| ParseError::Message(format!("missing value for {option}")))
}

fn usage(executable: &str) -> String {
    format!(
        concat!(
            "Usage: {executable} <START..END> [options]\n\n",
            "Displays a USD to BRL gross salary table for an inclusive hourly USD range.\n",
            "Accepts both START..END and START...END.\n\n",
            "Options:\n",
            "  --rate <VALUE>            Manual USD/BRL exchange rate (skips API call)\n",
            "  --step <VALUE>            Hourly increment between rows (default: {DEFAULT_STEP})\n",
            "  --hours-per-week <VALUE>  Worked hours per week (default: {DEFAULT_HOURS_PER_WEEK})\n",
            "  --weeks-per-year <VALUE>  Worked weeks per year (default: {DEFAULT_WEEKS_PER_YEAR})\n",
            "  --format <FORMAT>         Output format: table, markdown, json (default: table)\n",
            "  -h, --help                Show this message\n\n",
            "Examples:\n",
            "  {executable} 35..45\n",
            "  {executable} 25..45 --rate 5.7634\n",
            "  {executable} 35..45 --format markdown\n",
            "  {executable} 35...45 --step 2.5 --format json",
        ),
        executable = executable,
        DEFAULT_STEP = DEFAULT_STEP,
        DEFAULT_HOURS_PER_WEEK = DEFAULT_HOURS_PER_WEEK,
        DEFAULT_WEEKS_PER_YEAR = DEFAULT_WEEKS_PER_YEAR,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use salarytable::{DEFAULT_HOURS_PER_WEEK, DEFAULT_STEP, DEFAULT_WEEKS_PER_YEAR};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_string()).collect()
    }

    #[test]
    fn parse_args_accepts_defaults() {
        let parsed = parse_args(s(&["salarytable", "35..45"])).expect("args should parse");
        assert_eq!(
            parsed.range,
            HourlyRange {
                start: 35.0,
                end: 45.0
            }
        );
        assert_eq!(parsed.rate, None);
        assert_eq!(parsed.step, DEFAULT_STEP);
        assert_eq!(parsed.schedule.hours_per_week, DEFAULT_HOURS_PER_WEEK);
        assert_eq!(parsed.schedule.weeks_per_year, DEFAULT_WEEKS_PER_YEAR);
        assert_eq!(parsed.format, OutputFormat::Table);
    }

    #[test]
    fn parse_args_accepts_all_options_in_any_order() {
        let parsed = parse_args(s(&[
            "salarytable",
            "--rate",
            "5.7634",
            "25...30",
            "--step",
            "2.5",
            "--hours-per-week",
            "36",
            "--weeks-per-year",
            "48",
            "--format",
            "markdown",
        ]))
        .expect("args should parse");

        assert_eq!(
            parsed.range,
            HourlyRange {
                start: 25.0,
                end: 30.0
            }
        );
        assert_eq!(parsed.rate, Some(5.7634));
        assert_eq!(parsed.step, 2.5);
        assert_eq!(parsed.schedule.hours_per_week, 36.0);
        assert_eq!(parsed.schedule.weeks_per_year, 48.0);
        assert_eq!(parsed.format, OutputFormat::Markdown);
    }

    #[test]
    fn parse_args_handles_help() {
        assert!(matches!(
            parse_args(s(&["salarytable", "--help"])),
            Err(ParseError::Help(_))
        ));
        assert!(matches!(
            parse_args(s(&["salarytable", "-h"])),
            Err(ParseError::Help(_))
        ));
    }

    #[test]
    fn parse_args_rejects_negative_range_with_range_error() {
        let err = parse_args(s(&["salarytable", "-5..10"])).expect_err("should fail");
        match err {
            ParseError::Message(msg) => assert!(
                !msg.contains("unknown option"),
                "expected range error, got: {msg}"
            ),
            ParseError::Help(_) => panic!("expected message error"),
        }
    }

    #[test]
    fn parse_args_rejects_missing_duplicate_and_invalid_options() {
        let cases: &[&[&str]] = &[
            &["salarytable"],
            &["salarytable", "35..45", "50..60"],
            &["salarytable", "35..45", "--unknown"],
            &["salarytable", "35..45", "--rate"],
            &["salarytable", "35..45", "--rate", "0"],
            &["salarytable", "35..45", "--rate", "-5"],
            &["salarytable", "35..45", "--rate", "NaN"],
            &["salarytable", "35..45", "--rate", "5", "--rate", "6"],
            &["salarytable", "35..45", "--step", "0"],
            &["salarytable", "35..45", "--hours-per-week", "-1"],
            &["salarytable", "35..45", "--weeks-per-year", "0"],
            &["salarytable", "35..45", "--format", "xml"],
        ];

        for case in cases {
            assert!(
                matches!(parse_args(s(case)), Err(ParseError::Message(_))),
                "expected {case:?} to be rejected"
            );
        }
    }
}
