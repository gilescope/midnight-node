// Copyright (C) 2022-2024 Parity Technologies (UK) Ltd. (admin@parity.io)
// This file is a part of the scale-value crate.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//         http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use crate::prelude::*;

use super::error::TraceDecodingError;
use super::path::Path;
use crate::{Composite, Primitive, Value, ValueDef, Variant};
use core::marker::PhantomData;
use scale_decode::visitor::TypeIdFor;
use scale_type_resolver::TypeResolver;

// Don't alloc more than 100M entries; error instead if we try to exceed this.
// Helps to catch issues with bad data which leads panics instead of helpful errors.
const MAX_CAPACITY: usize = 100_000_000;

/// A visitor that will attempt to decode some bytes into a [`crate::Value`],
/// returning a detailed error of where the decoding fails if it does.
pub struct TraceDecodingVisitor<Resolver> {
    path: Path,
    marker: PhantomData<Resolver>,
}

impl<Resolver> TraceDecodingVisitor<Resolver> {
    fn at_path(&self, path: Path) -> Self { unreachable!() 

}
    fn at_idx(&self, idx: usize) -> Self { unreachable!() 

}
    fn at_field(&self, field: String) -> Self { unreachable!() 

}
}

impl<Resolver> Default for TraceDecodingVisitor<Resolver> {
    fn default() -> Self { unreachable!() 

}
}

impl<Resolver> TraceDecodingVisitor<Resolver> {
    /// Construct a new [`TraceDecodingVisitor`].
    pub fn new() -> Self { unreachable!() 

}
}

macro_rules! to_unnamed_composite {
    ($self:ident, $value:ident) => {{
        let mut f = move || {
            let mut idx = 0;

            if $value.remaining() > MAX_CAPACITY {
                let err: codec::Error = "TraceDecodingVisitor is trying to create a Vec with a capacity greater than 100M entries".into();
                let err: TraceDecodingError<_> = err.into();
                return Err(err);
            }

            let mut vals = Vec::with_capacity($value.remaining());
            while let Some(val) = $value.decode_item($self.at_idx(idx)) {
                match val {
                    Err(e) => {
                        let merged_error = e.with_outer_context(
                            || $self.path.at_idx(idx),
                            || Composite::Unnamed(vals.clone()),
                            |inner_value| {
                                let mut vals = vals.clone();
                                vals.push(inner_value);
                                Composite::Unnamed(vals)
                            },
                        );
                        return Err(merged_error);
                    }
                    Ok(v) => {
                        vals.push(v);
                    }
                }

                idx += 1;
            }

            Ok::<_, TraceDecodingError<_>>(Composite::Unnamed(vals))
        };

        f()
    }};
}

macro_rules! to_unnamed_composite_value {
    ($self:ident, $value:ident, $type_id:ident) => {{
        let composite = to_unnamed_composite!($self, $value).map_err(|e| {
            e.map_decoded_so_far(|c| Value {
                value: ValueDef::Composite(c),
                context: $type_id.clone(),
            })
        })?;

        Ok(Value { value: ValueDef::Composite(composite), context: $type_id })
    }};
}

impl<Resolver> scale_decode::Visitor for TraceDecodingVisitor<Resolver>
where
    Resolver: TypeResolver,
{
    type Value<'scale, 'resolver> = Value<TypeIdFor<Self>>;
    type Error = TraceDecodingError<Value<TypeIdFor<Self>>>;
    type TypeResolver = Resolver;

    fn visit_bool<'scale, 'resolver>(
        self,
        value: bool,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_char<'scale, 'resolver>(
        self,
        value: char,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_u8<'scale, 'resolver>(
        self,
        value: u8,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_u16<'scale, 'resolver>(
        self,
        value: u16,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_u32<'scale, 'resolver>(
        self,
        value: u32,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_u64<'scale, 'resolver>(
        self,
        value: u64,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_u128<'scale, 'resolver>(
        self,
        value: u128,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_u256<'info>(
        self,
        value: &[u8; 32],
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'_, 'info>, Self::Error> { unreachable!() 

}

    fn visit_i8<'scale, 'resolver>(
        self,
        value: i8,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_i16<'scale, 'resolver>(
        self,
        value: i16,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_i32<'scale, 'resolver>(
        self,
        value: i32,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_i64<'scale, 'resolver>(
        self,
        value: i64,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_i128<'scale, 'resolver>(
        self,
        value: i128,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_i256<'info>(
        self,
        value: &[u8; 32],
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'_, 'info>, Self::Error> { unreachable!() 

}

    fn visit_bitsequence<'scale, 'info>(
        self,
        value: &mut scale_decode::visitor::types::BitSequence<'scale>,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'info>, Self::Error> { unreachable!() 


}

    fn visit_str<'scale, 'info>(
        self,
        value: &mut scale_decode::visitor::types::Str<'scale>,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'info>, Self::Error> { unreachable!() 




}

    fn visit_sequence<'scale, 'resolver>(
        self,
        value: &mut scale_decode::visitor::types::Sequence<'scale, 'resolver, Self::TypeResolver>,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_array<'scale, 'resolver>(
        self,
        value: &mut scale_decode::visitor::types::Array<'scale, 'resolver, Self::TypeResolver>,
        type_id: scale_decode::visitor::TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_tuple<'scale, 'resolver>(
        self,
        value: &mut scale_decode::visitor::types::Tuple<'scale, 'resolver, Self::TypeResolver>,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 

}

    fn visit_variant<'scale, 'resolver>(
        self,
        value: &mut scale_decode::visitor::types::Variant<'scale, 'resolver, Self::TypeResolver>,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 





























}

    fn visit_composite<'scale, 'resolver>(
        self,
        value: &mut scale_decode::visitor::types::Composite<'scale, 'resolver, Self::TypeResolver>,
        type_id: TypeIdFor<Self>,
    ) -> Result<Self::Value<'scale, 'resolver>, Self::Error> { unreachable!() 








}
}

fn visit_composite<R>(
    this: &TraceDecodingVisitor<R>,
    value: &mut scale_decode::visitor::types::Composite<'_, '_, R>,
) -> Result<Composite<R::TypeId>, TraceDecodingError<Composite<R::TypeId>>>
where
    R: TypeResolver,
{ unreachable!() 





































}
