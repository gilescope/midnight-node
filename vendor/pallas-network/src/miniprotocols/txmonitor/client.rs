use std::fmt::Debug;
use thiserror::*;

use super::protocol::*;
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

    async fn send_acquire(&mut self) -> Result<(), Error> { unreachable!() 





}

    async fn recv_while_acquiring(&mut self) -> Result<Slot, Error> { unreachable!() 







}

    pub async fn acquire(&mut self) -> Result<Slot, Error> { unreachable!() 


}

    async fn send_request_has_tx(&mut self, id: TxId) -> Result<(), Error> { unreachable!() 





}

    async fn recv_while_requesting_has_tx(&mut self) -> Result<bool, Error> { unreachable!() 







}

    pub async fn query_has_tx(&mut self, id: TxId) -> Result<bool, Error> { unreachable!() 


}

    async fn send_request_next_tx(&mut self) -> Result<(), Error> { unreachable!() 





}

    async fn recv_while_requesting_next_tx(&mut self) -> Result<Option<Tx>, Error> { unreachable!() 







}

    pub async fn query_next_tx(&mut self) -> Result<Option<Tx>, Error> { unreachable!() 


}

    async fn send_request_size_and_capacity(&mut self) -> Result<(), Error> { unreachable!() 





}

    async fn recv_while_requesting_size_and_capacity(
        &mut self,
    ) -> Result<MempoolSizeAndCapacity, Error> { unreachable!() 







}

    pub async fn query_size_and_capacity(&mut self) -> Result<MempoolSizeAndCapacity, Error> { unreachable!() 


}

    pub async fn release(&mut self) -> Result<(), Error> { unreachable!() 





}
}
