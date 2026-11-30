use crate::error;

// At time of writing, the biggest TZif data file is a few KB. And the
// index block is tens of KB. So impose a limit that is a couple of orders
// of magnitude bigger, but still overall pretty small for... some systems.
// Anyway, I welcome improvements to this heuristic!
pub(crate) const ALLOC_LIMIT: usize = 10 * 1 << 20;

#[derive(Clone, Debug)]
pub(crate) enum Error {
    AllocRequestOverLimit,
    AllocFailed,
    AllocOverflow,
    ExpectedFirstSixBytes,
    ExpectedIanaName,
    ExpectedLastByte,
    #[cfg(test)]
    ExpectedMoreData,
    ExpectedVersion,
    FailedReadData,
    FailedReadHeader,
    FailedReadIndex,
    #[cfg(all(feature = "std", all(not(unix), not(windows))))]
    FailedSeek,
    InvalidIndexDataOffsets,
    InvalidLengthIndexBlock,
    #[cfg(all(feature = "std", windows))]
    InvalidOffsetOverflowFile,
    #[cfg(test)]
    InvalidOffsetOverflowSlice,
    #[cfg(test)]
    InvalidOffsetTooBig,
}

impl From<Error> for error::Error {
    #[cold]
    #[inline(never)]
    fn from(err: Error) -> error::Error { unreachable!() 

}
}

impl error::IntoError for Error {
    fn into_error(self) -> error::Error { unreachable!() 

}
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 



































































}
}
