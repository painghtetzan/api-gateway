use axum::{
    extract::State,
    routing::get,
    Extension, Json, Router,
};
use serde::Serialize;
use tonic::{metadata::MetadataValue, Status};

use crate::{
    error::AppError,
    middleware::auth::AuthenticatedUser,
    state::{
        pb::account::{
            AccountType, AssetType, Currency, GetAccountRequest, GetAccountResponse,
        },
        AppState,
    },
};

#[derive(Serialize)]
pub struct AccountDto {
    pub id: String,
    pub user_id: String,
    pub account_type: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Serialize)]
pub struct CashBalanceDto {
    pub id: String,
    pub account_id: String,
    pub currency: String,
    pub balance_minor: i64,
    pub available_minor: i64,
    pub reserved_minor: i64,
    pub updated_at: Option<String>,
}

#[derive(Serialize)]
pub struct PositionDto {
    pub id: String,
    pub account_id: String,
    pub symbol: String,
    pub asset_type: String,
    pub currency: String,
    pub quantity: String,
    pub reserved_quantity: String,
    pub avg_entry_price_minor: i64,
    pub updated_at: Option<String>,
}

#[derive(Serialize)]
pub struct AccountDetailsDto {
    pub account: AccountDto,
    pub cash_balances: Vec<CashBalanceDto>,
    pub positions: Vec<PositionDto>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/demo", get(get_demo_account))
        .route("/real", get(get_real_account))
}

async fn get_demo_account(
    State(state): State<AppState>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<AccountDetailsDto>, AppError> {
    let mut client = state.account_client.clone();
    let grpc_req = build_authed_request(&user.user_id)?;
    let resp = client.get_demo_account(grpc_req).await?.into_inner();

    Ok(Json(map_response(resp)?))
}

async fn get_real_account(
    State(state): State<AppState>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<AccountDetailsDto>, AppError> {
    let mut client = state.account_client.clone();
    let grpc_req = build_authed_request(&user.user_id)?;
    let resp = client.get_real_account(grpc_req).await?.into_inner();

    Ok(Json(map_response(resp)?))
}

fn build_authed_request(user_id: &str) -> Result<tonic::Request<GetAccountRequest>, AppError> {
    let mut req = tonic::Request::new(GetAccountRequest {
        user_id: user_id.to_string(),
    });
    let val = MetadataValue::try_from(user_id)
        .map_err(|_| Status::invalid_argument("invalid user_id metadata"))?;
    req.metadata_mut().insert("x-user-id", val);
    Ok(req)
}

fn map_response(resp: GetAccountResponse) -> Result<AccountDetailsDto, AppError> {
    let acc = resp
        .account
        .ok_or_else(|| Status::not_found("account not returned by service"))?;

    let acc_type_str = match AccountType::try_from(acc.r#type).unwrap_or(AccountType::Unspecified) {
        AccountType::Demo => "demo",
        AccountType::Real => "real",
        AccountType::Unspecified => "unspecified",
    };

    let cash_balances = resp
        .cash_balances
        .into_iter()
        .map(|cb| CashBalanceDto {
            id: cb.id,
            account_id: cb.account_id,
            currency: map_currency(cb.currency).to_string(),
            balance_minor: cb.balance_minor,
            available_minor: cb.available_minor,
            reserved_minor: cb.reserved_minor,
            updated_at: cb.updated_at.map(|t| t.to_string()),
        })
        .collect();

    let positions = resp
        .positions
        .into_iter()
        .map(|p| {
            let asset_type = match AssetType::try_from(p.asset_type).unwrap_or(AssetType::Unspecified) {
                AssetType::Stock => "STOCK",
                AssetType::Etf => "ETF",
                AssetType::Crypto => "CRYPTO",
                AssetType::Forex => "FOREX",
                AssetType::Commodity => "COMMODITY",
                AssetType::Unspecified => "UNSPECIFIED",
            };

            PositionDto {
                id: p.id,
                account_id: p.account_id,
                symbol: p.symbol,
                asset_type: asset_type.to_string(),
                currency: map_currency(p.currency).to_string(),
                quantity: p.quantity,
                reserved_quantity: p.reserved_quantity,
                avg_entry_price_minor: p.avg_entry_price_minor,
                updated_at: p.updated_at.map(|t| t.to_string()),
            }
        })
        .collect();

    Ok(AccountDetailsDto {
        account: AccountDto {
            id: acc.id,
            user_id: acc.user_id,
            account_type: acc_type_str.to_string(),
            created_at: acc.created_at.map(|t| t.to_string()),
            updated_at: acc.updated_at.map(|t| t.to_string()),
        },
        cash_balances,
        positions,
    })
}

fn map_currency(c: i32) -> &'static str {
    match Currency::try_from(c).unwrap_or(Currency::Unspecified) {
        Currency::Usd => "USD",
        Currency::Sgd => "SGD",
        Currency::Unspecified => "UNSPECIFIED",
    }
}