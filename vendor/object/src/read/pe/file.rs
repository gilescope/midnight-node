use alloc::vec::Vec;
use core::fmt::Debug;
use core::{mem, str};

use core::convert::TryInto;

use crate::endian::{LittleEndian as LE, U32};
use crate::pe;
use crate::pod::{self, Pod};
use crate::read::coff::{CoffCommon, CoffSymbol, CoffSymbolIterator, CoffSymbolTable, SymbolTable};
use crate::read::{
    self, Architecture, ByteString, Bytes, CodeView, ComdatKind, Error, Export, FileFlags, Import,
    NoDynamicRelocationIterator, Object, ObjectComdat, ObjectKind, ReadError, ReadRef, Result,
    SectionIndex, SubArchitecture, SymbolIndex,
};

use super::{
    DataDirectories, ExportTable, ImageThunkData, ImportTable, PeSection, PeSectionIterator,
    PeSegment, PeSegmentIterator, RichHeaderInfo, SectionTable,
};

/// A PE32 (32-bit) image file.
///
/// This is a file that starts with [`pe::ImageNtHeaders32`], and corresponds
/// to [`crate::FileKind::Pe32`].
pub type PeFile32<'data, R = &'data [u8]> = PeFile<'data, pe::ImageNtHeaders32, R>;
/// A PE32+ (64-bit) image file.
///
/// This is a file that starts with [`pe::ImageNtHeaders64`], and corresponds
/// to [`crate::FileKind::Pe64`].
pub type PeFile64<'data, R = &'data [u8]> = PeFile<'data, pe::ImageNtHeaders64, R>;

/// A PE image file.
///
/// Most functionality is provided by the [`Object`] trait implementation.
#[derive(Debug)]
pub struct PeFile<'data, Pe, R = &'data [u8]>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    pub(super) dos_header: &'data pe::ImageDosHeader,
    pub(super) nt_headers: &'data Pe,
    pub(super) data_directories: DataDirectories<'data>,
    pub(super) common: CoffCommon<'data, R>,
    pub(super) data: R,
}

impl<'data, Pe, R> PeFile<'data, Pe, R>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    /// Parse the raw PE file data.
    pub fn parse(data: R) -> Result<Self> { unreachable!() 




















}










}

impl<'data, Pe, R> read::private::Sealed for PeFile<'data, Pe, R>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
}

