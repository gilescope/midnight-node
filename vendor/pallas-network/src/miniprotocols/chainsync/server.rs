use pallas_codec::Fragment;
use std::marker::PhantomData;
use thiserror::Error;
use tracing::debug;

use crate::miniprotocols::Point;
use crate::multiplexer;

use super::{BlockContent, HeaderContent, Message, State, Tip};

#[derive(Error, Debug)]
pub enum ServerError {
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

#[derive(Debug)]
pub enum ClientRequest {
    Intersect(Vec<Point>),
    RequestNext,
}

pub struct Server<O>(State, multiplexer::ChannelBuffer, PhantomData<O>)
where
    Message<O>: Fragment;

impl<O> Server<O>
where
    Message<O>: Fragment,
{
    /// Constructs a new ChainSync `Server` instance.
    ///
    /// # Arguments
    ///
    /// * `channel` - An instance of `multiplexer::AgentChannel` to be used for
    ///   communication.
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 





}

    /// Returns the current state of the server.
    pub fn state(&self) -> &State { unreachable!() 

}

    /// Checks if the server state is done.
    pub fn is_done(&self) -> bool { unreachable!() 

}

    /// Checks if the server has agency.
    pub fn has_agency(&self) -> bool { unreachable!() 







}

    fn assert_agency_is_ours(&self) -> Result<(), ServerError> { unreachable!() 





}

    fn assert_agency_is_theirs(&self) -> Result<(), ServerError> { unreachable!() 





}

    fn assert_outbound_state(&self, msg: &Message<O>) -> Result<(), ServerError> { unreachable!() 










}

    fn assert_inbound_state(&self, msg: &Message<O>) -> Result<(), ServerError> { unreachable!() 






}

    /// Sends a message to the client
    ///
    /// # Arguments
    ///
    /// * `msg` - A reference to the `Message` to be sent.
    ///
    /// # Errors
    ///
    /// Returns an error if the agency is not ours or if the outbound state is
    /// invalid.
    pub async fn send_message(&mut self, msg: &Message<O>) -> Result<(), ServerError> { unreachable!() 









}

    /// Receives the next message from the client.
    ///
    /// # Errors
    ///
    /// Returns an error if the agency is not theirs or if the inbound state is
    /// invalid.
    async fn recv_message(&mut self) -> Result<Message<O>, ServerError> { unreachable!() 







}

    /// Receive a message from the client when the protocol state is Idle.
    ///
    /// # Errors
    ///
    /// Returns an error if the agency is not theirs or if the inbound message
    /// is invalid for Idle protocol state.
    pub async fn recv_while_idle(&mut self) -> Result<Option<ClientRequest>, ServerError> { unreachable!() 
















}

    /// Sends an IntersectNotFound message to the client.
    ///
    /// # Arguments
    ///
    /// * `tip` - the most recent point of the server's chain.
    ///
    /// # Errors
    ///
    /// Returns an error if the message cannot be sent or if it's not valid for
    /// the current state of the server.
    pub async fn send_intersect_not_found(&mut self, tip: Tip) -> Result<(), ServerError> { unreachable!() 







}

    /// Sends an IntersectFound message to the client.
    ///
    /// # Arguments
    ///
    /// * `point` - the first point in the client's provided list of intersect
    ///   points that was found in the servers's current chain.
    /// * `tip` - the most recent point of the server's chain.
    ///
    /// # Errors
    ///
    /// Returns an error if the message cannot be sent or if it's not valid for
    /// the current state of the server.
    pub async fn send_intersect_found(
        &mut self,
        point: Point,
        tip: Tip,
    ) -> Result<(), ServerError> { unreachable!() 







}

    /// Sends a RollForward message to the client.
    ///
    /// # Arguments
    ///
    /// * `content` - the data to send to the client: for example block headers
    ///   for N2N or full blocks for N2C.
    /// * `tip` - the most recent point of the server's chain.
    ///
    /// # Errors
    ///
    /// Returns an error if the message cannot be sent or if it's not valid for
    /// the current state of the server.
    pub async fn send_roll_forward(&mut self, content: O, tip: Tip) -> Result<(), ServerError> { unreachable!() 







}

    /// Sends a RollBackward message to the client.
    ///
    /// # Arguments
    ///
    /// * `point` - point at which the client should rollback their chain to.
    /// * `tip` - the most recent point of the server's chain.
    ///
    /// # Errors
    ///
    /// Returns an error if the message cannot be sent or if it's not valid for
    /// the current state of the server.
    pub async fn send_roll_backward(&mut self, point: Point, tip: Tip) -> Result<(), ServerError> { unreachable!() 







}

    /// Sends an AwaitReply message to the client.
    ///
    /// # Arguments
    ///
    /// * `point` - point at which the client should rollback their chain to.
    /// * `tip` - the most recent point of the server's chain.
    ///
    /// # Errors
    ///
    /// Returns an error if the message cannot be sent or if it's not valid for
    /// the current state of the server.
    pub async fn send_await_reply(&mut self) -> Result<(), ServerError> { unreachable!() 







}
}

pub type N2NServer = Server<HeaderContent>;

pub type N2CServer = Server<BlockContent>;
