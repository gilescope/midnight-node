/* Copyright 2024 Mozilla Foundation
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

use crate::prelude::*;
use crate::{
    BlockType, BrTable, CompositeInnerType, ContType, FrameKind, FuncType, Operator, RefType,
    ResumeTable, SubType, TryTable, ValType,
};

/// To compute the arity (param and result counts) of "variable-arity"
/// operators, the operator_arity macro needs information about the
/// module's types and the current control stack. The ModuleArity
/// trait exposes this information.
pub trait ModuleArity {
    /// Type with given index
    fn sub_type_at(&self, type_idx: u32) -> Option<&SubType>;

    /// Arity (param and result counts) of tag with given index
    fn tag_type_arity(&self, at: u32) -> Option<(u32, u32)>;

    /// Type index of function with given index
    fn type_index_of_function(&self, function_idx: u32) -> Option<u32>;

    /// Function type for a given continuation type
    fn func_type_of_cont_type(&self, c: &ContType) -> Option<&FuncType>;

    /// Sub type for a given reference type
    fn sub_type_of_ref_type(&self, rt: &RefType) -> Option<&SubType>;

    /// Current height of control stack
    fn control_stack_height(&self) -> u32;

    /// BlockType and FrameKind of label with given index
    fn label_block(&self, depth: u32) -> Option<(BlockType, FrameKind)>;

    /// Computes arity of given SubType
    fn sub_type_arity(&self, t: &SubType) -> Option<(u32, u32)> { unreachable!() 











}

    /// Computes arity of given BlockType
    fn block_type_arity(&self, ty: BlockType) -> Option<(u32, u32)> { unreachable!() 





}
}

impl Operator<'_> {
    /// Compute the arity (param and result counts) of the operator, given
    /// an impl ModuleArity, which stores the necessary module state.
    pub fn operator_arity(&self, module: &impl ModuleArity) -> Option<(u32, u32)> { unreachable!() 




















}
}

fn visit_block(module: &dyn ModuleArity, block: BlockType) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_loop(module: &dyn ModuleArity, block: BlockType) -> Option<(u32, u32)> { unreachable!() 

}

fn visit_if(module: &dyn ModuleArity, block: BlockType) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_else(module: &dyn ModuleArity) -> Option<(u32, u32)> { unreachable!() 



}

fn visit_end(module: &dyn ModuleArity) -> Option<(u32, u32)> { unreachable!() 



}

fn visit_br(module: &dyn ModuleArity, depth: u32) -> Option<(u32, u32)> { unreachable!() 







}

fn visit_br_if(module: &dyn ModuleArity, depth: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_br_table(module: &dyn ModuleArity, table: BrTable<'_>) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_return(module: &dyn ModuleArity) -> Option<(u32, u32)> { unreachable!() 




}

fn visit_call(module: &dyn ModuleArity, func: u32) -> Option<(u32, u32)> { unreachable!() 

}

fn visit_call_indirect(module: &dyn ModuleArity, ty: u32, _table: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_struct_new(module: &dyn ModuleArity, ty: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_array_new_fixed(_module: &dyn ModuleArity, _ty: u32, size: u32) -> Option<(u32, u32)> { unreachable!() 

}

fn visit_br_on_cast(
    module: &dyn ModuleArity,
    depth: u32,
    _from: RefType,
    _to: RefType,
) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_br_on_cast_fail(
    module: &dyn ModuleArity,
    depth: u32,
    _from: RefType,
    _to: RefType,
) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_typed_select_multi(_module: &dyn ModuleArity, tys: Vec<ValType>) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_return_call(module: &dyn ModuleArity, func: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_return_call_indirect(module: &dyn ModuleArity, ty: u32, table: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_try_table(module: &dyn ModuleArity, table: TryTable) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_throw(module: &dyn ModuleArity, tag: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_try(module: &dyn ModuleArity, ty: BlockType) -> Option<(u32, u32)> { unreachable!() 

}

fn visit_catch(module: &dyn ModuleArity, tag: u32) -> Option<(u32, u32)> { unreachable!() 



}

fn visit_delegate(module: &dyn ModuleArity, _depth: u32) -> Option<(u32, u32)> { unreachable!() 

}

fn visit_catch_all(module: &dyn ModuleArity) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_call_ref(module: &dyn ModuleArity, ty: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_return_call_ref(module: &dyn ModuleArity, ty: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_br_on_null(module: &dyn ModuleArity, depth: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_br_on_non_null(module: &dyn ModuleArity, depth: u32) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_cont_bind(module: &dyn ModuleArity, arg: u32, result: u32) -> Option<(u32, u32)> { unreachable!() 



}

fn visit_suspend(module: &dyn ModuleArity, tag: u32) -> Option<(u32, u32)> { unreachable!() 

}

fn visit_resume(module: &dyn ModuleArity, cont: u32, _table: ResumeTable) -> Option<(u32, u32)> { unreachable!() 


}

fn visit_resume_throw(
    module: &dyn ModuleArity,
    cont: u32,
    tag: u32,
    _table: ResumeTable,
) -> Option<(u32, u32)> { unreachable!() 



}

fn visit_switch(module: &dyn ModuleArity, cont: u32, _tag: u32) -> Option<(u32, u32)> { unreachable!() 









}
