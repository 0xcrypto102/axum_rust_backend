use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct RequestNonceDTO {
    pub wallet_address: String,
}

#[derive(Deserialize)]
pub struct VerifySignatureDTO {
    pub wallet_address: String,
    pub signature: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
}
