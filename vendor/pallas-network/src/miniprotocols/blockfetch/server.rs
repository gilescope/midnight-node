use thiserror::Error;

use crate::multiplexer;

use super::{Body, Message, Range, State};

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

    #[error("error while sending or receiving data through the multiplexer")]
    Plexer(multiplexer::Error),
}

#[derive(Debug)]
pub struct BlockRequest(pub Range);

/// Represents the server for the BlockFetch mini-protocol.
pub struct Server(State, multiplexer::ChannelBuffer);

impl Server {
    /// Create a new BlockFetch server from a multiplexer agent channel.
    ///
    /// # Arguments
    ///
    /// * `channel` - A multiplexer agent channel used for communication with
    ///   the server.
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 

}

    /// Get the current state of the server.
    ///
    /// Returns the current state of the server.
    pub fn state(&self) -> &State { unreachable!() 

}

    /// Check if the server is done.
    ///
    /// Returns true if server is in the `Done` state, false otherwise.
    pub fn is_done(&self) -> bool { unreachable!() 

}

    fn has_agency(&self) -> bool { unreachable!() 






}

    fn assert_agency_is_ours(&self) -> Result<(), ServerError> { unreachable!() 





}

    fn assert_agency_is_theirs(&self) -> Result<(), ServerError> { unreachable!() 





}

    fn assert_outbound_state(&self, msg: &Message) -> Result<(), ServerError> { unreachable!() 







}

    fn assert_inbound_state(&self, msg: &Message) -> Result<(), ServerError> { unreachable!() 





}

    pub async fn send_message(&mut self, msg: &Message) -> Result<(), ServerError> { unreachable!() 








}

    pub async fn recv_message(&mut self) -> Result<Message, ServerError> { unreachable!() 





}

    pub async fn send_start_batch(&mut self) -> Result<(), ServerError> { unreachable!() 





}

    pub async fn send_no_blocks(&mut self) -> Result<(), ServerError> { unreachable!() 





}

    pub async fn send_block(&mut self, body: Body) -> Result<(), ServerError> { unreachable!() 




}

    pub async fn send_batch_done(&mut self) -> Result<(), ServerError> { unreachable!() 





}

    /// Receive a message from the client while the miniprotocol is in the
    /// `Idle` state.
    ///
    /// If the message is a `RequestRange`, return the requested range and
    /// progess the server state to `Busy`. If the message is a `ClientDone`,
    /// return None and progress the server state to `Done`. For any other
    /// incoming message type return an `Error`.
    pub async fn recv_while_idle(&mut self) -> Result<Option<BlockRequest>, ServerError> { unreachable!() 













}

    /// Return a range of blocks to the client, starting in the `Busy` state and
    /// progressing the state machine as required to send all the blocks to the
    /// client.
    ///
    /// # Arguments
    ///
    /// * `blocks` - Ordered list of block bodies corresponding to the client's
    ///   requested range.
    pub async fn send_block_range(&mut self, blocks: Vec<Body>) -> Result<(), ServerError> { unreachable!() 











}
}
