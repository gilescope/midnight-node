use std::str::FromStr;
use std::time::Duration;
use std::time::Instant;

use futures_core::future::BoxFuture;

pub(crate) use sqlx_core::migrate::MigrateError;
pub(crate) use sqlx_core::migrate::{AppliedMigration, Migration};
pub(crate) use sqlx_core::migrate::{Migrate, MigrateDatabase};

use crate::connection::{ConnectOptions, Connection};
use crate::error::Error;
use crate::executor::Executor;
use crate::query::query;
use crate::query_as::query_as;
use crate::query_scalar::query_scalar;
use crate::{PgConnectOptions, PgConnection, Postgres};

fn parse_for_maintenance(url: &str) -> Result<(PgConnectOptions, String), Error> { unreachable!() 



















}

impl MigrateDatabase for Postgres {
    fn create_database(url: &str) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 













}

    fn database_exists(url: &str) -> BoxFuture<'_, Result<bool, Error>> { unreachable!() 












}

    fn drop_database(url: &str) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 













}

    fn force_drop_database(url: &str) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 




















}
}

impl Migrate for PgConnection {
    fn ensure_migrations_table(&mut self) -> BoxFuture<'_, Result<(), MigrateError>> { unreachable!() 


















}

    fn dirty_version(&mut self) -> BoxFuture<'_, Result<Option<i64>, MigrateError>> { unreachable!() 










}

    fn list_applied_migrations(
        &mut self,
    ) -> BoxFuture<'_, Result<Vec<AppliedMigration>, MigrateError>> { unreachable!() 

















}

    fn lock(&mut self) -> BoxFuture<'_, Result<(), MigrateError>> { unreachable!() 


















}

    fn unlock(&mut self) -> BoxFuture<'_, Result<(), MigrateError>> { unreachable!() 












}

    fn apply<'e: 'm, 'm>(
        &'e mut self,
        migration: &'m Migration,
    ) -> BoxFuture<'m, Result<Duration, MigrateError>> { unreachable!() 






































}

    fn revert<'e: 'm, 'm>(
        &'e mut self,
        migration: &'m Migration,
    ) -> BoxFuture<'m, Result<Duration, MigrateError>> { unreachable!() 


















}
}

async fn execute_migration(
    conn: &mut PgConnection,
    migration: &Migration,
) -> Result<(), MigrateError> { unreachable!() 



















}

async fn revert_migration(
    conn: &mut PgConnection,
    migration: &Migration,
) -> Result<(), MigrateError> { unreachable!() 












}

async fn current_database(conn: &mut PgConnection) -> Result<String, MigrateError> { unreachable!() 




}

// inspired from rails: https://github.com/rails/rails/blob/6e49cc77ab3d16c06e12f93158eaf3e507d4120e/activerecord/lib/active_record/migration.rb#L1308
fn generate_lock_id(database_name: &str) -> i64 { unreachable!() 



}
