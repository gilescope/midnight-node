use super::Status;

#[derive(Debug)]
pub enum SocksV5Error {
    HostTooLong,
    Auth(AuthError),
    Command(Status),
}

#[derive(Debug)]
pub enum AuthError {
    Unsupported,
    MethodMismatch,
    Failed,
}

impl From<Status> for SocksV5Error {
    fn from(err: Status) -> Self { unreachable!() 

}
}

impl From<AuthError> for SocksV5Error {
    fn from(err: AuthError) -> Self { unreachable!() 

}
}

impl std::fmt::Display for SocksV5Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unreachable!() 





}
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unreachable!() 





}
}
