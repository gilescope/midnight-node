use crate::misc::{EncodeFlags, FixupKind, InstBuf, InstructionT, Label};
use alloc::vec::Vec;

#[derive(Copy, Clone)]
struct Fixup {
    target_label: Label,
    instruction_offset: usize,
    instruction_length: u8,
    kind: FixupKind,
}

pub struct Assembler {
    origin: u64,
    code: Vec<u8>,
    labels: Vec<isize>,
    fixups: Vec<Fixup>,
    guaranteed_capacity: usize,
}

#[allow(clippy::derivable_impls)]
impl Default for Assembler {
    fn default() -> Self { unreachable!() 

}
}

#[repr(transparent)]
pub struct AssembledCode<'a>(&'a mut Assembler);

impl<'a> core::ops::Deref for AssembledCode<'a> {
    type Target = [u8];

    #[inline]
    fn deref(&self) -> &Self::Target { unreachable!() 

}
}

impl<'a> From<AssembledCode<'a>> for Vec<u8> {
    fn from(code: AssembledCode<'a>) -> Vec<u8> { unreachable!() 

}
}

impl<'a> Drop for AssembledCode<'a> {
    fn drop(&mut self) { unreachable!() 

}
}

/// # Safety
///
/// `VALUE` must be non-zero, and `Self::Next::VALUE` must be `VALUE - 1` if `Self::Next` is `NonZero`.
pub unsafe trait NonZero {
    const VALUE: usize;
    type Next;
}

pub struct U0;

macro_rules! impl_non_zero {
    ($(($name:ident = $value:expr, $next:ident))*) => {
        $(
            pub struct $name;

            const _: () = {
                assert!($value != 0);
            };

            /// SAFETY: `VALUE` is non-zero.
            unsafe impl NonZero for $name {
                const VALUE: usize = $value;
                type Next = $next;
            }
        )*
    }
}

impl_non_zero! {
    (U1 = 1, U0)
    (U2 = 2, U1)
    (U3 = 3, U2)
    (U4 = 4, U3)
    (U5 = 5, U4)
    (U6 = 6, U5)
}

#[repr(transparent)]
pub struct ReservedAssembler<'a, R>(&'a mut Assembler, core::marker::PhantomData<R>);

impl<'a> ReservedAssembler<'a, U0> {
    #[allow(clippy::unused_self)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn assert_reserved_exactly_as_needed(self) {}
}

impl<'a, R> ReservedAssembler<'a, R> {
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn push<T>(self, instruction: T) -> ReservedAssembler<'a, R::Next>
    where
        R: NonZero,
        T: InstructionT,
    { unreachable!() 






}

    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn push_if<T>(self, condition: bool, instruction: T) -> ReservedAssembler<'a, R::Next>
    where
        R: NonZero,
        T: InstructionT,
    { unreachable!() 








}

    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn push_none(self) -> ReservedAssembler<'a, R::Next>
    where
        R: NonZero,
    { unreachable!() 

}

    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn get_label_origin_offset(&self, label: Label) -> Option<isize> { unreachable!() 

}

    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn len(&self) -> usize { unreachable!() 

}

    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn is_empty(&self) -> bool { unreachable!() 

}
}

impl Assembler {
    pub const fn new() -> Self {
        Assembler {
            origin: 0,
            code: Vec::new(),
            labels: Vec::new(),
            fixups: Vec::new(),
            guaranteed_capacity: 0,
        }
    }

    pub fn origin(&self) -> u64 { unreachable!() 

}

    pub fn set_origin(&mut self, origin: u64) { unreachable!() 

}

    pub fn current_address(&self) -> u64 { unreachable!() 

}

    pub fn forward_declare_label(&mut self) -> Label { unreachable!() 



}

    pub fn create_label(&mut self) -> Label { unreachable!() 






}

    pub fn define_label(&mut self, label: Label) -> &mut Self { unreachable!() 










}

    pub fn push_with_label<T>(&mut self, label: Label, instruction: T) -> &mut Self
    where
        T: InstructionT,
    { unreachable!() 


}

    #[inline]
    pub fn get_label_origin_offset(&self, label: Label) -> Option<isize> { unreachable!() 






}

    pub fn get_label_origin_offset_or_panic(&self, label: Label) -> isize { unreachable!() 


}

    pub fn set_label_origin_offset(&mut self, label: Label, offset: isize) { unreachable!() 

}

    #[inline(always)]
    fn add_fixup(&mut self, instruction_offset: usize, instruction_length: usize, target_label: Label, kind: FixupKind) {
        debug_assert!((target_label.raw() as usize) < self.labels.len());
        debug_assert!(
            (kind.offset() as usize) < instruction_length,
            "instruction is {} bytes long and yet its target fixup starts at {}",
            instruction_length,
            kind.offset()
        );
        debug_assert!((kind.length() as usize) < instruction_length);
        debug_assert!((kind.offset() as usize + kind.length() as usize) <= instruction_length);
        self.fixups.push(Fixup {
            target_label,
            instruction_offset,
            instruction_length: instruction_length as u8,
            kind,
        });
    }

    #[inline(always)]
    pub fn reserve<T>(&mut self) -> ReservedAssembler<T>
    where
        T: NonZero,
    {
        InstBuf::reserve(&mut self.code, T::VALUE);

        self.guaranteed_capacity = T::VALUE;
        ReservedAssembler(self, core::marker::PhantomData)
    }

    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn push<T>(&mut self, instruction: T) -> &mut Self
    where
        T: InstructionT,
    { unreachable!() 







}

    // SAFETY: The buffer *must* have space for at least one instruction.
    #[cfg_attr(not(debug_assertions), inline(always))]
    unsafe fn push_unchecked<T>(&mut self, instruction: T) -> &mut Self
    where
        T: InstructionT,
    { unreachable!() 




















}

    pub fn push_raw(&mut self, bytes: &[u8]) -> &mut Self { unreachable!() 




}

    pub fn finalize(&mut self) -> AssembledCode { unreachable!() 








































}

    pub fn is_empty(&self) -> bool { unreachable!() 

}

    pub fn len(&self) -> usize { unreachable!() 

}

    pub fn code_mut(&mut self) -> &mut [u8] { unreachable!() 

}

    pub fn truncate(&mut self, length: usize) { unreachable!() 








}

    pub fn spare_capacity(&self) -> usize { unreachable!() 

}

    pub fn resize(&mut self, size: usize, fill_with: u8) { unreachable!() 

}

    pub fn reserve_code(&mut self, length: usize) { unreachable!() 

}

    pub fn reserve_labels(&mut self, length: usize) { unreachable!() 

}

    pub fn reserve_fixups(&mut self, length: usize) { unreachable!() 

}

    pub fn clear(&mut self) { unreachable!() 




}
}
