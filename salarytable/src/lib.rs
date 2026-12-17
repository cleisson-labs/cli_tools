pub mod exchange;
pub mod format;
pub mod salary;

use std::fmt;

pub use exchange::{fetch_usd_brl_rate, parse_awesomeapi_response, ExchangeRate, RateSource};
pub use format::{format_currency_pt_br, format_decimal_pt_br, render_report, OutputFormat};
pub use salary::{
    calculate_row, calculate_rows, parse_range, HourlyRange, SalaryReport, SalaryRow, WorkSchedule,
};

pub const DEFAULT_STEP: f64 = 1.0;
pub const DEFAULT_HOURS_PER_WEEK: f64 = 40.0;
pub const DEFAULT_WEEKS_PER_YEAR: f64 = 52.0;
pub const MAX_ROWS: usize = 100_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    InvalidRange(String),
    InvalidOptionValue {
        option: &'static str,
        detail: String,
    },
    InvalidFormat(String),
    TooManyRows {
        count: u128,
        max: usize,
    },
    FetchRate(String),
    ParseRate(String),
    SerializeJson(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRange(message) => write!(f, "{message}"),
            Self::InvalidOptionValue { option, detail } => {
                write!(f, "invalid value for {option}: {detail}")
            }
            Self::InvalidFormat(value) => write!(
                f,
                "invalid value for --format '{value}'. expected one of: table, markdown, json"
            ),
            Self::TooManyRows { count, max } => write!(
                f,
                "range and --step would generate {count} rows, exceeding the limit of {max}"
            ),
            Self::FetchRate(detail) => write!(
                f,
                "failed to fetch USD-BRL exchange rate from AwesomeAPI: {detail} (pass --rate <VALUE> to run offline)"
            ),
            Self::ParseRate(detail) => write!(
                f,
                "failed to parse USD-BRL exchange rate from AwesomeAPI: {detail} (pass --rate <VALUE> to run offline)"
            ),
            Self::SerializeJson(detail) => write!(f, "failed to serialize JSON output: {detail}"),
        }
    }
}

impl std::error::Error for AppError {}

pub fn build_report(
    range: HourlyRange,
    step: f64,
    schedule: WorkSchedule,
    exchange: ExchangeRate,
) -> Result<SalaryReport, AppError> {
    let rows = calculate_rows(range, step, schedule, exchange.rate)?;
    Ok(SalaryReport {
        exchange,
        schedule,
        rows,
    })
}
