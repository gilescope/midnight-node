use crate::resolvers::FieldError;
use crate::resolvers::ObjectValue;
use crate::resolvers::ResolveInfo;
use crate::resolvers::ResolvedValue;
use crate::response::JsonMap;
use crate::schema;
use crate::schema::ComponentName;
use crate::Node;
use std::borrow::Cow;

pub(crate) struct SchemaMetaField;

struct TypeDefResolver<'a> {
    def: &'a schema::ExtendedType,
}

/// Only used for non-null and list types. `TypeDef` is used for everything else.
pub(crate) struct TypeResolver<'a> {
    ty: Cow<'a, schema::Type>,
}

struct DirectiveResolver<'a> {
    def: &'a schema::DirectiveDefinition,
}

struct FieldResolver<'a> {
    def: &'a schema::FieldDefinition,
}

struct EnumValueResolver<'a> {
    def: &'a schema::EnumValueDefinition,
}

struct InputValueResolver<'a> {
    def: &'a schema::InputValueDefinition,
}

pub(crate) fn type_def<'a>(info: &'a ResolveInfo<'a>, name: &str) -> ResolvedValue<'a> { unreachable!() 






}

fn type_def_opt<'a>(info: &'a ResolveInfo<'a>, name: &Option<ComponentName>) -> ResolvedValue<'a> { unreachable!() 





}

fn ty<'a>(info: &'a ResolveInfo<'a>, ty: &'a schema::Type) -> ResolvedValue<'a> { unreachable!() 







}

fn deprecation_reason<'a>(
    info: &'a ResolveInfo<'a>,
    opt_directive: Option<&Node<schema::Directive>>,
) -> ResolvedValue<'a> { unreachable!() 





}

impl ObjectValue for SchemaMetaField {
    fn type_name(&self) -> &str { unreachable!() 

}

    fn resolve_field<'a>(
        &'a self,
        info: &'a ResolveInfo<'a>,
    ) -> Result<ResolvedValue<'a>, FieldError> { unreachable!() 




















}
}

impl ObjectValue for TypeDefResolver<'_> {
    fn type_name(&self) -> &str { unreachable!() 

}

    fn resolve_field<'a>(
        &'a self,
        info: &'a ResolveInfo<'a>,
    ) -> Result<ResolvedValue<'a>, FieldError> { unreachable!() 
















































































































}
}

/// Only used for non-null and list types
impl ObjectValue for TypeResolver<'_> {
    fn type_name(&self) -> &str { unreachable!() 

}

    fn resolve_field<'a>(
        &'a self,
        info: &'a ResolveInfo<'a>,
    ) -> Result<ResolvedValue<'a>, FieldError> { unreachable!() 
























}
}

impl ObjectValue for DirectiveResolver<'_> {
    fn type_name(&self) -> &str { unreachable!() 

}

    fn resolve_field<'a>(
        &'a self,
        info: &'a ResolveInfo<'a>,
    ) -> Result<ResolvedValue<'a>, FieldError> { unreachable!() 
























}
}

impl ObjectValue for FieldResolver<'_> {
    fn type_name(&self) -> &str { unreachable!() 

}

    fn resolve_field<'a>(
        &'a self,
        info: &'a ResolveInfo<'a>,
    ) -> Result<ResolvedValue<'a>, FieldError> { unreachable!() 

























}
}

impl ObjectValue for EnumValueResolver<'_> {
    fn type_name(&self) -> &str { unreachable!() 

}

    fn resolve_field<'a>(
        &'a self,
        info: &'a ResolveInfo<'a>,
    ) -> Result<ResolvedValue<'a>, FieldError> { unreachable!() 












}
}

impl ObjectValue for InputValueResolver<'_> {
    fn type_name(&self) -> &str { unreachable!() 

}

    fn resolve_field<'a>(
        &'a self,
        info: &'a ResolveInfo<'a>,
    ) -> Result<ResolvedValue<'a>, FieldError> { unreachable!() 



















}
}

/// Although it should be non-null, the `includeDeprecated: Boolean = false` argument is nullable
fn include_deprecated(args: &JsonMap) -> bool { unreachable!() 





}
