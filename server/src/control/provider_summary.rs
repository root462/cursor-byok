//! Provider account balances shown on the provider summary page.
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{extract::State, Json};
use futures_util::future::join_all;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    model::ModelConfig,
    Error, Result,
};

use super::ControlService;

const BALANCE_TIMEOUT: Duration = Duration::from_secs(12);
pub const HISTORY_WINDOW_MS: i64 = 30 * 24 * 60 * 60 * 1000;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSummaryRequest {
    pub items: Vec<ProviderSummaryQuery>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSummaryQuery {
    pub vendor_id: String,
    pub model_hash: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderBalanceStatus {
    Ok,
    Unsupported,
    MissingKey,
    Error,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceAmount {
    pub currency: String,
    pub amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceHistoryPoint {
    pub currency: String,
    pub amount: f64,
    pub recorded_at_ms: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderBalance {
    pub vendor_id: String,
    pub status: ProviderBalanceStatus,
    pub balances: Vec<BalanceAmount>,
    pub history: Vec<BalanceHistoryPoint>,
    pub error: Option<String>,
    pub updated_at_ms: i64,
}

struct BalanceSource {
    url: &'static str,
    currency: &'static str,
    parser: BalanceParser,
}

enum BalanceParser {
    DeepSeek,
    Moonshot,
    Zhipu,
    StepFun,
    Xiaomi,
}

pub async fn collect(
    client: &reqwest::Client,
    models: &[ModelConfig],
    queries: &[ProviderSummaryQuery],
) -> Result<Vec<ProviderBalance>> {
    let by_hash: HashMap<&str, &ModelConfig> = models
        .iter()
        .map(|model| (model.model_hash.as_str(), model))
        .collect();
    let by_hash = &by_hash;
    let results = join_all(queries.iter().map(|query| async move {
        let Some(model) = by_hash.get(query.model_hash.as_str()) else {
            return error_balance(&query.vendor_id, "configured model was not found".into());
        };
        let key = model.api_key.trim();
        if key.is_empty() {
            return ProviderBalance {
                vendor_id: query.vendor_id.clone(),
                status: ProviderBalanceStatus::MissingKey,
                balances: Vec::new(),
                history: Vec::new(),
                error: None,
                updated_at_ms: now_ms(),
            };
        }
        let Some(source) = balance_source(&query.vendor_id, &model.base_url) else {
            return ProviderBalance {
                vendor_id: query.vendor_id.clone(),
                status: ProviderBalanceStatus::Unsupported,
                balances: Vec::new(),
                history: Vec::new(),
                error: None,
                updated_at_ms: now_ms(),
            };
        };
        match fetch_balance(client, &source, key).await {
            Ok(balances) => ProviderBalance {
                vendor_id: query.vendor_id.clone(),
                status: ProviderBalanceStatus::Ok,
                balances,
                history: Vec::new(),
                error: None,
                updated_at_ms: now_ms(),
            },
            Err(error) => error_balance(&query.vendor_id, error.to_string()),
        }
    }))
    .await;
    Ok(results)
}

fn error_balance(vendor_id: &str, message: String) -> ProviderBalance {
    ProviderBalance {
        vendor_id: vendor_id.to_owned(),
        status: ProviderBalanceStatus::Error,
        balances: Vec::new(),
        history: Vec::new(),
        error: Some(message),
        updated_at_ms: now_ms(),
    }
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}

fn balance_source(_vendor_id: &str, base_url: &str) -> Option<BalanceSource> {
    let parsed = url::Url::parse(base_url.trim()).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    let path = parsed.path();
    match host.as_str() {
        "api.deepseek.com" => Some(BalanceSource {
            url: "https://api.deepseek.com/user/balance",
            currency: "CNY",
            parser: BalanceParser::DeepSeek,
        }),
        "api.moonshot.cn" => Some(BalanceSource {
            url: "https://api.moonshot.cn/v1/users/me/balance",
            currency: "CNY",
            parser: BalanceParser::Moonshot,
        }),
        "api.moonshot.ai" => Some(BalanceSource {
            url: "https://api.moonshot.ai/v1/users/me/balance",
            currency: "USD",
            parser: BalanceParser::Moonshot,
        }),
        "open.bigmodel.cn" if !path.contains("/api/coding/") => Some(BalanceSource {
            url: "https://open.bigmodel.cn/api/biz/account/query-customer-account-report",
            currency: "CNY",
            parser: BalanceParser::Zhipu,
        }),
        "api.z.ai" if !path.contains("/api/coding/") => Some(BalanceSource {
            url: "https://api.z.ai/api/biz/account/query-customer-account-report",
            currency: "USD",
            parser: BalanceParser::Zhipu,
        }),
        "api.stepfun.ai" => Some(BalanceSource {
            url: "https://api.stepfun.ai/v1/accounts",
            currency: "USD",
            parser: BalanceParser::StepFun,
        }),
        "api.stepfun.com" => Some(BalanceSource {
            url: "https://api.stepfun.com/v1/accounts",
            currency: "CNY",
            parser: BalanceParser::StepFun,
        }),
        "api.xiaomimimo.com" => Some(BalanceSource {
            url: "https://api.xiaomimimo.com/v1/platform/balance",
            currency: "CNY",
            parser: BalanceParser::Xiaomi,
        }),
        _ => None,
    }
}

async fn fetch_balance(
    client: &reqwest::Client,
    source: &BalanceSource,
    api_key: &str,
) -> Result<Vec<BalanceAmount>> {
    let response = client
        .get(source.url)
        .bearer_auth(api_key)
        .timeout(BALANCE_TIMEOUT)
        .send()
        .await?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::Provider(format!(
            "balance request failed with HTTP {status}"
        )));
    }
    let body = response.bytes().await?;
    parse_balance(&source.parser, &body, source.currency)
}

fn parse_balance(
    parser: &BalanceParser,
    body: &[u8],
    currency: &str,
) -> Result<Vec<BalanceAmount>> {
    let json: Value = serde_json::from_slice(body)?;
    match parser {
        BalanceParser::DeepSeek => parse_deepseek(&json),
        BalanceParser::Moonshot => {
            let amount = number_at(&json, &["data", "available_balance"])
                .ok_or_else(|| invalid_reply("available_balance"))?;
            Ok(vec![BalanceAmount {
                currency: currency.to_owned(),
                amount,
            }])
        }
        BalanceParser::Zhipu => parse_zhipu(&json, currency),
        BalanceParser::StepFun => {
            let amount = number_at(&json, &["balance"])
                .ok_or_else(|| invalid_reply("balance"))?;
            Ok(vec![BalanceAmount {
                currency: currency.to_owned(),
                amount,
            }])
        }
        BalanceParser::Xiaomi => parse_xiaomi(&json),
    }
}

fn parse_deepseek(json: &Value) -> Result<Vec<BalanceAmount>> {
    let infos = json
        .get("balance_infos")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_reply("balance_infos"))?;
    let mut balances: Vec<BalanceAmount> = infos
        .iter()
        .filter_map(|info| {
            let currency = info.get("currency")?.as_str()?.to_ascii_uppercase();
            let amount = number_value(info.get("total_balance")?)?;
            Some(BalanceAmount { currency, amount })
        })
        .collect();
    if balances.is_empty() {
        return Err(invalid_reply("balance_infos"));
    }
    balances.sort_by(|left, right| {
        currency_order(&left.currency)
            .cmp(&currency_order(&right.currency))
            .then_with(|| left.currency.cmp(&right.currency))
    });
    Ok(balances)
}

fn parse_xiaomi(json: &Value) -> Result<Vec<BalanceAmount>> {
    let infos = json
        .get("balance_infos")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_reply("balance_infos"))?;
    let balances: Vec<BalanceAmount> = infos
        .iter()
        .filter_map(|info| {
            let currency = info.get("currency")?.as_str()?.to_ascii_uppercase();
            let amount = number_value(info.get("total_available")?)?;
            Some(BalanceAmount { currency, amount })
        })
        .collect();
    if balances.is_empty() {
        return Err(invalid_reply("balance_infos"));
    }
    Ok(balances)
}

fn parse_zhipu(json: &Value, currency: &str) -> Result<Vec<BalanceAmount>> {
    if let Some(code) = json.get("code").and_then(Value::as_i64) {
        if code != 0 && code != 200 {
            let message = json
                .get("msg")
                .and_then(Value::as_str)
                .unwrap_or("refused");
            return Err(Error::Provider(format!(
                "balance request refused: {message}"
            )));
        }
    }
    let amount = number_at(json, &["data", "availableBalance"])
        .ok_or_else(|| invalid_reply("availableBalance"))?;
    Ok(vec![BalanceAmount {
        currency: currency.to_owned(),
        amount,
    }])
}

fn number_at(json: &Value, path: &[&str]) -> Option<f64> {
    let mut current = json;
    for segment in path {
        current = current.get(*segment)?;
    }
    number_value(current)
}

fn number_value(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| {
        value
            .as_str()
            .and_then(|text| text.trim().replace(',', "").parse::<f64>().ok())
    })
}