impl<'data, Pe, R> Object<'data> for PeFile<'data, Pe, R>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    type Segment<'file>
        = PeSegment<'data, 'file, Pe, R>
    where
        Self: 'file,
        'data: 'file;
    type SegmentIterator<'file>
        = PeSegmentIterator<'data, 'file, Pe, R>
    where
        Self: 'file,
        'data: 'file;
    type Section<'file>
        = PeSection<'data, 'file, Pe, R>
    where
        Self: 'file,
        'data: 'file;
    type SectionIterator<'file>
        = PeSectionIterator<'data, 'file, Pe, R>
    where
        Self: 'file,
        'data: 'file;
    type Comdat<'file>
        = PeComdat<'data, 'file, Pe, R>
    where
        Self: 'file,
        'data: 'file;
    type ComdatIterator<'file>
        = PeComdatIterator<'data, 'file, Pe, R>
    where
        Self: 'file,
        'data: 'file;
    type Symbol<'file>
        = CoffSymbol<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type SymbolIterator<'file>
        = CoffSymbolIterator<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type SymbolTable<'file>
        = CoffSymbolTable<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type DynamicRelocationIterator<'file>
        = NoDynamicRelocationIterator
    where
        Self: 'file,
        'data: 'file;

    fn architecture(&self) -> Architecture { unreachable!() 







}

    fn sub_architecture(&self) -> Option<SubArchitecture> { unreachable!() 




}

    #[inline]
    fn is_little_endian(&self) -> bool { unreachable!() 


}

    #[inline]
    fn is_64(&self) -> bool { unreachable!() 

}

    fn kind(&self) -> ObjectKind { unreachable!() 








}

    fn segments(&self) -> PeSegmentIterator<'data, '_, Pe, R> { unreachable!() 




}

    fn section_by_name_bytes<'file>(
        &'file self,
        section_name: &[u8],
    ) -> Option<PeSection<'data, 'file, Pe, R>> { unreachable!() 








}

    fn section_by_index(&self, index: SectionIndex) -> Result<PeSection<'data, '_, Pe, R>> { unreachable!() 






}

    fn sections(&self) -> PeSectionIterator<'data, '_, Pe, R> { unreachable!() 




}

    fn comdats(&self) -> PeComdatIterator<'data, '_, Pe, R> { unreachable!() 

}

    fn symbol_by_index(&self, index: SymbolIndex) -> Result<CoffSymbol<'data, '_, R>> { unreachable!() 






}

    fn symbols(&self) -> CoffSymbolIterator<'data, '_, R> { unreachable!() 

}

    fn symbol_table(&self) -> Option<CoffSymbolTable<'data, '_, R>> { unreachable!() 

}

    fn dynamic_symbols(&self) -> CoffSymbolIterator<'data, '_, R> { unreachable!() 

}

    fn dynamic_symbol_table(&self) -> Option<CoffSymbolTable<'data, '_, R>> { unreachable!() 

}

    fn dynamic_relocations(&self) -> Option<NoDynamicRelocationIterator> { unreachable!() 

}

    fn imports(&self) -> Result<Vec<Import<'data>>> { unreachable!() 






















}

    fn exports(&self) -> Result<Vec<Export<'data>>> { unreachable!() 














}

    fn pdb_info(&self) -> Result<Option<CodeView<'_>>> { unreachable!() 


















































}

    fn has_debug_symbols(&self) -> bool { unreachable!() 

}

    fn relative_address_base(&self) -> u64 { unreachable!() 

}

    fn entry(&self) -> u64 { unreachable!() 


}

    fn flags(&self) -> FileFlags { unreachable!() 



}
}

/// An iterator for the COMDAT section groups in a [`PeFile32`].
pub type PeComdatIterator32<'data, 'file, R = &'data [u8]> =
    PeComdatIterator<'data, 'file, pe::ImageNtHeaders32, R>;
/// An iterator for the COMDAT section groups in a [`PeFile64`].
pub type PeComdatIterator64<'data, 'file, R = &'data [u8]> =
    PeComdatIterator<'data, 'file, pe::ImageNtHeaders64, R>;

/// An iterator for the COMDAT section groups in a [`PeFile`].
///
/// This is a stub that doesn't implement any functionality.
#[derive(Debug)]
pub struct PeComdatIterator<'data, 'file, Pe, R = &'data [u8]>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    #[allow(unused)]
    file: &'file PeFile<'data, Pe, R>,
}

impl<'data, 'file, Pe, R> Iterator for PeComdatIterator<'data, 'file, Pe, R>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    type Item = PeComdat<'data, 'file, Pe, R>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> { unreachable!() 

}
}

/// A COMDAT section group in a [`PeFile32`].
pub type PeComdat32<'data, 'file, R = &'data [u8]> =
    PeComdat<'data, 'file, pe::ImageNtHeaders32, R>;
/// A COMDAT section group in a [`PeFile64`].
pub type PeComdat64<'data, 'file, R = &'data [u8]> =
    PeComdat<'data, 'file, pe::ImageNtHeaders64, R>;

/// A COMDAT section group in a [`PeFile`].
///
/// This is a stub that doesn't implement any functionality.
#[derive(Debug)]
pub struct PeComdat<'data, 'file, Pe, R = &'data [u8]>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    #[allow(unused)]
    file: &'file PeFile<'data, Pe, R>,
}

impl<'data, 'file, Pe, R> read::private::Sealed for PeComdat<'data, 'file, Pe, R>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
}


/// An iterator for the sections in a COMDAT section group in a [`PeFile32`].
pub type PeComdatSectionIterator32<'data, 'file, R = &'data [u8]> =
    PeComdatSectionIterator<'data, 'file, pe::ImageNtHeaders32, R>;
