// use crate::{
//     dto::tx_response_dto::TxResponse,
//     model::tx::Transaction,
// };

// pub fn to_tx_response(tx: &Transaction) -> TxResponse {
//     TxResponse {
//         tx_hash: tx.tx_hash.clone(),
//         to_address: tx.to_address.clone(),
//         value: tx.value,
//         status: tx.status.clone(),
//         block_number: tx.block_number,
//         created_at: tx.created_at.to_string(),
//     }
// }