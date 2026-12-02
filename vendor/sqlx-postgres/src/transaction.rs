use futures_core::future::BoxFuture;
use sqlx_core::database::Database;
use std::borrow::Cow;

use crate::error::Error;
use crate::executor::Executor;

use crate::{PgConnection, Postgres};

pub(crate) use sqlx_core::transaction::*;

/// Implementation of [`TransactionManager`] for PostgreSQL.
pub struct PgTransactionManager;

impl TransactionManager for PgTransactionManager {
    type Database = Postgres;

    fn begin<'conn>(
        conn: &'conn mut PgConnection,
        statement: Option<Cow<'static, str>>,
    ) -> BoxFuture<'conn, Result<(), Error>> { unreachable!() 





















}

    fn commit(conn: &mut PgConnection) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 










}

    fn rollback(conn: &mut PgConnection) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 












}

    fn start_rollback(conn: &mut PgConnection) { unreachable!() 






}

    fn get_transaction_depth(conn: &<Self::Database as Database>::Connection) -> usize { unreachable!() 

}
}

struct Rollback<'c> {
    conn: &'c mut PgConnection,
    defuse: bool,
}

impl Drop for Rollback<'_> {
    fn drop(&mut self) { unreachable!() 



}
}

impl<'c> Rollback<'c> {
    fn new(conn: &'c mut PgConnection) -> Self { unreachable!() 




}
    fn defuse(mut self) { unreachable!() 

}
}
