use crate::any::AnyConnection;
use crate::connection::{ConnectOptions, LogSettings};
use crate::error::Error;
use futures_core::future::BoxFuture;
use log::LevelFilter;
use std::str::FromStr;
use std::time::Duration;
use url::Url;

/// Opaque options for connecting to a database. These may only be constructed by parsing from
/// a connection url.
///
/// ```text
/// postgres://postgres:password@localhost/database
/// mysql://root:password@localhost/database
/// ```
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct AnyConnectOptions {
    pub database_url: Url,
    pub log_settings: LogSettings,
}
impl FromStr for AnyConnectOptions {
    type Err = Error;

    fn from_str(url: &str) -> Result<Self, Self::Err> { unreachable!() 






}
}

impl ConnectOptions for AnyConnectOptions {
    type Connection = AnyConnection;

    fn from_url(url: &Url) -> Result<Self, Error> { unreachable!() 




}

    fn to_url_lossy(&self) -> Url { unreachable!() 

}

    #[inline]
    fn connect(&self) -> BoxFuture<'_, Result<AnyConnection, Error>> { unreachable!() 

}

    fn log_statements(mut self, level: LevelFilter) -> Self { unreachable!() 


}

    fn log_slow_statements(mut self, level: LevelFilter, duration: Duration) -> Self { unreachable!() 



}
}
