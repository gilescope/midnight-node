use crate::endian::BigEndian;
use crate::macho;
use crate::pod::Pod;
use crate::read::{Architecture, Error, ReadError, ReadRef, Result};

pub use macho::{FatArch32, FatArch64, FatHeader};

/// A 32-bit Mach-O universal binary.
///
/// This is a file that starts with [`macho::FatHeader`], and corresponds
/// to [`crate::FileKind::MachOFat32`].
pub type MachOFatFile32<'data> = MachOFatFile<'data, macho::FatArch32>;

/// A 64-bit Mach-O universal binary.
///
/// This is a file that starts with [`macho::FatHeader`], and corresponds
/// to [`crate::FileKind::MachOFat64`].
pub type MachOFatFile64<'data> = MachOFatFile<'data, macho::FatArch64>;

/// A Mach-O universal binary.
///
/// This is a file that starts with [`macho::FatHeader`], and corresponds
/// to [`crate::FileKind::MachOFat32`] or [`crate::FileKind::MachOFat64`].
#[derive(Debug, Clone)]
pub struct MachOFatFile<'data, Fat: FatArch> {
    header: &'data macho::FatHeader,
    arches: &'data [Fat],
}

impl<'data, Fat: FatArch> MachOFatFile<'data, Fat> {
    /// Attempt to parse the fat header and fat arches.
    pub fn parse<R: ReadRef<'data>>(data: R) -> Result<Self> { unreachable!() 











}

    /// Return the fat header
    pub fn header(&self) -> &'data macho::FatHeader { unreachable!() 

}

    /// Return the array of fat arches.
    pub fn arches(&self) -> &'data [Fat] { unreachable!() 

}
}

/// A trait for generic access to [`macho::FatArch32`] and [`macho::FatArch64`].
#[allow(missing_docs)]
pub trait FatArch: Pod {
    type Word: Into<u64>;
    const MAGIC: u32;

    fn cputype(&self) -> u32;
    fn cpusubtype(&self) -> u32;
    fn offset(&self) -> Self::Word;
    fn size(&self) -> Self::Word;
    fn align(&self) -> u32;

    fn architecture(&self) -> Architecture { unreachable!() 










}

    fn file_range(&self) -> (u64, u64) { unreachable!() 

}

    fn data<'data, R: ReadRef<'data>>(&self, file: R) -> Result<&'data [u8]> { unreachable!() 


}
}

impl FatArch for FatArch32 {
    type Word = u32;
    const MAGIC: u32 = macho::FAT_MAGIC;

    fn cputype(&self) -> u32 { unreachable!() 

}

    fn cpusubtype(&self) -> u32 { unreachable!() 

}

    fn offset(&self) -> Self::Word { unreachable!() 

}

    fn size(&self) -> Self::Word { unreachable!() 

}

    fn align(&self) -> u32 { unreachable!() 

}
}

impl FatArch for FatArch64 {
    type Word = u64;
    const MAGIC: u32 = macho::FAT_MAGIC_64;

    fn cputype(&self) -> u32 { unreachable!() 

}

    fn cpusubtype(&self) -> u32 { unreachable!() 

}

    fn offset(&self) -> Self::Word { unreachable!() 

}

    fn size(&self) -> Self::Word { unreachable!() 

}

    fn align(&self) -> u32 { unreachable!() 

}
}
