// @generated automatically by Diesel CLI.
diesel::table! {
    users (id) {
        id -> Int4,
        wallet_address -> Text,
        nonce -> Text,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}

diesel::allow_tables_to_appear_in_same_query!(
    users,
);
