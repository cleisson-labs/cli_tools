use crate::{AppError, ExchangeRate, MAX_ROWS};

const MONTHS_PER_YEAR: f64 = 12.0;

const STEP_EPSILON: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HourlyRange {
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkSchedule {
    pub hours_per_week: f64,
    pub weeks_per_year: f64,
}

impl WorkSchedule {
    pub fn hours_per_year(self) -> f64 {
        self.hours_per_week * self.weeks_per_year
    }

    pub fn hours_per_month(self) -> f64 {
        self.hours_per_year() / MONTHS_PER_YEAR
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SalaryRow {
    pub usd_hourly: f64,
    pub usd_monthly: f64,
    pub brl_monthly: f64,
    pub usd_yearly: f64,
    pub brl_yearly: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SalaryReport {
    pub exchange: ExchangeRate,
    pub schedule: WorkSchedule,
    pub rows: Vec<SalaryRow>,
}

pub fn parse_range(raw: &str) -> Result<HourlyRange, AppError> {
    let trimmed = raw.trim();
    let (start_raw, end_raw) = split_range_bounds(trimmed, raw)?;
    let start = parse_range_bound(start_raw, "start", raw)?;
    let end = parse_range_bound(end_raw, "end", raw)?;

    if start > end {
        return Err(AppError::InvalidRange(format!(
            "invalid range '{raw}': start ({start}) must be less than or equal to end ({end})"
        )));
    }

    Ok(HourlyRange { start, end })
}

fn split_range_bounds<'a>(trimmed: &'a str, raw: &str) -> Result<(&'a str, &'a str), AppError> {
    if trimmed.contains("....") {
        return Err(malformed_range(raw));
    }

    let separator = if trimmed.contains("...") {
        "..."
    } else if trimmed.contains("..") {
        ".."
    } else {
        return Err(malformed_range(raw));
    };

    let (start, end) = trimmed
        .split_once(separator)
        .ok_or_else(|| malformed_range(raw))?;

    if start.contains("..") || end.contains("..") {
        return Err(malformed_range(raw));
    }

    Ok((start, end))
}

fn parse_range_bound(part: &str, label: &str, raw: &str) -> Result<f64, AppError> {
    if part.is_empty() || part.starts_with('.') || part.ends_with('.') || part != part.trim() {
        return Err(malformed_range(raw));
    }

    let value: f64 = part.parse().map_err(|_| malformed_range(raw))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(AppError::InvalidRange(format!(
            "invalid range '{raw}': {label} value must be a finite number greater than 0"
        )));
    }

    Ok(value)
}

fn malformed_range(raw: &str) -> AppError {
    AppError::InvalidRange(format!(
        "invalid range '{raw}'. expected START..END or START...END with positive numbers (example: 35..45)"
    ))
}

pub fn calculate_row(usd_hourly: f64, schedule: WorkSchedule, rate: f64) -> SalaryRow {
    let usd_yearly = usd_hourly * schedule.hours_per_year();
    let usd_monthly = usd_yearly / MONTHS_PER_YEAR;
    let brl_yearly = usd_yearly * rate;
    let brl_monthly = usd_monthly * rate;

    SalaryRow {
        usd_hourly,
        usd_monthly,
        brl_monthly,
        usd_yearly,
        brl_yearly,
    }
}

pub fn calculate_rows(
    range: HourlyRange,
    step: f64,
    schedule: WorkSchedule,
    rate: f64,
) -> Result<Vec<SalaryRow>, AppError> {
    if !step.is_finite() || step <= 0.0 {
        return Err(AppError::InvalidOptionValue {
            option: "--step",
            detail: "must be a finite number greater than 0".to_string(),
        });
    }

    let steps = ((range.end - range.start) / step) + STEP_EPSILON;
    if !steps.is_finite() || steps < 0.0 {
        return Err(AppError::TooManyRows {
            count: u128::MAX,
            max: MAX_ROWS,
        });
    }

    if steps >= MAX_ROWS as f64 {
        return Err(AppError::TooManyRows {
            count: (steps.floor() as u128).saturating_add(1),
            max: MAX_ROWS,
        });
    }

    let count = (steps.floor() as usize) + 1;
    let rows = (0..count)
        .map(|index| {
            let hourly = (range.start + (index as f64) * step).min(range.end);
            calculate_row(hourly, schedule, rate)
        })
        .collect();

    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DEFAULT_HOURS_PER_WEEK, DEFAULT_WEEKS_PER_YEAR};

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "expected {expected} (±{tolerance}), got {actual}"
        );
    }

    #[test]
    fn parse_range_accepts_two_and_three_dots() {
        assert_eq!(
            parse_range("35..45").expect("35..45 should parse"),
            HourlyRange {
                start: 35.0,
                end: 45.0
            }
        );
        assert_eq!(
            parse_range("35...45").expect("35...45 should parse"),
            HourlyRange {
                start: 35.0,
                end: 45.0
            }
        );
        assert_eq!(
            parse_range("35..35").expect("single value range should parse"),
            HourlyRange {
                start: 35.0,
                end: 35.0
            }
        );
        assert_eq!(
            parse_range("35.5..37.25").expect("decimal range should parse"),
            HourlyRange {
                start: 35.5,
                end: 37.25
            }
        );
    }

    #[test]
    fn parse_range_rejects_invalid_inputs() {
        let invalid = [
            "",
            "35",
            "35..",
            "..45",
            "35...",
            "...45",
            "35....45",
            "35..40..45",
            "35...40..45",
            "35. ..45",
            "abc..def",
            "35..abc",
            "45..35",
            "0..10",
            "10..0",
            "-5..10",
            "10..-5",
            "NaN..10",
            "10..inf",
        ];

        for raw in invalid {
            assert!(
                matches!(parse_range(raw), Err(AppError::InvalidRange(_))),
                "expected '{raw}' to be rejected"
            );
        }
    }

    #[test]
    fn calculate_row_matches_calculator_net_formulas() {
        let schedule = WorkSchedule {
            hours_per_week: DEFAULT_HOURS_PER_WEEK,
            weeks_per_year: DEFAULT_WEEKS_PER_YEAR,
        };
        let row = calculate_row(25.0, schedule, 5.7634);

        assert_close(schedule.hours_per_year(), 2080.0, 1e-9);
        assert_close(schedule.hours_per_month(), 2080.0 / 12.0, 1e-9);
        assert_close(row.usd_hourly, 25.0, 1e-9);
        assert_close(row.usd_yearly, 52_000.0, 1e-9);
        assert_close(row.usd_monthly, 4_333.333_333_333, 1e-6);
        assert_close(row.brl_yearly, 299_696.8, 1e-6);
        assert_close(row.brl_monthly, 24_974.733_333_333, 1e-6);
    }

    #[test]
    fn calculate_rows_generates_inclusive_steps_without_drift() {
        let schedule = WorkSchedule {
            hours_per_week: 40.0,
            weeks_per_year: 52.0,
        };

        let rows = calculate_rows(
            HourlyRange {
                start: 35.0,
                end: 45.0,
            },
            1.0,
            schedule,
            5.0,
        )
        .expect("default range should succeed");
        assert_eq!(rows.len(), 11);
        assert_close(rows.first().unwrap().usd_hourly, 35.0, 1e-9);
        assert_close(rows.last().unwrap().usd_hourly, 45.0, 1e-9);

        let stepped = calculate_rows(
            HourlyRange {
                start: 35.0,
                end: 40.0,
            },
            2.0,
            schedule,
            5.0,
        )
        .expect("stepped range should succeed");
        let hourly: Vec<f64> = stepped.iter().map(|r| r.usd_hourly).collect();
        assert_eq!(hourly, vec![35.0, 37.0, 39.0]);

        let fractional = calculate_rows(
            HourlyRange {
                start: 0.1,
                end: 0.3,
            },
            0.1,
            schedule,
            5.0,
        )
        .expect("fractional step should include endpoint");
        assert_eq!(fractional.len(), 3);
        assert_close(fractional[2].usd_hourly, 0.3, 1e-9);
    }

    #[test]
    fn calculate_rows_rejects_invalid_step_or_excessive_size() {
        let schedule = WorkSchedule {
            hours_per_week: 40.0,
            weeks_per_year: 52.0,
        };
        let range = HourlyRange {
            start: 1.0,
            end: 10.0,
        };

        assert!(matches!(
            calculate_rows(range, 0.0, schedule, 5.0),
            Err(AppError::InvalidOptionValue {
                option: "--step",
                ..
            })
        ));
        assert!(matches!(
            calculate_rows(range, -1.0, schedule, 5.0),
            Err(AppError::InvalidOptionValue {
                option: "--step",
                ..
            })
        ));
        assert!(matches!(
            calculate_rows(
                HourlyRange {
                    start: 1.0,
                    end: 1_000_000.0
                },
                1.0,
                schedule,
                5.0
            ),
            Err(AppError::TooManyRows { .. })
        ));
    }
}
