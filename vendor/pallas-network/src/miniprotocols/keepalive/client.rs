use rand::Rng;
use std::fmt::Debug;
use thiserror::*;
use tracing::debug;

use super::protocol::*;
use crate::multiplexer;

#[derive(Error, Debug)]
pub enum ClientError {
    #[error("attempted to receive message while agency is ours")]
    AgencyIsOurs,

    #[error("attempted to send message while agency is theirs")]
    AgencyIsTheirs,

    #[error("inbound message is not valid for current state")]
    InvalidInbound,

    #[error("outbound message is not valid for current state")]
    InvalidOutbound,

    #[error("keepalive cookie mismatch")]
    KeepAliveCookieMismatch,

    #[error("error while sending or receiving data through the channel")]
    Plexer(multiplexer::Error),
}

pub struct Client(State, multiplexer::ChannelBuffer);

impl Client {
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 

}

    pub fn state(&self) -> &State { unreachable!() 

}

    pub fn is_done(&self) -> bool { unreachable!() 

}

    fn has_agency(&self) -> bool { unreachable!() 





}

    fn assert_agency_is_ours(&self) -> Result<(), ClientError> { unreachable!() 





}

    fn assert_agency_is_theirs(&self) -> Result<(), ClientError> { unreachable!() 





}

    fn assert_outbound_state(&self, msg: &Message) -> Result<(), ClientError> { unreachable!() 





}

    fn assert_inbound_state(&self, msg: &Message) -> Result<(), ClientError> { unreachable!() 




}

    pub async fn send_message(&mut self, msg: &Message) -> Result<(), ClientError> { unreachable!() 








}

    pub async fn recv_message(&mut self) -> Result<Message, ClientError> { unreachable!() 





}

    pub async fn send_keepalive_request(&mut self) -> Result<(), ClientError> { unreachable!() 








}

    pub async fn recv_keepalive_response(&mut self) -> Result<(), ClientError> { unreachable!() 














}

    pub async fn keepalive_roundtrip(&mut self) -> Result<(), ClientError> { unreachable!() 




}
}
