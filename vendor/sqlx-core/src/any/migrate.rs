use crate::any::driver;
use crate::any::{Any, AnyConnection};
use crate::error::Error;
use crate::migrate::{AppliedMigration, Migrate, MigrateDatabase, MigrateError, Migration};
use futures_core::future::BoxFuture;
use std::time::Duration;

impl MigrateDatabase for Any {
    fn create_database(url: &str) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 






}

    fn database_exists(url: &str) -> BoxFuture<'_, Result<bool, Error>> { unreachable!() 






}

    fn drop_database(url: &str) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 






}

    fn force_drop_database(url: &str) -> BoxFuture<'_, Result<(), Error>> { unreachable!() 






}
}

impl Migrate for AnyConnection {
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
