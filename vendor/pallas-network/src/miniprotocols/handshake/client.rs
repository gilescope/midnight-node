use pallas_codec::Fragment;
use std::fmt::Debug;
use std::marker::PhantomData;
use tracing::debug;

use super::{Error, Message, RefuseReason, State, VersionNumber, VersionTable};
use crate::multiplexer;

#[derive(Debug)]
pub enum Confirmation<D: Debug + Clone> {
    Accepted(VersionNumber, D),
    Rejected(RefuseReason),
    QueryReply(VersionTable<D>),
}

pub struct Client<D>(State, multiplexer::ChannelBuffer, PhantomData<D>);

impl<D> Client<D>
where
    D: Debug + Clone,
    Message<D>: Fragment,
{
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 





}

    pub fn state(&self) -> &State { unreachable!() 

}

    pub fn is_done(&self) -> bool { unreachable!() 

}

    pub fn has_agency(&self) -> bool { unreachable!() 





}

    fn assert_agency_is_ours(&self) -> Result<(), Error> { unreachable!() 





}

    fn assert_agency_is_theirs(&self) -> Result<(), Error> { unreachable!() 





}

    fn assert_outbound_state(&self, msg: &Message<D>) -> Result<(), Error> { unreachable!() 




}

    fn assert_inbound_state(&self, msg: &Message<D>) -> Result<(), Error> { unreachable!() 






}

    pub async fn send_message(&mut self, msg: &Message<D>) -> Result<(), Error> { unreachable!() 





}

    pub async fn recv_message(&mut self) -> Result<Message<D>, Error> { unreachable!() 





}

    pub async fn send_propose(&mut self, versions: VersionTable<D>) -> Result<(), Error> { unreachable!() 







}

    pub async fn recv_while_confirm(&mut self) -> Result<Confirmation<D>, Error> { unreachable!() 




















}

    pub async fn handshake(&mut self, versions: VersionTable<D>) -> Result<Confirmation<D>, Error> { unreachable!() 


}

    pub fn unwrap(self) -> multiplexer::AgentChannel { unreachable!() 

}
}

pub type N2NClient = Client<super::n2n::VersionData>;

pub type N2CClient = Client<super::n2c::VersionData>;
