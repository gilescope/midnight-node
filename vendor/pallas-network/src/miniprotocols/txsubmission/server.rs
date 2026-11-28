use std::marker::PhantomData;

use pallas_codec::Fragment;

use super::{
    protocol::{Blocking, Error, Message, State, TxCount, TxIdAndSize},
    EraTxBody, EraTxId,
};
use crate::multiplexer;

pub enum Reply<TxId, TxBody> {
    TxIds(Vec<TxIdAndSize<TxId>>),
    Txs(Vec<TxBody>),
    Done,
}

/// A generic implementation of an ouroboros server protocol ready to request
/// and receive transactions from a client
pub struct GenericServer<TxId, TxBody>(
    State,
    multiplexer::ChannelBuffer,
    PhantomData<TxId>,
    PhantomData<TxBody>,
)
where
    Message<TxId, TxBody>: Fragment;

/// A Cardano specific server for the ouroboros TxSubmission protocol
pub type Server = GenericServer<EraTxId, EraTxBody>;

impl<TxId, TxBody> GenericServer<TxId, TxBody>
where
    Message<TxId, TxBody>: Fragment,
{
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

    /// As a server in a specific state, am I allowed to send this message?
    fn assert_outbound_state(&self, msg: &Message<TxId, TxBody>) -> Result<(), Error> { unreachable!() 





}

    /// As a server in a specific state, am I allowed to receive this message?
    fn assert_inbound_state(&self, msg: &Message<TxId, TxBody>) -> Result<(), Error> { unreachable!() 








}

    pub async fn send_message(&mut self, msg: &Message<TxId, TxBody>) -> Result<(), Error> { unreachable!() 





}

    pub async fn recv_message(&mut self) -> Result<Message<TxId, TxBody>, Error> { unreachable!() 





}

    pub async fn wait_for_init(&mut self) -> Result<(), Error> { unreachable!() 









}

    pub async fn acknowledge_and_request_tx_ids(
        &mut self,
        blocking: Blocking,
        acknowledge: TxCount,
        count: TxCount,
    ) -> Result<(), Error> { unreachable!() 








}

    pub async fn request_txs(&mut self, ids: Vec<TxId>) -> Result<(), Error> { unreachable!() 





}

    pub async fn receive_next_reply(&mut self) -> Result<Reply<TxId, TxBody>, Error> { unreachable!() 
















}
}
