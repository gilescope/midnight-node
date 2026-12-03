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
    pub fn parse(data: R) -> Result<Self> {
        let dos_header = pe::ImageDosHeader::parse(data)?;
        let mut offset = dos_header.nt_headers_offset().into();
        let (nt_headers, data_directories) = Pe::parse(data, &mut offset)?;
        let sections = nt_headers.sections(data, offset)?;
        let coff_symbols = nt_headers.symbols(data);
        let image_base = nt_headers.optional_header().image_base();

        Ok(PeFile {
            dos_header,
            nt_headers,
            data_directories,
            common: CoffCommon {
                sections,
                // The PE file format deprecates the COFF symbol table (https://docs.microsoft.com/en-us/windows/win32/debug/pe-format#coff-file-header-object-and-image)
                // We do not want to prevent parsing the rest of the PE file for a corrupt COFF header, but rather return an empty symbol table
                symbols: coff_symbols.unwrap_or_default(),
                image_base,
            },
            data,
        })
    }

    /// Returns this binary data.
    pub fn data(&self) -> R { unreachable!() 

}

    /// Return the DOS header of this file.
    pub fn dos_header(&self) -> &'data pe::ImageDosHeader { unreachable!() 

}

    /// Return the NT Headers of this file.
    pub fn nt_headers(&self) -> &'data Pe { unreachable!() 

}

    /// Returns information about the rich header of this file (if any).
    pub fn rich_header_info(&self) -> Option<RichHeaderInfo<'_>> { unreachable!() 

}

    /// Returns the section table of this binary.
    pub fn section_table(&self) -> SectionTable<'data> { unreachable!() 

}

    /// Returns the data directories of this file.
    pub fn data_directories(&self) -> DataDirectories<'data> { unreachable!() 

}

    /// Returns the data directory at the given index.
    pub fn data_directory(&self, id: usize) -> Option<&'data pe::ImageDataDirectory> { unreachable!() 

}

    /// Returns the export table of this file.
    ///
    /// The export table is located using the data directory.
    pub fn export_table(&self) -> Result<Option<ExportTable<'data>>> { unreachable!() 


}

    /// Returns the import table of this file.
    ///
    /// The import table is located using the data directory.
    pub fn import_table(&self) -> Result<Option<ImportTable<'data>>> { unreachable!() 


}

    pub(super) fn section_alignment(&self) -> u64 { unreachable!() 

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

    fn sections(&self) -> PeSectionIterator<'data, '_, Pe, R> {
        PeSectionIterator {
            file: self,
            iter: self.common.sections.iter().enumerate(),
        }
    }

    fn comdats(&self) -> PeComdatIterator<'data, '_, Pe, R> { unreachable!() 

}

    fn symbol_by_index(&self, index: SymbolIndex) -> Result<CoffSymbol<'data, '_, R>> { unreachable!() 






}

    fn symbols(&self) -> CoffSymbolIterator<'data, '_, R> {
        CoffSymbolIterator::new(&self.common)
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

impl<'data, 'file, Pe, R> ObjectComdat<'data> for PeComdat<'data, 'file, Pe, R>
where
    Pe: ImageNtHeaders,
    R: ReadRef<'data>,
{
    type SectionIterator = PeComdatSectionIterator<'data, 'file, Pe, R>;

    #[inline]
    fn kind(&self) -> ComdatKind { unreachable!() 

}

    #[inline]
    fn symbol(&self) -> SymbolIndex { unreachable!() 

}

    #[inline]
    fn name_bytes(&self) -> Result<&'data [u8]> { unreachable!() 

}

    #[inline]
    fn name(&self) -> Result<&'data str> { unreachable!() 

}

    #[inline]
    fn sections(&self) -> Self::SectionIterator { unreachable!() 

}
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
    pub fn parse<'data, R: ReadRef<'data>>(data: R) -> read::Result<&'data Self> {
        // DOS header comes first.
        let dos_header = data
            .read_at::<pe::ImageDosHeader>(0)
            .read_error("Invalid DOS header size or alignment")?;
        if dos_header.e_magic.get(LE) != pe::IMAGE_DOS_SIGNATURE {
            return Err(Error("Invalid DOS magic"));
        }
        Ok(dos_header)
    }

    /// Return the file offset of the nt_headers.
    #[inline]
    pub fn nt_headers_offset(&self) -> u32 {
        self.e_lfanew.get(LE)
    }
}

