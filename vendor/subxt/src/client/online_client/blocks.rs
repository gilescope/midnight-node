use crate::backend::{BlockRef, StreamOfResults};
use crate::client::{ClientAtBlock, OnlineClient, OnlineClientAtBlockImpl};
use crate::config::{Config, HashFor, Header};
use crate::error::{BlocksError, OnlineClientAtBlockError};
use futures::{Stream, StreamExt};
use std::pin::Pin;
use std::task::{Context, Poll};

/// A stream of blocks.
#[derive(Debug)]
pub struct Blocks<T: Config> {
    client: OnlineClient<T>,
    stream: StreamOfResults<(T::Header, BlockRef<HashFor<T>>)>,
}

impl<T: Config> Blocks<T> {
    pub(crate) fn from_headers_stream(
        client: OnlineClient<T>,
        stream: StreamOfResults<(T::Header, BlockRef<HashFor<T>>)>,
    ) -> Self { unreachable!() 

}

    /// Return the next block in the stream when it is produced.
    pub async fn next(&mut self) -> Option<Result<Block<T>, BlocksError>> { unreachable!() 

}
}

impl<T: Config> Stream for Blocks<T> {
    type Item = Result<Block<T>, BlocksError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> { unreachable!() 
















}
}

/// A block from the stream of blocks.
#[derive(Debug, Clone)]
pub struct Block<T: Config> {
    block_ref: BlockRef<HashFor<T>>,
    block_header: T::Header,
    client: OnlineClient<T>,
}

impl<T: Config> Block<T> {
    /// The block hash
    pub fn hash(&self) -> HashFor<T> { unreachable!() 

}

    /// The block number.
    pub fn number(&self) -> u64 { unreachable!() 

}

    /// The block header.
    pub fn header(&self) -> &T::Header { unreachable!() 

}

    /// Instantiate a client at this block.
    pub async fn at(
        &self,
    ) -> Result<ClientAtBlock<T, OnlineClientAtBlockImpl<T>>, OnlineClientAtBlockError> { unreachable!() 

}
}
