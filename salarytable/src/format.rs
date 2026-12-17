use serde::Serialize;

use crate::{AppError, RateSource, SalaryReport, SalaryRow};

pub const COLUMN_HEADERS: [&str; 5] = [
    "Dólar / hora (US$)",
    "Dólar / mês (US$)",
    "Reais / mês (R$)",
    "Dólar / ano (US$)",
    "Reais / ano (R$)",
];

const COLUMN_COUNT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Table,
    Markdown,
    Json,
}

impl OutputFormat {
    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "table" => Ok(Self::Table),
            "markdown" => Ok(Self::Markdown),
            "json" => Ok(Self::Json),
            _ => Err(AppError::InvalidFormat(raw.to_string())),
        }
    }
}

pub fn format_decimal_pt_br(value: f64, decimals: usize) -> String {
    let normalized = if value == 0.0 { 0.0 } else { value };
    let formatted = format!("{normalized:.decimals$}");
    let (sign, unsigned) = match formatted.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", formatted.as_str()),
    };
    let (integer, fraction) = match unsigned.split_once('.') {
        Some((int_part, frac_part)) => (int_part, Some(frac_part)),
        None => (unsigned, None),
    };

    let grouped = group_thousands(integer);
    match fraction {
        Some(frac) if decimals > 0 => format!("{sign}{grouped},{frac}"),
        _ => format!("{sign}{grouped}"),
    }
}

fn group_thousands(digits: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn format_compact_pt_br(value: f64, max_decimals: usize) -> String {
    let formatted = format_decimal_pt_br(value, max_decimals);
    if !formatted.contains(',') {
        return formatted;
    }
    formatted
        .trim_end_matches('0')
        .trim_end_matches(',')
        .to_string()
}

pub fn format_currency_pt_br(symbol: &str, value: f64) -> String {
    format!("{symbol} {}", format_decimal_pt_br(value, 2))
}

pub fn render_report(report: &SalaryReport, format: OutputFormat) -> Result<String, AppError> {
    match format {
        OutputFormat::Table => Ok(render_table(report)),
        OutputFormat::Markdown => Ok(render_markdown(report)),
        OutputFormat::Json => render_json(report),
    }
}

fn format_summary(report: &SalaryReport) -> String {
    let rate = format_decimal_pt_br(report.exchange.rate, 4);
    let source = match &report.exchange.source {
        RateSource::Manual => "informada manualmente via --rate".to_string(),
        RateSource::AwesomeApi {
            updated_at: Some(timestamp),
        } => format!("fonte: AwesomeAPI, atualizado em {timestamp}"),
        RateSource::AwesomeApi { updated_at: None } => "fonte: AwesomeAPI".to_string(),
    };

    let schedule = report.schedule;
    let hours_week = format_compact_pt_br(schedule.hours_per_week, 2);
    let weeks_year = format_compact_pt_br(schedule.weeks_per_year, 2);
    let hours_year = format_compact_pt_br(schedule.hours_per_year(), 2);
    let hours_month = format_compact_pt_br(schedule.hours_per_month(), 2);

    format!(
        "Cotação USD/BRL: R$ {rate} ({source})\n\
         Base de cálculo: {hours_week}h/semana × {weeks_year} semanas = {hours_year}h/ano ({hours_month}h/mês)"
    )
}

fn format_rows(rows: &[SalaryRow]) -> Vec<[String; COLUMN_COUNT]> {
    rows.iter()
        .map(|row| {
            [
                format_currency_pt_br("US$", row.usd_hourly),
                format_currency_pt_br("US$", row.usd_monthly),
                format_currency_pt_br("R$", row.brl_monthly),
                format_currency_pt_br("US$", row.usd_yearly),
                format_currency_pt_br("R$", row.brl_yearly),
            ]
        })
        .collect()
}

fn column_widths(rows: &[[String; COLUMN_COUNT]]) -> [usize; COLUMN_COUNT] {
    let mut widths = COLUMN_HEADERS.map(|header| header.chars().count());
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row.iter()) {
            *width = (*width).max(cell.chars().count());
        }
    }
    widths
}

fn box_border(widths: &[usize; COLUMN_COUNT], left: char, mid: char, right: char) -> String {
    let segments: Vec<String> = widths.iter().map(|width| "─".repeat(width + 2)).collect();
    format!("{left}{}{right}", segments.join(&mid.to_string()))
}

