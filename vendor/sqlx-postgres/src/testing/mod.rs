use std::fmt::Write;
use std::ops::Deref;
use std::str::FromStr;
use std::time::Duration;

use futures_core::future::BoxFuture;

use once_cell::sync::OnceCell;
use sqlx_core::connection::Connection;
use sqlx_core::query_scalar::query_scalar;

use crate::error::Error;
use crate::executor::Executor;
use crate::pool::{Pool, PoolOptions};
use crate::query::query;
use crate::{PgConnectOptions, PgConnection, Postgres};

pub(crate) use sqlx_core::testing::*;

// Using a blocking `OnceCell` here because the critical sections are short.
static MASTER_POOL: OnceCell<Pool<Postgres>> = OnceCell::new();
// Automatically delete any databases created before the start of the test binary.

impl TestSupport for Postgres {
    fn test_context(args: &TestArgs) -> BoxFuture<'_, Result<TestContext<Self>, Error>> { unreachable!() 

}

    fn cleanup_test(db_name: &str) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 









}

    fn cleanup_test_dbs() -> BoxFuture<'static, Result<Option<usize>, Error>> { unreachable!() 










































}

    fn snapshot(
        _conn: &mut Self::Connection,
    ) -> BoxFuture<'_, Result<FixtureSnapshot<Self>, Error>> { unreachable!() 



}
}

async fn test_context(args: &TestArgs) -> Result<TestContext<Postgres>, Error> { unreachable!() 






























































































}

async fn do_cleanup(conn: &mut PgConnection, db_name: &str) -> Result<(), Error> { unreachable!() 








}
