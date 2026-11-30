use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::{self, Debug};
use core::{mem, slice};

use crate::endian::{Endian, Endianness, U16, U32, U64};
use crate::macho;
use crate::read::{Architecture, Error, File, ReadError, ReadRef, Result};

/// A parsed representation of the dyld shared cache.
#[derive(Debug)]
pub struct DyldCache<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    endian: E,
    data: R,
    /// The first entry is the main cache file, and the rest are subcaches.
    files: Vec<DyldFile<'data, E, R>>,
    images: &'data [macho::DyldCacheImageInfo<E>],
    arch: Architecture,
}

/// A slice of structs describing each subcache.
///
/// The struct gained an additional field (the file suffix) in dyld-1042.1 (macOS 13 / iOS 16),
/// so this is an enum of the two possible slice types.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum DyldSubCacheSlice<'data, E: Endian> {
    /// V1, used between dyld-940 and dyld-1042.1.
    V1(&'data [macho::DyldSubCacheEntryV1<E>]),
    /// V2, used since dyld-1042.1.
    V2(&'data [macho::DyldSubCacheEntryV2<E>]),
}

// This is the offset of the end of the images_count field.
const MIN_HEADER_SIZE_SUBCACHES_V1: u32 = 0x1c8;

// This is the offset of the end of the cache_sub_type field.
const MIN_HEADER_SIZE_SUBCACHES_V2: u32 = 0x1d0;

impl<'data, E, R> DyldCache<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    /// Return the suffixes of the subcache files given the data of the main cache file.
    ///
    /// Each of these should be appended to the path of the main cache file.
    pub fn subcache_suffixes(data: R) -> Result<Vec<String>> { unreachable!() 



























}

    /// Parse the raw dyld shared cache data.
    ///
    /// For shared caches from macOS 12 / iOS 15 and above, the subcache files need to be
    /// supplied as well, in the correct order. Use [`Self::subcache_suffixes`] to obtain
    /// the suffixes for the path of the files.
    pub fn parse(data: R, subcache_data: &[R]) -> Result<Self> { unreachable!() 


































































}

    /// Get the architecture type of the file.
    pub fn architecture(&self) -> Architecture { unreachable!() 

}

    /// Get the endianness of the file.
    #[inline]
    pub fn endianness(&self) -> Endianness { unreachable!() 





}

    /// Get the data of the main cache file.
    #[inline]
    pub fn data(&self) -> R { unreachable!() 

}

    /// Return true if the file is little endian, false if it is big endian.
    pub fn is_little_endian(&self) -> bool { unreachable!() 

}

    /// Iterate over the images in this cache.
    pub fn images<'cache>(&'cache self) -> DyldCacheImageIterator<'data, 'cache, E, R> { unreachable!() 




}

    /// Return all the mappings in this cache.
    pub fn mappings<'cache>(
        &'cache self,
    ) -> impl Iterator<Item = DyldCacheMapping<'data, E, R>> + 'cache {
        let endian = self.endian;
        self.files
            .iter()
            .flat_map(move |file| file.mappings(endian))
    }

    /// Find the address in a mapping and return the cache or subcache data it was found in,
    /// together with the translated file offset.
    pub fn data_and_offset_for_address(&self, address: u64) -> Option<(R, u64)> { unreachable!() 






}
}

/// The data for one file in the cache.
#[derive(Debug)]
struct DyldFile<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    data: R,
    mappings: DyldCacheMappingSlice<'data, E>,
}

impl<'data, E, R> DyldFile<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    /// Return an iterator for the mappings.
    fn mappings(&self, endian: E) -> DyldCacheMappingIterator<'data, E, R> { unreachable!() 









}

    /// Find the file offset an address in the mappings.
    fn address_to_file_offset(&self, endian: E, address: u64) -> Option<u64> { unreachable!() 








}
}

/// An iterator over all the images (dylibs) in the dyld shared cache.
#[derive(Debug)]
pub struct DyldCacheImageIterator<'data, 'cache, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    cache: &'cache DyldCache<'data, E, R>,
    iter: slice::Iter<'data, macho::DyldCacheImageInfo<E>>,
}

impl<'data, 'cache, E, R> Iterator for DyldCacheImageIterator<'data, 'cache, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    type Item = DyldCacheImage<'data, 'cache, E, R>;

    fn next(&mut self) -> Option<DyldCacheImage<'data, 'cache, E, R>> { unreachable!() 





}
}

/// One image (dylib) from inside the dyld shared cache.
#[derive(Debug)]
pub struct DyldCacheImage<'data, 'cache, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    pub(crate) cache: &'cache DyldCache<'data, E, R>,
    image_info: &'data macho::DyldCacheImageInfo<E>,
}