fn aligned_line<S: AsRef<str>>(
    cells: &[S; COLUMN_COUNT],
    widths: &[usize; COLUMN_COUNT],
    sep: char,
) -> String {
    let padded: Vec<String> = cells
        .iter()
        .zip(widths.iter())
        .map(|(cell, width)| format!(" {:>width$} ", cell.as_ref()))
        .collect();
    format!("{sep}{}{sep}", padded.join(&sep.to_string()))
}

fn render_table(report: &SalaryReport) -> String {
    let rows = format_rows(&report.rows);
    let widths = column_widths(&rows);
    let mut lines = Vec::with_capacity(rows.len() + 5);

    lines.push(format_summary(report));
    lines.push(String::new());
    lines.push(box_border(&widths, '┌', '┬', '┐'));
    lines.push(aligned_line(&COLUMN_HEADERS, &widths, '│'));
    lines.push(box_border(&widths, '├', '┼', '┤'));
    for row in &rows {
        lines.push(aligned_line(row, &widths, '│'));
    }
    lines.push(box_border(&widths, '└', '┴', '┘'));

    lines.join("\n")
}

fn render_markdown(report: &SalaryReport) -> String {
    let rows = format_rows(&report.rows);
    let widths = column_widths(&rows);
    let separators = widths.map(|width| format!("{}:", "-".repeat(width.saturating_sub(1).max(3))));
    let mut lines = Vec::with_capacity(rows.len() + 4);

    lines.push(format_summary(report));
    lines.push(String::new());
    lines.push(aligned_line(&COLUMN_HEADERS, &widths, '|'));
    lines.push(aligned_line(&separators, &widths, '|'));
    for row in &rows {
        lines.push(aligned_line(row, &widths, '|'));
    }

    lines.join("\n")
}

#[derive(Serialize)]
struct JsonReport<'a> {
    rate: f64,
    source: &'static str,
    updated_at: Option<&'a str>,
    hours_per_week: f64,
    weeks_per_year: f64,
    hours_per_year: f64,
    hours_per_month: f64,
    rows: Vec<JsonRow>,
}

#[derive(Serialize)]
struct JsonRow {
    usd_hourly: f64,
    usd_monthly: f64,
    brl_monthly: f64,
    usd_yearly: f64,
    brl_yearly: f64,
}

