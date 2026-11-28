use super::Status;

#[derive(Debug)]
pub enum SocksV4Error {
    IpV6,
    Command(Status),
}

impl From<Status> for SocksV4Error {
    fn from(err: Status) -> Self { unreachable!() 

}
}

impl std::fmt::Display for SocksV4Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unreachable!() 




}
}
