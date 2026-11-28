use core::sync::atomic::AtomicUsize;

use alloc::{
	collections::{BTreeMap, BTreeSet},
	format,
	string::String,
	vec::Vec,
};
use codec::{Compact, Decode, Input};
use scale_decode::{
	ext::scale_type_resolver::{
		BitsOrderFormat, BitsStoreFormat, Primitive as RPrimitive, ResolvedTypeVisitor, Variant,
	},
	visitor::{decode_with_visitor, DecodeError},
	Field, Visitor,
};

use crate::{
	from_frame_metadata::TypeInformation,
	merkle_tree::TypeId,
	types::{Type, TypeDef, TypeRef},
	SignedExtrinsicData,
};

/// Decoding happens recursively and we need some upper bound to stop somewhere
/// to prevent a stack overflow.
const MAX_STACK_DEPTH: usize = 1000;

struct TypeResolver {
	raw_type_id_to_types: BTreeMap<u32, Vec<Type>>,
	stack_depth: AtomicUsize,
}

impl TypeResolver {
	fn new<'a>(types: impl Iterator<Item = &'a Type>) -> Self { unreachable!() 







}
}

impl scale_decode::TypeResolver for TypeResolver {
	type TypeId = TypeRef;

	type Error = String;

	fn resolve_type<'this, V: ResolvedTypeVisitor<'this, TypeId = TypeRef>>(
		&'this self,
		type_id: TypeRef,
		visitor: V,
	) -> Result<V::Value, Self::Error> { unreachable!() 






























































































}
}

#[derive(Clone, Default)]
struct CollectAccessedTypes {
	accessed_types: BTreeSet<TypeId>,
}

impl CollectAccessedTypes {
	/// Collect all the types that are reachable from `type_ref`.
	fn collect_all_types(&mut self, type_ref: &TypeRef, type_information: &TypeInformation) { unreachable!() 

























}
}

impl Visitor for CollectAccessedTypes {
	type TypeResolver = TypeResolver;
	type Value<'scale, 'resolver> = Self;
	type Error = DecodeError;

	fn visit_bool<'scale, 'resolver>(
		self,
		_value: bool,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_char<'scale, 'resolver>(
		self,
		_value: char,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_u8<'scale, 'resolver>(
		self,
		_value: u8,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_u16<'scale, 'resolver>(
		self,
		_value: u16,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_u32<'scale, 'resolver>(
		self,
		_value: u32,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_u64<'scale, 'resolver>(
		self,
		_value: u64,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_u128<'scale, 'resolver>(
		self,
		_value: u128,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_u256<'resolver>(
		self,
		_value: &[u8; 32],
		_type_id: TypeRef,
	) -> Result<Self::Value<'_, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_i8<'scale, 'resolver>(
		self,
		_value: i8,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_i16<'scale, 'resolver>(
		self,
		_value: i16,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_i32<'scale, 'resolver>(
		self,
		_value: i32,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_i64<'scale, 'resolver>(
		self,
		_value: i64,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_i128<'scale, 'resolver>(
		self,
		_value: i128,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_i256<'resolver>(
		self,
		_value: &[u8; 32],
		_type_id: TypeRef,
	) -> Result<Self::Value<'_, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_sequence<'scale, 'resolver>(
		mut self,
		value: &mut scale_decode::visitor::types::Sequence<'scale, 'resolver, Self::TypeResolver>,
		type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 









}

	fn visit_composite<'scale, 'resolver>(
		mut self,
		value: &mut scale_decode::visitor::types::Composite<'scale, 'resolver, Self::TypeResolver>,
		type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 















}

	fn visit_tuple<'scale, 'resolver>(
		mut self,
		value: &mut scale_decode::visitor::types::Tuple<'scale, 'resolver, Self::TypeResolver>,
		type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 









}

	fn visit_str<'scale, 'resolver>(
		self,
		_value: &mut scale_decode::visitor::types::Str<'scale>,
		_type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

	fn visit_variant<'scale, 'resolver>(
		mut self,
		value: &mut scale_decode::visitor::types::Variant<'scale, 'resolver, Self::TypeResolver>,
		type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 











}

	fn visit_array<'scale, 'resolver>(
		mut self,
		value: &mut scale_decode::visitor::types::Array<'scale, 'resolver, Self::TypeResolver>,
		type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 










}

	fn visit_bitsequence<'scale, 'resolver>(
		mut self,
		_value: &mut scale_decode::visitor::types::BitSequence<'scale>,
		type_id: TypeRef,
	) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 




}
}

pub fn decode_extrinsic_and_collect_type_ids<'a>(
	extrinsic: &mut &[u8],
	additional_signed: Option<&[u8]>,
	type_information: &TypeInformation,
	types: impl Iterator<Item = &'a Type>,
) -> Result<Vec<TypeId>, String> { unreachable!() 











































































}

pub fn decode_extrinsic_parts_and_collect_type_ids<'a>(
	call: &mut &[u8],
	signed_ext_data: Option<SignedExtrinsicData>,
	type_information: &TypeInformation,
	types: impl Iterator<Item = &'a Type>,
) -> Result<Vec<TypeId>, String> { unreachable!() 






















































}