fn round2(value: f64) -> f64 {
    let rounded = (value * 100.0).round() / 100.0;
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

fn render_json(report: &SalaryReport) -> Result<String, AppError> {
    let (source, updated_at) = match &report.exchange.source {
        RateSource::Manual => ("manual", None),
        RateSource::AwesomeApi { updated_at } => ("awesomeapi", updated_at.as_deref()),
    };

    let payload = JsonReport {
        rate: report.exchange.rate,
        source,
        updated_at,
        hours_per_week: report.schedule.hours_per_week,
        weeks_per_year: report.schedule.weeks_per_year,
        hours_per_year: report.schedule.hours_per_year(),
        hours_per_month: round2(report.schedule.hours_per_month()),
        rows: report
            .rows
            .iter()
            .map(|row| JsonRow {
                usd_hourly: round2(row.usd_hourly),
                usd_monthly: round2(row.usd_monthly),
                brl_monthly: round2(row.brl_monthly),
                usd_yearly: round2(row.usd_yearly),
                brl_yearly: round2(row.brl_yearly),
            })
            .collect(),
    };

    serde_json::to_string_pretty(&payload)
        .map_err(|error| AppError::SerializeJson(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{build_report, ExchangeRate, HourlyRange, RateSource, WorkSchedule};

    fn sample_report(source: RateSource) -> SalaryReport {
        build_report(
            HourlyRange {
                start: 25.0,
                end: 25.0,
            },
            1.0,
            WorkSchedule {
                hours_per_week: 40.0,
                weeks_per_year: 52.0,
            },
            ExchangeRate {
                rate: 5.7634,
                source,
            },
        )
        .expect("sample report should build")
    }

    #[test]
    fn output_format_parse_is_case_insensitive() {
        assert_eq!(OutputFormat::parse("table").unwrap(), OutputFormat::Table);
        assert_eq!(
            OutputFormat::parse("MARKDOWN").unwrap(),
            OutputFormat::Markdown
        );
        assert_eq!(OutputFormat::parse(" Json ").unwrap(), OutputFormat::Json);
        assert!(matches!(
            OutputFormat::parse("csv"),
            Err(AppError::InvalidFormat(_))
        ));
    }

    #[test]
    fn format_currency_uses_pt_br_separators() {
        assert_eq!(format_currency_pt_br("US$", 25.0), "US$ 25,00");
        assert_eq!(
            format_currency_pt_br("US$", 52_000.0 / 12.0),
            "US$ 4.333,33"
        );
        assert_eq!(
            format_currency_pt_br("R$", (52_000.0 / 12.0) * 5.7634),
            "R$ 24.974,73"
        );
        assert_eq!(format_currency_pt_br("R$", 1_234_567.89), "R$ 1.234.567,89");
    }

    #[test]
    fn render_table_includes_header_exact_columns_and_even_widths() {
        let report = sample_report(RateSource::AwesomeApi {
            updated_at: Some("2026-12-16 20:13:24".to_string()),
        });
        let output = render_report(&report, OutputFormat::Table).expect("table should render");

        assert!(output.contains("R$ 5,7634"));
        assert!(output.contains("AwesomeAPI"));
        assert!(output.contains("2026-12-16 20:13:24"));
        assert!(output.contains("40h/semana × 52 semanas = 2.080h/ano (173,33h/mês)"));

        let table_lines: Vec<&str> = output
            .lines()
            .skip_while(|line| !line.starts_with('┌'))
            .collect();
        assert_eq!(table_lines.len(), 5);

        let header_line = table_lines[1];
        let mut previous_pos = 0;
        for header in COLUMN_HEADERS {
            let pos = header_line
                .find(header)
                .expect("column header should exist");
            assert!(pos >= previous_pos, "headers must keep exact order");
            previous_pos = pos + header.len();
        }

        let row_line = table_lines[3];
        assert!(row_line.contains("         US$ 25,00"));
        assert!(row_line.contains("US$ 4.333,33"));
        assert!(row_line.contains("R$ 24.974,73"));
        assert!(row_line.contains("US$ 52.000,00"));
        assert!(row_line.contains("R$ 299.696,80"));

        let expected_width = table_lines[0].chars().count();
        for line in table_lines {
            assert_eq!(line.chars().count(), expected_width);
        }
    }

    #[test]
    fn render_markdown_formats_right_aligned_table() {
        let report = sample_report(RateSource::Manual);
        let output =
            render_report(&report, OutputFormat::Markdown).expect("markdown should render");

        assert!(output.contains("R$ 5,7634"));
        assert!(output.contains("manual"));
        assert!(output.contains(
            "| Dólar / hora (US$) | Dólar / mês (US$) | Reais / mês (R$) | Dólar / ano (US$) | Reais / ano (R$) |"
        ));
        assert!(output.contains("---:"));
        assert!(output.contains("US$ 25,00"));
        assert!(output.contains("R$ 24.974,73"));
    }

    #[test]
    fn render_json_outputs_structured_payload() {
        let report = sample_report(RateSource::Manual);
        let output = render_report(&report, OutputFormat::Json).expect("json should render");
        let parsed: serde_json::Value =
            serde_json::from_str(&output).expect("output must be valid JSON");

        assert_eq!(parsed["rate"], 5.7634);
        assert_eq!(parsed["source"], "manual");
        assert!(parsed["updated_at"].is_null());
        assert_eq!(parsed["hours_per_week"], 40.0);
        assert_eq!(parsed["weeks_per_year"], 52.0);
        assert_eq!(parsed["hours_per_year"], 2080.0);
        assert_eq!(parsed["hours_per_month"], 173.33);
        assert_eq!(parsed["rows"][0]["usd_hourly"], 25.0);
        assert_eq!(parsed["rows"][0]["usd_monthly"], 4333.33);
        assert_eq!(parsed["rows"][0]["brl_monthly"], 24974.73);
        assert_eq!(parsed["rows"][0]["usd_yearly"], 52000.0);
        assert_eq!(parsed["rows"][0]["brl_yearly"], 299696.8);
    }
}