/// Find the optional header and read its `magic` field.
///
/// It can be useful to know this magic value before trying to
/// fully parse the NT headers.
pub fn optional_header_magic<'data, R: ReadRef<'data>>(data: R) -> Result<u16> {
    let dos_header = pe::ImageDosHeader::parse(data)?;
    // NT headers are at an offset specified in the DOS header.
    let offset = dos_header.nt_headers_offset().into();
    // It doesn't matter which NT header type is used for the purpose
    // of reading the optional header magic.
    let nt_headers = data
        .read_at::<pe::ImageNtHeaders32>(offset)
        .read_error("Invalid NT headers offset, size, or alignment")?;
    if nt_headers.signature() != pe::IMAGE_NT_SIGNATURE {
        return Err(Error("Invalid PE magic"));
    }
    Ok(nt_headers.optional_header().magic())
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
    ) -> read::Result<(&'data Self, DataDirectories<'data>)> {
        // Note that this does not include the data directories in the optional header.
        let nt_headers = data
            .read::<Self>(offset)
            .read_error("Invalid PE headers offset or size")?;
        if nt_headers.signature() != pe::IMAGE_NT_SIGNATURE {
            return Err(Error("Invalid PE magic"));
        }
        if !nt_headers.is_valid_optional_magic() {
            return Err(Error("Invalid PE optional header magic"));
        }

        // Read the rest of the optional header, and then read the data directories from that.
        let optional_data_size =
            u64::from(nt_headers.file_header().size_of_optional_header.get(LE))
                .checked_sub(mem::size_of::<Self::ImageOptionalHeader>() as u64)
                .read_error("PE optional header size is too small")?;
        let optional_data = data
            .read_bytes(offset, optional_data_size)
            .read_error("Invalid PE optional header size")?;
        let data_directories = DataDirectories::parse(
            optional_data,
            nt_headers.optional_header().number_of_rva_and_sizes(),
        )?;

        Ok((nt_headers, data_directories))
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
    ) -> read::Result<SectionTable<'data>> {
        SectionTable::parse(self.file_header(), data, offset)
    }

    /// Read the COFF symbol table and string table.
    ///
    /// `data` must be the entire file data.
    #[inline]
    fn symbols<'data, R: ReadRef<'data>>(&self, data: R) -> read::Result<SymbolTable<'data, R>> {
        SymbolTable::parse(self.file_header(), data)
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
    fn is_valid_optional_magic(&self) -> bool {
        self.optional_header.magic.get(LE) == pe::IMAGE_NT_OPTIONAL_HDR32_MAGIC
    }

    #[inline]
    fn signature(&self) -> u32 {
        self.signature.get(LE)
    }

    #[inline]
    fn file_header(&self) -> &pe::ImageFileHeader {
        &self.file_header
    }

    #[inline]
    fn optional_header(&self) -> &Self::ImageOptionalHeader {
        &self.optional_header
    }
}

impl ImageOptionalHeader for pe::ImageOptionalHeader32 {
    #[inline]
    fn magic(&self) -> u16 {
        self.magic.get(LE)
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
    fn image_base(&self) -> u64 {
        self.image_base.get(LE).into()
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
    fn number_of_rva_and_sizes(&self) -> u32 {
        self.number_of_rva_and_sizes.get(LE)
    }
}

impl ImageNtHeaders for pe::ImageNtHeaders64 {
    type ImageOptionalHeader = pe::ImageOptionalHeader64;
    type ImageThunkData = pe::ImageThunkData64;

    #[inline]
    fn is_type_64(&self) -> bool { unreachable!() 

}

    #[inline]
    fn is_valid_optional_magic(&self) -> bool {
        self.optional_header.magic.get(LE) == pe::IMAGE_NT_OPTIONAL_HDR64_MAGIC
    }

    #[inline]
    fn signature(&self) -> u32 {
        self.signature.get(LE)
    }

    #[inline]
    fn file_header(&self) -> &pe::ImageFileHeader {
        &self.file_header
    }

    #[inline]
    fn optional_header(&self) -> &Self::ImageOptionalHeader {
        &self.optional_header
    }
}

impl ImageOptionalHeader for pe::ImageOptionalHeader64 {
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
    fn image_base(&self) -> u64 {
        self.image_base.get(LE)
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
    fn number_of_rva_and_sizes(&self) -> u32 {
        self.number_of_rva_and_sizes.get(LE)
    }
}
