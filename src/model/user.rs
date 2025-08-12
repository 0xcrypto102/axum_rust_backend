use chrono::NaiveDateTime;
use serde::{Serialize, Deserialize};
use diesel::{Queryable, Insertable};
use crate::schemas::schema::users;

#[derive(Queryable, Debug, Clone, Serialize)]
pub struct User {
    pub id: i32,
    pub wallet_address: String,
    pub nonce: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Insertable, Debug)]
#[diesel(table_name = users)]
pub struct NewUser<'a> {
    pub wallet_address: &'a str,
    pub nonce: &'a str,
}
