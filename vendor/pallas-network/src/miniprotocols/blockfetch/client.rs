use thiserror::Error;
use tracing::{debug, warn};

use crate::miniprotocols::common::Point;
use crate::multiplexer;

use super::{Message, State};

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

    #[error("requested range doesn't contain any blocks")]
    NoBlocks,

    #[error("error while sending or receiving data through the multiplexer")]
    Plexer(multiplexer::Error),
}

pub type Body = Vec<u8>;

pub type Range = (Point, Point);

pub type HasBlocks = Option<()>;

/// Represents the client for the BlockFetch mini-protocol.
///
/// This struct is used to interact with the Cardano network and fetch blocks
/// from a remote node. It handles the state transitions and message exchange
/// required to communicate with the network using the BlockFetch mini-protocol.
pub struct Client(State, multiplexer::ChannelBuffer);

impl Client {
    /// Create a new BlockFetch client from a multiplexer agent channel.
    ///
    /// # Arguments
    ///
    /// * `channel` - A multiplexer agent channel used for communication with
    ///   the remote node.
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 

}

    /// Get the current state of the client.
    ///
    /// Returns the current state of the client.
    pub fn state(&self) -> &State { unreachable!() 

}

    /// Check if the client is done.
    ///
    /// Returns true if the client is in the `Done` state, false otherwise.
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

    pub async fn send_request_range(&mut self, range: (Point, Point)) -> Result<(), ClientError> { unreachable!() 





}

    pub async fn recv_while_busy(&mut self) -> Result<HasBlocks, ClientError> { unreachable!() 













}

    /// Send a request for a specific range of blocks to the remote node.
    ///
    /// # Arguments
    ///
    /// * `range` - A tuple of two `Point` instances representing the start and
    ///   end of the requested block range.
    pub async fn request_range(&mut self, range: Range) -> Result<HasBlocks, ClientError> { unreachable!() 



}

    /// Receive blocks while the client is in the `Streaming` state.
    ///
    /// Returns a block's body if a block is received, or `None` if the
    /// streaming has ended.
    pub async fn recv_while_streaming(&mut self) -> Result<Option<Body>, ClientError> { unreachable!() 










}

    /// Fetch a single block by its `Point`.
    ///
    /// # Arguments
    ///
    /// * `point` - The `Point` of the block to fetch.
    ///
    /// Returns the block's body if the block is found, or an `Error` if the
    /// block is not found or an invalid message is received.
    pub async fn fetch_single(&mut self, point: Point) -> Result<Body, ClientError> { unreachable!() 















}

    /// Fetch a range of blocks.
    ///
    /// # Arguments
    ///
    /// * `range` - A tuple of two `Point` instances representing the start and
    ///   end of the requested block range.
    ///
    /// Returns a vector of block bodies for the requested range, or an `Error`
    /// if the range is not found.
    pub async fn fetch_range(&mut self, range: Range) -> Result<Vec<Body>, ClientError> { unreachable!() 












}

    /// Send a `ClientDone` message to the remote node and set the client's
    /// state to `Done`.
    ///
    /// Returns `Ok(())` if the message is sent successfully, or an `Error` if
    /// the agency is not ours.
    pub async fn send_done(&mut self) -> Result<(), ClientError> { unreachable!() 





}
}
