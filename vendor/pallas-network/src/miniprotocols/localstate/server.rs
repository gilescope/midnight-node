use pallas_codec::utils::AnyCbor;
use std::fmt::Debug;
use thiserror::*;

use super::{AcquireFailure, Message, State};
use crate::miniprotocols::Point;
use crate::multiplexer;

#[derive(Error, Debug)]
pub enum Error {
    #[error("attempted to receive message while agency is ours")]
    AgencyIsOurs,
    #[error("attempted to send message while agency is theirs")]
    AgencyIsTheirs,
    #[error("inbound message is not valid for current state")]
    InvalidInbound,
    #[error("outbound message is not valid for current state")]
    InvalidOutbound,
    #[error("error while sending or receiving data through the channel")]
    Plexer(multiplexer::Error),
}

/// Request received from the client to acquire the ledger
pub struct ClientAcquireRequest(pub Option<Point>);

/// Request received from the client when in the Acquired state
#[derive(Debug)]
pub enum ClientQueryRequest {
    ReAcquire(Option<Point>),
    Query(AnyCbor),
    Release,
}

pub struct GenericServer(State, multiplexer::ChannelBuffer);

impl GenericServer {
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 

}

    pub fn state(&self) -> &State { unreachable!() 

}

    pub fn is_done(&self) -> bool { unreachable!() 

}

    fn has_agency(&self) -> bool { unreachable!() 

}

    fn assert_agency_is_ours(&self) -> Result<(), Error> { unreachable!() 





}

    fn assert_agency_is_theirs(&self) -> Result<(), Error> { unreachable!() 





}

    fn assert_outbound_state(&self, msg: &Message) -> Result<(), Error> { unreachable!() 






}

    fn assert_inbound_state(&self, msg: &Message) -> Result<(), Error> { unreachable!() 








}

    pub async fn send_message(&mut self, msg: &Message) -> Result<(), Error> { unreachable!() 





}

    pub async fn recv_message(&mut self) -> Result<Message, Error> { unreachable!() 





}

    pub async fn send_failure(&mut self, reason: AcquireFailure) -> Result<(), Error> { unreachable!() 





}

    pub async fn send_acquired(&mut self) -> Result<(), Error> { unreachable!() 





}

    pub async fn send_result(&mut self, response: AnyCbor) -> Result<(), Error> { unreachable!() 





}

    /// Receive a message from the Client when the protocol is in the Idle state
    ///
    /// Returns the client's request to acquire the ledger or None if a Done
    /// message was received from the client causing the protocol to finish.
    pub async fn recv_while_idle(&mut self) -> Result<Option<ClientAcquireRequest>, Error> { unreachable!() 











}

    pub async fn recv_while_acquired(&mut self) -> Result<ClientQueryRequest, Error> { unreachable!() 















}
}

pub type Server = GenericServer;