/// An iterator for the sections in a COMDAT section group in a [`PeFile64`].
pub type PeComdatSectionIterator64<'data, 'file, R = &'data [u8]> =
    PeComdatSectionIterator<'data, 'file, pe::ImageNtHeaders64, R>;

/// An iterator for the sections in a COMDAT section group in a [`PeFile`].
///
/// This is a stub that doesn't implement any functionality.
#[derive(Debug)]
pub struct PeComdatSectionIterator<'data, 'file, Pe, R = &'data [u8]>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    #[allow(unused)]
    file: &'file PeFile<'data, Pe, R>,
}

impl<'data, 'file, Pe, R> Iterator for PeComdatSectionIterator<'data, 'file, Pe, R>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    type Item = SectionIndex;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 

}
}

impl pe::ImageDosHeader {
    /// Read the DOS header.
    ///
    /// Also checks that the `e_magic` field in the header is valid.
    pub fn parse<'data, R: ReadRef<'data>>(data: R) -> read::Result<&'data Self> { unreachable!() 








}

    /// Return the file offset of the nt_headers.
    #[inline]
    pub fn nt_headers_offset(&self) -> u32 { unreachable!() 

}
}

/// Find the optional header and read its `magic` field.
///
/// It can be useful to know this magic value before trying to
/// fully parse the NT headers.
pub fn optional_header_magic<'data, R: ReadRef<'data>>(data: R) -> Result<u16> { unreachable!() 












}

/// A trait for generic access to [`pe::ImageNtHeaders32`] and [`pe::ImageNtHeaders64`].
#[allow(missing_docs)]
pub trait ImageNtHeaders: Debug + Pod {
    type ImageOptionalHeader: ImageOptionalHeader;
    type ImageThunkData: ImageThunkData;

    /// Return true if this type is a 64-bit header.
    ///
    /// This is a property of the type, not a value in the header data.
    fn is_type_64(&self) -> bool;

    /// Return true if the magic field in the optional header is valid.
    fn is_valid_optional_magic(&self) -> bool;

    /// Return the signature
    fn signature(&self) -> u32;

    /// Return the file header.
    fn file_header(&self) -> &pe::ImageFileHeader;

    /// Return the optional header.
    fn optional_header(&self) -> &Self::ImageOptionalHeader;

    // Provided methods.

    /// Read the NT headers, including the data directories.
    ///
    /// `data` must be for the entire file.
    ///
    /// `offset` must be headers offset, which can be obtained from [`pe::ImageDosHeader::nt_headers_offset`].
    /// It is updated to point after the optional header, which is where the section headers are located.
    ///
    /// Also checks that the `signature` and `magic` fields in the headers are valid.
    fn parse<'data, R: ReadRef<'data>>(
        data: R,
        offset: &mut u64,
    ) -> read::Result<(&'data Self, DataDirectories<'data>)> { unreachable!() 

























}

    /// Read the section table.
    ///
    /// `data` must be for the entire file.
    /// `offset` must be after the optional file header.
    #[inline]
    fn sections<'data, R: ReadRef<'data>>(
        &self,
        data: R,
        offset: u64,
    ) -> read::Result<SectionTable<'data>> { unreachable!() 

}

    /// Read the COFF symbol table and string table.
    ///
    /// `data` must be the entire file data.
    #[inline]
    fn symbols<'data, R: ReadRef<'data>>(&self, data: R) -> read::Result<SymbolTable<'data, R>> { unreachable!() 

}
}

/// A trait for generic access to [`pe::ImageOptionalHeader32`] and [`pe::ImageOptionalHeader64`].
#[allow(missing_docs)]
pub trait ImageOptionalHeader: Debug + Pod {
    // Standard fields.
    fn magic(&self) -> u16;
    fn major_linker_version(&self) -> u8;
    fn minor_linker_version(&self) -> u8;
    fn size_of_code(&self) -> u32;
    fn size_of_initialized_data(&self) -> u32;
    fn size_of_uninitialized_data(&self) -> u32;
    fn address_of_entry_point(&self) -> u32;
    fn base_of_code(&self) -> u32;
    fn base_of_data(&self) -> Option<u32>;

