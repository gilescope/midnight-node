pub(crate) mod file;
pub(crate) mod string;

use std::error::Error;
use std::fmt::Debug;

use crate::{file::FileStoredFormat, Format};

/// Describes where the file is sourced
pub trait FileSource<T>: Debug + Clone
where
    T: Format + FileStoredFormat,
{
    fn resolve(
        &self,
        format_hint: Option<T>,
    ) -> Result<FileSourceResult, Box<dyn Error + Send + Sync>>;
}

pub struct FileSourceResult {
    pub(crate) uri: Option<String>,
    pub(crate) content: String,
    pub(crate) format: Box<dyn Format>,
}

impl FileSourceResult {
    pub fn uri(&self) -> &Option<String> { unreachable!() 

}

    pub fn content(&self) -> &str { unreachable!() 

}

    pub fn format(&self) -> &dyn Format { unreachable!() 

}
}
