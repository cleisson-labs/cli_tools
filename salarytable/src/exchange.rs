use std::time::Duration;

use serde::Deserialize;
use ureq::tls::{TlsConfig, TlsProvider};

use crate::AppError;

pub const AWESOMEAPI_USD_BRL_URL: &str = "https://economia.awesomeapi.com.br/json/last/USD-BRL";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const USER_AGENT: &str = concat!("salarytable/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RateSource {
    Manual,
    AwesomeApi { updated_at: Option<String> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExchangeRate {
    pub rate: f64,
    pub source: RateSource,
}

impl ExchangeRate {
    pub fn manual(rate: f64) -> Self {
        Self {
            rate,
            source: RateSource::Manual,
        }
    }
}

#[derive(Deserialize)]
struct AwesomeApiResponse {
    #[serde(rename = "USDBRL")]
    usd_brl: CurrencyQuote,
}

#[derive(Deserialize)]
struct CurrencyQuote {
    bid: String,
    create_date: Option<String>,
}

pub fn fetch_usd_brl_rate() -> Result<ExchangeRate, AppError> {
    fetch_usd_brl_rate_from_url(AWESOMEAPI_USD_BRL_URL)
}

pub fn fetch_usd_brl_rate_from_url(url: &str) -> Result<ExchangeRate, AppError> {
    let tls_config = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .build();
    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_global(Some(REQUEST_TIMEOUT))
        .user_agent(USER_AGENT)
        .tls_config(tls_config)
        .build();
    let agent: ureq::Agent = config.into();

    let body = agent
        .get(url)
        .call()
        .map_err(|error| AppError::FetchRate(format_http_error(&error)))?
        .into_body()
        .read_to_string()
        .map_err(|error| AppError::FetchRate(format!("could not read response body: {error}")))?;

    parse_awesomeapi_response(&body)
}

fn format_http_error(error: &ureq::Error) -> String {
    match error {
        ureq::Error::StatusCode(code) => format!("HTTP status {code}"),
        ureq::Error::Timeout(_) => "request timed out".to_string(),
        other => other.to_string(),
    }
}

pub fn parse_awesomeapi_response(body: &str) -> Result<ExchangeRate, AppError> {
    let payload: AwesomeApiResponse = serde_json::from_str(body)
        .map_err(|error| AppError::ParseRate(format!("unexpected JSON payload: {error}")))?;

    let rate: f64 =
        payload.usd_brl.bid.trim().parse().map_err(|_| {
            AppError::ParseRate(format!("invalid bid value '{}'", payload.usd_brl.bid))
        })?;

    if !rate.is_finite() || rate <= 0.0 {
        return Err(AppError::ParseRate(format!(
            "bid value '{}' must be greater than 0",
            payload.usd_brl.bid
        )));
    }

    let updated_at = payload
        .usd_brl
        .create_date
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    Ok(ExchangeRate {
        rate,
        source: RateSource::AwesomeApi { updated_at },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_RESPONSE: &str = r#"{"USDBRL":{"code":"USD","codein":"BRL","name":"Dólar Americano/Real Brasileiro","high":"5.7994","low":"5.7502","varBid":"-0.0215","pctChange":"-0.371796","bid":"5.7613","ask":"5.7618","timestamp":"1797462804","create_date":"2026-12-16 20:13:24"}}"#;

    #[test]
    fn parse_awesomeapi_response_extracts_bid_and_date() {
        let parsed = parse_awesomeapi_response(SAMPLE_RESPONSE).expect("fixture should parse");
        assert!((parsed.rate - 5.7613).abs() < 1e-9);
        assert_eq!(
            parsed.source,
            RateSource::AwesomeApi {
                updated_at: Some("2026-12-16 20:13:24".to_string())
            }
        );
    }

    #[test]
    fn parse_awesomeapi_response_allows_missing_or_blank_date() {
        let parsed = parse_awesomeapi_response(r#"{"USDBRL":{"bid":"5.5000","create_date":"  "}}"#)
            .expect("fixture without date should parse");
        assert!((parsed.rate - 5.5).abs() < 1e-9);
        assert_eq!(parsed.source, RateSource::AwesomeApi { updated_at: None });
    }

    #[test]
    fn parse_awesomeapi_response_rejects_malformed_payloads() {
        let cases = [
            "not json",
            "{}",
            r#"{"USDBRL":{}}"#,
            r#"{"USDBRL":{"bid":"abc"}}"#,
            r#"{"USDBRL":{"bid":"0"}}"#,
            r#"{"USDBRL":{"bid":"-5.1"}}"#,
            r#"{"USDBRL":{"bid":"NaN"}}"#,
        ];

        for body in cases {
            assert!(
                matches!(parse_awesomeapi_response(body), Err(AppError::ParseRate(_))),
                "expected payload '{body}' to fail"
            );
        }
    }
}