    // NT additional fields.
    fn image_base(&self) -> u64;
    fn section_alignment(&self) -> u32;
    fn file_alignment(&self) -> u32;
    fn major_operating_system_version(&self) -> u16;
    fn minor_operating_system_version(&self) -> u16;
    fn major_image_version(&self) -> u16;
    fn minor_image_version(&self) -> u16;
    fn major_subsystem_version(&self) -> u16;
    fn minor_subsystem_version(&self) -> u16;
    fn win32_version_value(&self) -> u32;
    fn size_of_image(&self) -> u32;
    fn size_of_headers(&self) -> u32;
    fn check_sum(&self) -> u32;
    fn subsystem(&self) -> u16;
    fn dll_characteristics(&self) -> u16;
    fn size_of_stack_reserve(&self) -> u64;
    fn size_of_stack_commit(&self) -> u64;
    fn size_of_heap_reserve(&self) -> u64;
    fn size_of_heap_commit(&self) -> u64;
    fn loader_flags(&self) -> u32;
    fn number_of_rva_and_sizes(&self) -> u32;
}

impl ImageNtHeaders for pe::ImageNtHeaders32 {
    type ImageOptionalHeader = pe::ImageOptionalHeader32;
    type ImageThunkData = pe::ImageThunkData32;

    #[inline]
    fn is_type_64(&self) -> bool { unreachable!() 

}

    #[inline]
    fn is_valid_optional_magic(&self) -> bool { unreachable!() 

}

    #[inline]
    fn signature(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn file_header(&self) -> &pe::ImageFileHeader { unreachable!() 

}

    #[inline]
    fn optional_header(&self) -> &Self::ImageOptionalHeader { unreachable!() 

}
}

impl ImageOptionalHeader for pe::ImageOptionalHeader32 {
    #[inline]
    fn magic(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn major_linker_version(&self) -> u8 { unreachable!() 

}

    #[inline]
    fn minor_linker_version(&self) -> u8 { unreachable!() 

}

    #[inline]
    fn size_of_code(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn size_of_initialized_data(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn size_of_uninitialized_data(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn address_of_entry_point(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn base_of_code(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn base_of_data(&self) -> Option<u32> { unreachable!() 

}

    #[inline]
    fn image_base(&self) -> u64 { unreachable!() 

}

    #[inline]
    fn section_alignment(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn file_alignment(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn major_operating_system_version(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn minor_operating_system_version(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn major_image_version(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn minor_image_version(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn major_subsystem_version(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn minor_subsystem_version(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn win32_version_value(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn size_of_image(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn size_of_headers(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn check_sum(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn subsystem(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn dll_characteristics(&self) -> u16 { unreachable!() 

}

    #[inline]
    fn size_of_stack_reserve(&self) -> u64 { unreachable!() 

}

    #[inline]
    fn size_of_stack_commit(&self) -> u64 { unreachable!() 

}

    #[inline]
    fn size_of_heap_reserve(&self) -> u64 { unreachable!() 

}

    #[inline]
    fn size_of_heap_commit(&self) -> u64 { unreachable!() 

}

    #[inline]
    fn loader_flags(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn number_of_rva_and_sizes(&self) -> u32 { unreachable!() 

}
}

impl ImageNtHeaders for pe::ImageNtHeaders64 {
    type ImageOptionalHeader = pe::ImageOptionalHeader64;
    type ImageThunkData = pe::ImageThunkData64;

    #[inline]
    fn is_type_64(&self) -> bool { unreachable!() 

}

    #[inline]
    fn is_valid_optional_magic(&self) -> bool { unreachable!() 

}

    #[inline]
    fn signature(&self) -> u32 { unreachable!() 

}

    #[inline]
    fn file_header(&self) -> &pe::ImageFileHeader { unreachable!() 

}

    #[inline]
    fn optional_header(&self) -> &Self::ImageOptionalHeader { unreachable!() 

}
}