impl<'data, 'cache, E, R> DyldCacheImage<'data, 'cache, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    /// Return the raw data structure for this image.
    pub fn info(&self) -> &'data macho::DyldCacheImageInfo<E> { unreachable!() 

}

    /// The file system path of this image.
    pub fn path(&self) -> Result<&'data str> { unreachable!() 




}

    /// The subcache data which contains the Mach-O header for this image,
    /// together with the file offset at which this image starts.
    pub fn image_data_and_offset(&self) -> Result<(R, u64)> { unreachable!() 




}

    /// Parse this image into an Object.
    pub fn parse_object(&self) -> Result<File<'data, R>> { unreachable!() 

}
}

/// The array of mappings for a single dyld cache file.
///
/// The mappings gained slide info in dyld-832.7 (macOS 11)
/// so this is an enum of the two possible slice types.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum DyldCacheMappingSlice<'data, E: Endian = Endianness> {
    /// V1, used before dyld-832.7.
    V1(&'data [macho::DyldCacheMappingInfo<E>]),
    /// V2, used since dyld-832.7.
    V2(&'data [macho::DyldCacheMappingAndSlideInfo<E>]),
}

// This is the offset of the end of the mapping_with_slide_count field.
const MIN_HEADER_SIZE_MAPPINGS_V2: u32 = 0x140;

/// An iterator over all the mappings for one subcache in a dyld shared cache.
#[derive(Debug)]
pub struct DyldCacheMappingIterator<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    endian: E,
    data: R,
    iter: DyldCacheMappingVersionIterator<'data, E>,
}

#[derive(Debug)]
enum DyldCacheMappingVersionIterator<'data, E = Endianness>
where
    E: Endian,
{
    V1(slice::Iter<'data, macho::DyldCacheMappingInfo<E>>),
    V2(slice::Iter<'data, macho::DyldCacheMappingAndSlideInfo<E>>),
}

impl<'data, E, R> Iterator for DyldCacheMappingIterator<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    type Item = DyldCacheMapping<'data, E, R>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 









}
}

/// Information about a mapping.
#[derive(Clone, Copy)]
pub struct DyldCacheMapping<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    endian: E,
    data: R,
    info: DyldCacheMappingVersion<'data, E>,
}

#[derive(Clone, Copy)]
enum DyldCacheMappingVersion<'data, E = Endianness>
where
    E: Endian,
{
    V1(&'data macho::DyldCacheMappingInfo<E>),
    V2(&'data macho::DyldCacheMappingAndSlideInfo<E>),
}

impl<'data, E, R> Debug for DyldCacheMapping<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 







}
}

impl<'data, E, R> DyldCacheMapping<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    /// The mapping address
    pub fn address(&self) -> u64 { unreachable!() 




}

    /// The mapping size
    pub fn size(&self) -> u64 { unreachable!() 




}

    /// The mapping file offset
    pub fn file_offset(&self) -> u64 { unreachable!() 




}

    /// The mapping maximum protection
    pub fn max_prot(&self) -> u32 { unreachable!() 




}

    /// The mapping initial protection
    pub fn init_prot(&self) -> u32 { unreachable!() 




}

    /// The mapping data
    pub fn data(&self) -> Result<&'data [u8]> { unreachable!() 



}

    /// Relocations for the mapping
    pub fn relocations(&self) -> Result<DyldCacheRelocationIterator<'data, E, R>> { unreachable!() 



























































}
}

/// The slide info for a dyld cache mapping, including variable length arrays.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
#[allow(missing_docs)]
pub enum DyldCacheSlideInfo<'data, E: Endian> {
    None,
    V2 {
        slide: &'data macho::DyldCacheSlideInfo2<E>,
        page_starts: &'data [U16<E>],
        page_extras: &'data [U16<E>],
    },
    V3 {
        slide: &'data macho::DyldCacheSlideInfo3<E>,
        page_starts: &'data [U16<E>],
    },
    V5 {
        slide: &'data macho::DyldCacheSlideInfo5<E>,
        page_starts: &'data [U16<E>],
    },
}

/// An iterator over relocations in a mapping
#[derive(Debug)]
pub struct DyldCacheRelocationIterator<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    version: DyldCacheRelocationIteratorVersion<'data, E, R>,
}

impl<'data, E, R> Iterator for DyldCacheRelocationIterator<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    type Item = Result<DyldRelocation>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 







}
}

