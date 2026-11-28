use std::marker::PhantomData;

use crate::multiplexer;
use pallas_codec::Fragment;

use super::{
    protocol::{Error, Message, State, TxIdAndSize},
    EraTxBody, EraTxId,
};

pub enum Request<TxId> {
    TxIds(u16, u16),
    TxIdsNonBlocking(u16, u16),
    Txs(Vec<TxId>),
}

/// A generic Ouroboros client for submitting a generic notion of "transactions"
/// to another server
pub struct GenericClient<TxId, TxBody>(
    State,
    multiplexer::ChannelBuffer,
    PhantomData<TxId>,
    PhantomData<TxBody>,
)
where
    Message<TxId, TxBody>: Fragment;

/// A cardano specific instantiation of the ouroboros protocol
pub type Client = GenericClient<EraTxId, EraTxBody>;

impl<TxId, TxBody> GenericClient<TxId, TxBody>
where
    Message<TxId, TxBody>: Fragment,
{
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 






}

    pub fn state(&self) -> &State { unreachable!() 

}

    pub fn is_done(&self) -> bool { unreachable!() 

}

    



    







    







    











    








    pub async fn send_message(&mut self, msg: &Message<TxId, TxBody>) -> Result<(), Error> { unreachable!() 





}

    pub async fn recv_message(&mut self) -> Result<Message<TxId, TxBody>, Error> { unreachable!() 





}

    pub async fn send_init(&mut self) -> Result<(), Error> { unreachable!() 





}

    pub async fn reply_tx_ids(&mut self, ids: Vec<TxIdAndSize<TxId>>) -> Result<(), Error> { unreachable!() 





}

    pub async fn reply_txs(&mut self, txs: Vec<TxBody>) -> Result<(), Error> { unreachable!() 





}

    pub async fn next_request(&mut self) -> Result<Request<TxId>, Error> { unreachable!() 

















}

    pub async fn send_done(&mut self) -> Result<(), Error> { unreachable!() 





}
}
