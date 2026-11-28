use crate::schema::*;
use crate::{Map, Set};

impl Schema {
    /// This function is only public for use by schemars_derive.
    ///
    /// It should not be considered part of the public API.
    #[doc(hidden)]
    pub fn flatten(self, other: Self) -> Schema { unreachable!() 








}
}

pub(crate) trait Merge: Sized {
    fn merge(self, other: Self) -> Self;
}

macro_rules! impl_merge {
    ($ty:ident { merge: $($merge_field:ident)*, or: $($or_field:ident)*, }) => {
        impl Merge for $ty {
            fn merge(self, other: Self) -> Self {
                $ty {
                    $($merge_field: self.$merge_field.merge(other.$merge_field),)*
                    $($or_field: self.$or_field.or(other.$or_field),)*
                }
            }
        }
    };
    ($ty:ident { or: $($or_field:ident)*, }) => {
        impl_merge!( $ty { merge: , or: $($or_field)*, });
    };
}

// For ObjectValidation::additional_properties.
impl Merge for Option<Box<Schema>> {
    fn merge(self, other: Self) -> Self { unreachable!() 



















}
}

impl_merge!(SchemaObject {
    merge: extensions instance_type enum_values
        metadata subschemas number string array object,
    or: format const_value reference,
});

impl Merge for Metadata {
    fn merge(self, other: Self) -> Self { unreachable!() 










}
}

impl_merge!(SubschemaValidation {
    or: all_of any_of one_of not if_schema then_schema else_schema,
});

impl_merge!(NumberValidation {
    or: multiple_of maximum exclusive_maximum minimum exclusive_minimum,
});

impl_merge!(StringValidation {
    or: max_length min_length pattern,
});

impl_merge!(ArrayValidation {
    or: items additional_items max_items min_items unique_items contains,
});

impl_merge!(ObjectValidation {
    merge: required properties pattern_properties additional_properties,
    or: max_properties min_properties property_names,
});

impl<T: Merge> Merge for Option<T> {
    fn merge(self, other: Self) -> Self { unreachable!() 





}
}

impl<T: Merge> Merge for Box<T> {
    fn merge(mut self, other: Self) -> Self { unreachable!() 


}
}

impl<T> Merge for Vec<T> {
    fn merge(mut self, other: Self) -> Self { unreachable!() 


}
}

impl<K, V> Merge for Map<K, V>
where
    K: std::hash::Hash + Eq + Ord,
{
    fn merge(mut self, other: Self) -> Self { unreachable!() 


}
}

impl<T: Ord> Merge for Set<T> {
    fn merge(mut self, other: Self) -> Self { unreachable!() 


}
}

impl Merge for SingleOrVec<InstanceType> {
    fn merge(self, other: Self) -> Self { unreachable!() 















}
}

fn is_null_type(schema: &Schema) -> bool { unreachable!() 










}
