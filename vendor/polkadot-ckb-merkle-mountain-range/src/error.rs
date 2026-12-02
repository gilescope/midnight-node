pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Error {
    AncestorRootNotPredecessor,
    GetRootOnEmpty,
    InconsistentStore,
    StoreError(crate::string::String),
    /// proof items is not enough to build a tree
    CorruptedProof,
    /// The leaves is an empty list, or beyond the mmr range
    GenProofForInvalidLeaves,
    /// The nodes are an empty list, or beyond the mmr range
    GenProofForInvalidNodes,

    /// The two nodes couldn't merge into one.
    MergeError(crate::string::String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 












}
}

cfg_if::cfg_if! {
    if #[cfg(feature = "std")] {
        impl ::std::error::Error for Error {}
    }
}