#[derive(Debug)]
enum DyldCacheRelocationIteratorVersion<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    None,
    V2(DyldCacheRelocationIteratorV2<'data, E, R>),
    V3(DyldCacheRelocationIteratorV3<'data, E, R>),
    V5(DyldCacheRelocationIteratorV5<'data, E, R>),
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum RelocationStateV2 {
    Start,
    Extra,
    Page,
    PageExtra,
}

#[derive(Debug)]
struct DyldCacheRelocationIteratorV2<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    data: R,
    endian: E,
    mapping_file_offset: u64,
    page_size: u64,
    delta_mask: u64,
    delta_shift: u32,
    value_add: u64,
    page_starts: &'data [U16<E>],
    page_extras: &'data [U16<E>],

    state: RelocationStateV2,
    /// The next index within page_starts.
    start_index: usize,
    /// The next index within page_extras.
    extra_index: usize,
    /// The current page offset within the mapping.
    page_offset: u64,
    /// The offset of the next linked list entry within the page.
    offset: u64,
}

impl<'data, E, R> DyldCacheRelocationIteratorV2<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    fn next(&mut self) -> Result<Option<DyldRelocation>> { unreachable!() 


































































}
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum RelocationStateV3 {
    Start,
    Page,
}

#[derive(Debug)]
struct DyldCacheRelocationIteratorV3<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    data: R,
    endian: E,
    mapping_file_offset: u64,
    auth_value_add: u64,
    page_size: u64,
    page_starts: &'data [U16<E>],

    state: RelocationStateV3,
    /// Index of the page within the mapping.
    start_index: usize,
    /// The current offset within the mapping.
    offset: u64,
}

impl<'data, E, R> DyldCacheRelocationIteratorV3<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    fn next(&mut self) -> Result<Option<DyldRelocation>> { unreachable!() 






























































}
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum RelocationStateV5 {
    Start,
    Page,
}

#[derive(Debug)]
struct DyldCacheRelocationIteratorV5<'data, E = Endianness, R = &'data [u8]>
where
    E: Endian,
    R: ReadRef<'data>,
{
    data: R,
    endian: E,
    mapping_file_offset: u64,
    page_size: u64,
    value_add: u64,
    page_starts: &'data [U16<E>],

    state: RelocationStateV5,
    /// The next index within page_starts.
    start_index: usize,
    /// The current offset within the mapping.
    offset: u64,
}

impl<'data, E, R> DyldCacheRelocationIteratorV5<'data, E, R>
where
    E: Endian,
    R: ReadRef<'data>,
{
    fn next(&mut self) -> Result<Option<DyldRelocation>> { unreachable!() 

























































}
}

/// A cache mapping relocation.
pub struct DyldRelocation {
    /// The offset of the relocation within the mapping.
    ///
    /// This can be added to either the mapping file offset or the
    /// mapping address.
    pub offset: u64,
    /// The value to be relocated.
    pub value: u64,
    /// The pointer authentication data, if present.
    pub auth: Option<DyldRelocationAuth>,
}

impl Debug for DyldRelocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 





}
}

/// Pointer authentication data.
///
/// This is used for signing pointers for the arm64e ABI.
pub struct DyldRelocationAuth {
    /// The key used to generate the signed value.
    pub key: macho::PtrauthKey,
    /// The integer diversity value.
    pub diversity: u16,
    /// Whether the address should be blended with the diversity value.
    pub addr_div: bool,
}

impl Debug for DyldRelocationAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 





}
}

impl<E: Endian> macho::DyldCacheHeader<E> {
    /// Read the dyld cache header.
    pub fn parse<'data, R: ReadRef<'data>>(data: R) -> Result<&'data Self> { unreachable!() 


}

    /// Returns (arch, endian) based on the magic string.
    pub fn parse_magic(&self) -> Result<(Architecture, E)> { unreachable!() 

















}

    /// Return the mapping information table.
    pub fn mappings<'data, R: ReadRef<'data>>(
        &self,
        endian: E,
        data: R,
    ) -> Result<DyldCacheMappingSlice<'data, E>> { unreachable!() 


















}

    /// Return the information about subcaches, if present.
    ///
    /// Returns `None` for dyld caches produced before dyld-940 (macOS 12).
    pub fn subcaches<'data, R: ReadRef<'data>>(
        &self,
        endian: E,
        data: R,
    ) -> Result<Option<DyldSubCacheSlice<'data, E>>> { unreachable!() 




















}

    /// Return the UUID for the .symbols subcache, if present.
    pub fn symbols_subcache_uuid(&self, endian: E) -> Option<[u8; 16]> { unreachable!() 







}

    /// Return the image information table.
    pub fn images<'data, R: ReadRef<'data>>(
        &self,
        endian: E,
        data: R,
    ) -> Result<&'data [macho::DyldCacheImageInfo<E>]> { unreachable!() 













}
}

impl<E: Endian> macho::DyldCacheImageInfo<E> {
    /// The file system path of this image.
    ///
    /// `data` should be the main cache file, not the subcache containing the image.
    pub fn path<'data, R: ReadRef<'data>>(&self, endian: E, data: R) -> Result<&'data [u8]> { unreachable!() 




}
}

impl<E: Endian> macho::DyldCacheMappingAndSlideInfo<E> {
    /// Return the (optional) array of slide information structs
    pub fn slide<'data, R: ReadRef<'data>>(
        &self,
        endian: E,
        data: R,
    ) -> Result<DyldCacheSlideInfo<'data, E>> { unreachable!() 







































































}
}
