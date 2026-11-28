use std::marker::PhantomData;

use pallas_codec::Fragment;
use tracing::{debug, warn};

use super::{Error, Message, RefuseReason, State, VersionNumber, VersionTable};
use crate::multiplexer;

pub struct Server<D>(State, multiplexer::ChannelBuffer, PhantomData<D>);

impl<D> Server<D>
where
    D: std::fmt::Debug + Clone + std::cmp::PartialEq,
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

    pub async fn receive_proposed_versions(&mut self) -> Result<VersionTable<D>, Error> { unreachable!() 







}

    pub async fn accept_version(
        &mut self,
        version: VersionNumber,
        extra_params: D,
    ) -> Result<(), Error> { unreachable!() 





}

    pub async fn refuse(&mut self, reason: RefuseReason) -> Result<(), Error> { unreachable!() 





}

    /// Perform a handshake with the client
    ///
    /// Performs a full handshake with the client, where `versions` are the
    /// acceptable versions supported by the server.
    pub async fn handshake(
        &mut self,
        versions: VersionTable<D>,
    ) -> Result<Option<(VersionNumber, D)>, Error> { unreachable!() 






















































}

    pub fn unwrap(self) -> multiplexer::AgentChannel { unreachable!() 

}
}

pub type N2NServer = Server<super::n2n::VersionData>;

pub type N2CServer = Server<super::n2c::VersionData>;
