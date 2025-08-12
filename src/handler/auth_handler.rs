use axum::{extract::{State, Json}, http::StatusCode};
use ethers::types::{Address, Signature};
use crate::{AppState, dto::auth::{RequestNonceDTO, VerifySignatureDTO, AuthResponse}, service::jwt};
use rand::Rng;
use diesel::RunQueryDsl;

pub async fn request_nonce(
    State(state): State<AppState>,
    Json(payload): Json<RequestNonceDTO>,
) -> Result<Json<String>, StatusCode> {
    let nonce: String = rand::thread_rng().gen_range(100000..999999).to_string();

    let mut conn = state.db.get().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let user = crate::repository::user_repository::find_or_create(&mut conn, &payload.wallet_address, &nonce)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(user.nonce))
}

pub async fn verify_signature(
    State(state): State<AppState>,
    Json(payload): Json<VerifySignatureDTO>,
) -> Result<Json<AuthResponse>, StatusCode> {
    let mut conn = state.db.get().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let user = crate::repository::user_repository::get_user_by_address(&mut conn, &payload.wallet_address)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let msg = format!("\x19Ethereum Signed Message:\n{}{}", user.nonce.len(), user.nonce);
    let hash = ethers::utils::keccak256(msg);

    let sig = payload.signature.parse::<Signature>().map_err(|_| StatusCode::BAD_REQUEST)?;
    let recovered = sig.recover(hash).map_err(|_| StatusCode::UNAUTHORIZED)?;

    if recovered != payload.wallet_address.parse::<Address>().unwrap() {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = jwt::generate_token(&payload.wallet_address);
    Ok(Json(AuthResponse { token }))
}

pub async fn me() -> &'static str {
    "Authenticated"
}