fn currency_order(code: &str) -> u8 {
    match code {
        "CNY" => 0,
        "USD" => 1,
        _ => 2,
    }
}

fn invalid_reply(field: &str) -> Error {
    Error::Provider(format!("balance response is missing {field}"))
}

pub async fn summary(
    State(service): State<ControlService>,
    Json(request): Json<ProviderSummaryRequest>,
) -> Result<Json<Vec<ProviderBalance>>> {
    Ok(Json(service.provider_balances(&request.items).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_deepseek_balances_in_stable_currency_order() {
        let body = br#"{"balance_infos":[
            {"currency":"USD","total_balance":"1.50"},
            {"currency":"CNY","total_balance":"26.93"}
        ]}"#;
        let balances = parse_balance(&BalanceParser::DeepSeek, body, "CNY").unwrap();
        assert_eq!(balances.len(), 2);
        assert_eq!(balances[0].currency, "CNY");
        assert!((balances[0].amount - 26.93).abs() < f64::EPSILON);
        assert_eq!(balances[1].currency, "USD");
    }

    #[test]
    fn parses_moonshot_and_zhipu_balances() {
        let moonshot = br#"{"code":0,"data":{"available_balance":49.58},"status":true}"#;
        let values = parse_balance(&BalanceParser::Moonshot, moonshot, "CNY").unwrap();
        assert_eq!(values[0].currency, "CNY");
        assert!((values[0].amount - 49.58).abs() < 1e-9);

        let zhipu = br#"{"code":200,"success":true,"data":{"availableBalance":12.5}}"#;
        let values = parse_balance(&BalanceParser::Zhipu, zhipu, "USD").unwrap();
        assert_eq!(values[0].currency, "USD");
        assert_eq!(values[0].amount, 12.5);
    }
}
