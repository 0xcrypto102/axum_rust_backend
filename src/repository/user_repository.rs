use diesel::prelude::*;
use crate::model::user::{User, NewUser};
use crate::schemas::schema::users::dsl::*;

pub fn find_or_create(conn: &mut PgConnection, addr: &str, new_nonce: &str) -> QueryResult<User> {
    if let Ok(user) = users.filter(wallet_address.eq(addr)).first::<User>(conn) {
        diesel::update(users.filter(wallet_address.eq(addr)))
            .set(nonce.eq(new_nonce))
            .execute(conn)?;
        users.filter(wallet_address.eq(addr)).first(conn)
    } else {
        let new_user = NewUser {
            wallet_address: addr,
            nonce: new_nonce,
        };
        diesel::insert_into(users)
            .values(&new_user)
            .get_result(conn)
    }
}

pub fn get_user_by_address(conn: &mut PgConnection, addr: &str) -> QueryResult<User> {
    users.filter(wallet_address.eq(addr)).first(conn)
}
