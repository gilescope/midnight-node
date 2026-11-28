use std::marker::PhantomData;

use thiserror::Error;
use tracing::debug;

use pallas_codec::Fragment;

use crate::miniprotocols::localtxsubmission::{EraTx, Message, RejectReason, State};
use crate::multiplexer;

/// Cardano specific instantiation of LocalTxSubmission client.
pub type Client = GenericClient<EraTx, RejectReason>;

/// A generic Ouroboros client for submitting a generic transaction
/// to a server, which possibly results in a generic rejection.
pub struct GenericClient<Tx, Reject> {
    state: State,
    muxer: multiplexer::ChannelBuffer,
    pd_tx: PhantomData<Tx>,
    pd_reject: PhantomData<Reject>,
}

impl<Tx, Reject> GenericClient<Tx, Reject>
where
    Message<Tx, Reject>: Fragment,
{
    /// Constructs a new LocalTxSubmission `Client` instance.
    ///
    /// # Arguments
    /// * `channel` - An instance of `multiplexer::AgentChannel` to be used for
    ///   communication.
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 






}

    /// Submits the given `tx` to the server.
    ///
    /// # Arguments
    /// * `tx` - transaction to submit.
    ///
    /// # Errors
    /// Returns an error if the agency is not ours or if the outbound state is
    /// invalid.
    pub async fn submit_tx(&mut self, tx: Tx) -> Result<Response<Reject>, Error> { unreachable!() 


}

    /// Terminates the protocol gracefully.
    ///
    /// # Errors
    /// Returns an error if the agency is not ours or if the outbound state is
    /// invalid.
    pub async fn terminate_gracefully(&mut self) -> Result<(), Error> { unreachable!() 





}

    /// Returns the current state of the client.
    fn state(&self) -> &State { unreachable!() 

}

    /// Checks if the client has agency.
    fn has_agency(&self) -> bool { unreachable!() 




}

    fn assert_agency_is_ours(&self) -> Result<(), Error> { unreachable!() 





}

    fn assert_agency_is_theirs(&self) -> Result<(), Error> { unreachable!() 





}

    fn assert_outbound_state(&self, msg: &Message<Tx, Reject>) -> Result<(), Error> { unreachable!() 




}

    fn assert_inbound_state(&self, msg: &Message<Tx, Reject>) -> Result<(), Error> { unreachable!() 




}

    /// Sends a message to the server
    ///
    /// # Arguments
    ///
    /// * `msg` - A reference to the `Message` to be sent.
    ///
    /// # Errors
    /// Returns an error if the agency is not ours or if the outbound state is
    /// invalid.
    async fn send_message(&mut self, msg: &Message<Tx, Reject>) -> Result<(), Error> { unreachable!() 









}

    /// Receives the next message from the server.
    ///
    /// # Errors
    /// Returns an error if the agency is not theirs or if the inbound state is
    /// invalid.
    async fn recv_message(&mut self) -> Result<Message<Tx, Reject>, Error> { unreachable!() 











}

    /// Sends SubmitTx message to the server.
    ///
    /// # Arguments
    /// * `tx` - transaction to submit.
    ///
    /// # Errors
    /// Returns an error if the agency is not ours or if the outbound state is
    /// invalid.
    async fn send_submit_tx(&mut self, tx: Tx) -> Result<(), Error> { unreachable!() 







}

    /// Receives SubmitTx response from the server.
    ///
    /// # Errors
    /// Returns an error if the inbound message is invalid.
    async fn recv_submit_tx_response(&mut self) -> Result<Response<Reject>, Error> { unreachable!() 













}
}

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
    ChannelError(multiplexer::Error),
}

#[derive(Debug)]
pub enum Response<Reject> {
    Accepted,
    Rejected(Reject),
}
