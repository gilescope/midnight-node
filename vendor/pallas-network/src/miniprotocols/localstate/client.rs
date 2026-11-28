use pallas_codec::utils::AnyCbor;
use std::fmt::Debug;
use thiserror::*;

use super::{AcquireFailure, Message, State};
use crate::miniprotocols::Point;
use crate::multiplexer;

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

    #[error("failure acquiring point, not found")]
    AcquirePointNotFound,

    #[error("failure acquiring point, too old")]
    AcquirePointTooOld,

    #[error("failure decoding CBOR data")]
    InvalidCbor(pallas_codec::minicbor::decode::Error),

    #[error("error while sending or receiving data through the channel")]
    Plexer(multiplexer::Error),
}

impl From<AcquireFailure> for ClientError {
    fn from(x: AcquireFailure) -> Self { unreachable!() 




}
}

pub struct GenericClient(State, multiplexer::ChannelBuffer);

impl GenericClient {
    pub fn new(channel: multiplexer::AgentChannel) -> Self { unreachable!() 

}

    pub fn state(&self) -> &State { unreachable!() 

}

    pub fn is_done(&self) -> bool { unreachable!() 

}

    #[allow(clippy::match_like_matches_macro)]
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

    pub async fn send_acquire(&mut self, point: Option<Point>) -> Result<(), ClientError> { unreachable!() 





}

    pub async fn send_reacquire(&mut self, point: Option<Point>) -> Result<(), ClientError> { unreachable!() 





}

    pub async fn send_release(&mut self) -> Result<(), ClientError> { unreachable!() 





}

    pub async fn send_done(&mut self) -> Result<(), ClientError> { unreachable!() 





}

    pub async fn recv_while_acquiring(&mut self) -> Result<(), ClientError> { unreachable!() 











}

    pub async fn acquire(&mut self, point: Option<Point>) -> Result<(), ClientError> { unreachable!() 


}

    pub async fn send_query(&mut self, request: AnyCbor) -> Result<Message, ClientError> { unreachable!() 





}

    pub async fn recv_while_querying(&mut self) -> Result<AnyCbor, ClientError> { unreachable!() 







}

    pub async fn query_any(&mut self, request: AnyCbor) -> Result<AnyCbor, ClientError> { unreachable!() 


}

    pub async fn query<Q, R>(&mut self, request: Q) -> Result<R, ClientError>
    where
        Q: pallas_codec::minicbor::Encode<()>,
        for<'b> R: pallas_codec::minicbor::Decode<'b, ()>,
    { unreachable!() 




}
}

pub type Client = GenericClient;
