use crate::{
    ast::{Constant, Name, Term, Type},
    builtins::DefaultFunction,
};
use pallas_primitives::alonzo::PlutusData;
use std::rc::Rc;

pub const CONSTR_FIELDS_EXPOSER: &str = "__constr_fields_exposer";
pub const CONSTR_INDEX_EXPOSER: &str = "__constr_index_exposer";
pub const EXPECT_ON_LIST: &str = "__expect_on_list";
pub const INNER_EXPECT_ON_LIST: &str = "__inner_expect_on_list";
pub const INDICES_CONVERTER: &str = "__indices_converter";

impl<T> Term<T>
where
    T: std::fmt::Debug,
{
    // Terms
    pub fn apply(self, arg: Self) -> Self {
        Term::Apply {
            function: self.into(),
            argument: arg.into(),
        }
    }

    pub fn force(self) -> Self {
        Term::Force(self.into())
    }

    pub fn delay(self) -> Self { unreachable!() 

}

    pub fn constr(tag: usize, fields: Vec<Term<T>>) -> Self { unreachable!() 

}

    pub fn case(self, branches: Vec<Term<T>>) -> Self { unreachable!() 




}

    // Primitives
    pub fn integer(i: num_bigint::BigInt) -> Self { unreachable!() 

}

    pub fn string(s: impl ToString) -> Self { unreachable!() 

}

    pub fn byte_string(b: Vec<u8>) -> Self { unreachable!() 

}

    pub fn bls12_381_g1(b: blst::blst_p1) -> Self { unreachable!() 

}

    pub fn bls12_381_g2(b: blst::blst_p2) -> Self { unreachable!() 

}

    pub fn bool(b: bool) -> Self { unreachable!() 

}

    pub fn unit() -> Self { unreachable!() 

}

    pub fn data(d: PlutusData) -> Self { unreachable!() 

}

    pub fn empty_list() -> Self { unreachable!() 

}

    pub fn list_values(vals: Vec<Constant>) -> Self { unreachable!() 

}

    pub fn int_values(vals: Vec<Constant>) -> Self { unreachable!() 

}

    pub fn empty_map() -> Self { unreachable!() 



}

    pub fn map_values(vals: Vec<Constant>) -> Self { unreachable!() 



}

    pub fn pair_values(fst_val: Constant, snd_val: Constant) -> Self { unreachable!() 



}

    // This section contains builders for builtins from default functions
    // Theses are in _alphabetical order_
    // The naming convention almost follows PascalCase -> snake_case
    // Exceptions include the use of `un`.

    pub fn add_integer() -> Self { unreachable!() 

}

    pub fn append_bytearray() -> Self { unreachable!() 

}

    pub fn append_string() -> Self { unreachable!() 

}

    pub fn b_data() -> Self { unreachable!() 

}

    pub fn blake2b_224() -> Self { unreachable!() 

}

    pub fn blake2b_256() -> Self { unreachable!() 

}

    pub fn bls12_381_g1_add() -> Self { unreachable!() 

}
    pub fn bls12_381_g1_neg() -> Self { unreachable!() 

}
    pub fn bls12_381_g1_scalar_mul() -> Self { unreachable!() 

}
    pub fn bls12_381_g1_equal() -> Self { unreachable!() 

}
    pub fn bls12_381_g1_compress() -> Self { unreachable!() 

}
    pub fn bls12_381_g1_uncompress() -> Self { unreachable!() 

}
    pub fn bls12_381_g1_hash_to_group() -> Self { unreachable!() 

}
    pub fn bls12_381_g2_add() -> Self { unreachable!() 

}
    pub fn bls12_381_g2_neg() -> Self { unreachable!() 

}
    pub fn bls12_381_g2_scalar_mul() -> Self { unreachable!() 

}
    pub fn bls12_381_g2_equal() -> Self { unreachable!() 

}
    pub fn bls12_381_g2_compress() -> Self { unreachable!() 

}
    pub fn bls12_381_g2_uncompress() -> Self { unreachable!() 

}
    pub fn bls12_381_g2_hash_to_group() -> Self { unreachable!() 

}
    pub fn bls12_381_miller_loop() -> Self { unreachable!() 

}
    pub fn bls12_381_mul_ml_result() -> Self { unreachable!() 

}
    pub fn bls12_381_final_verify() -> Self { unreachable!() 

}

    pub fn choose_data(
        self,
        constr_case: Self,
        map_case: Self,
        array_case: Self,
        int_case: Self,
        bytes_case: Self,
    ) -> Self { unreachable!() 








}

    pub fn choose_list(self, then_term: Self, else_term: Self) -> Self { unreachable!() 






}

    pub fn choose_unit(self, then_term: Self) -> Self { unreachable!() 




}

    pub fn cons_bytearray() -> Self { unreachable!() 

}

    pub fn constr_data() -> Self { unreachable!() 

}

    pub fn decode_utf8() -> Self { unreachable!() 

}

    pub fn div_integer() -> Self { unreachable!() 

}

    pub fn divide_integer() -> Self { unreachable!() 

}

    pub fn encode_utf8() -> Self { unreachable!() 

}

    pub fn equals_bytestring() -> Self { unreachable!() 

}

    pub fn equals_data() -> Self { unreachable!() 

}

    pub fn equals_integer() -> Self { unreachable!() 

}

    pub fn equals_string() -> Self { unreachable!() 

}

    pub fn fst_pair() -> Self { unreachable!() 

}

    pub fn head_list() -> Self { unreachable!() 

}

    pub fn i_data() -> Self { unreachable!() 

}

    pub fn if_then_else(self, then_term: Self, else_term: Self) -> Self { unreachable!() 





}

    pub fn index_bytearray() -> Self { unreachable!() 

}

    pub fn keccak_256() -> Self { unreachable!() 

}

    pub fn length_of_bytearray() -> Self { unreachable!() 

}

    pub fn less_than_bytearray() -> Self { unreachable!() 

}

    pub fn less_than_equals_bytearray() -> Self { unreachable!() 

}

    pub fn less_than_equals_integer() -> Self { unreachable!() 

}

    pub fn less_than_integer() -> Self { unreachable!() 

}

    pub fn list_data() -> Self { unreachable!() 

}

    pub fn map_data() -> Self { unreachable!() 

}

    pub fn mk_cons() -> Self { unreachable!() 

}

    pub fn mk_pair_data() -> Self { unreachable!() 

}

    pub fn mod_integer() -> Self { unreachable!() 

}

    pub fn multiply_integer() -> Self { unreachable!() 

}

    pub fn quotient_integer() -> Self { unreachable!() 

}

    pub fn remainder_integer() -> Self { unreachable!() 

}

    pub fn sha2_256() -> Self { unreachable!() 

}

    pub fn sha3_256() -> Self { unreachable!() 

}

    pub fn slice_bytearray() -> Self { unreachable!() 

}

    pub fn snd_pair() -> Self { unreachable!() 

}

    pub fn subtract_integer() -> Self { unreachable!() 

}

    pub fn tail_list() -> Self { unreachable!() 

}

    pub fn un_b_data() -> Self { unreachable!() 

}

    pub fn un_i_data() -> Self { unreachable!() 

}

    pub fn unconstr_data() -> Self { unreachable!() 

}

    pub fn unlist_data() -> Self { unreachable!() 

}
    pub fn unmap_data() -> Self { unreachable!() 

}

    pub fn verify_ecdsa_secp256k1_signature() -> Self { unreachable!() 

}

    pub fn verify_ed25519_signature() -> Self { unreachable!() 

}

    pub fn verify_schnorr_secp256k1_signature() -> Self { unreachable!() 

}

    // Unused bultins
    pub fn mk_nil_data() -> Self { unreachable!() 

}
    pub fn mk_nil_pair_data() -> Self { unreachable!() 

}
    pub fn null_list() -> Self { unreachable!() 

}
    pub fn serialise_data() -> Self { unreachable!() 

}

    pub fn write_bits() -> Self { unreachable!() 

}
}

impl<T> Term<T>
where
    T: std::fmt::Debug,
{
    pub fn delayed_choose_data(
        self,
        constr_case: Self,
        map_case: Self,
        array_case: Self,
        int_case: Self,
        bytes_case: Self,
    ) -> Self { unreachable!() 









}

    pub fn delayed_choose_list(self, then_term: Self, else_term: Self) -> Self { unreachable!() 







}

    /// Note the otherwise is expected to be a delayed term cast to a Var
    pub fn delay_empty_choose_list(self, empty: Self, otherwise: Self) -> Self { unreachable!() 







}

    /// Note the otherwise is expected to be a delayed term cast to a Var
    pub fn delay_filled_choose_list(self, otherwise: Self, filled: Self) -> Self { unreachable!() 







}

    pub fn delayed_choose_unit(self, then_term: Self) -> Self { unreachable!() 





}

    pub fn delayed_if_then_else(self, then_term: Self, else_term: Self) -> Self { unreachable!() 






}

    /// Note the otherwise is expected to be a delayed term cast to a Var
    pub fn delay_true_if_then_else(self, then: Self, otherwise: Self) -> Self { unreachable!() 






}

    /// Note the otherwise is expected to be a delayed term cast to a Var
    pub fn delay_false_if_then_else(self, otherwise: Self, alternative: Self) -> Self { unreachable!() 






}

    pub fn delayed_trace(self, msg_term: Self) -> Self { unreachable!() 





}

    // Misc.
    pub fn repeat_tail_list(self, repeat: usize) -> Self { unreachable!() 







}
}

impl Term<Name> {
    pub fn lambda(self, parameter_name: impl ToString) -> Self { unreachable!() 




}

    pub fn var(name: impl ToString) -> Self { unreachable!() 

}

    // Misc.
    pub fn constr_fields_exposer(self) -> Self { unreachable!() 





}

    pub fn constr_index_exposer(self) -> Self { unreachable!() 





}

    pub fn data_list_to_integer_list(self) -> Self { unreachable!() 
























}

    /// Introduce a let-binding for a given term. The callback receives a Term::Var
    /// whose name matches the given 'var_name'. Handy to re-use a same var across
    /// multiple lambda expressions.
    ///
    /// ## Example
    ///
    ///
    ///
    /// use uplc::ast::Term
    /// let value = Term::var("thing");
    ///
    /// value.as_var("__val", |val| {
    ///   val.do_something()
    ///      .do_another_thing()
    /// })
    ///
    pub fn as_var<F>(self, var_name: &str, callback: F) -> Term<Name>
    where
        F: FnOnce(Rc<Name>) -> Term<Name>,
    { unreachable!() 



}

    /// Continue a computation provided that the current term is a Data-wrapped integer.
    /// The 'callback' receives an integer constant Term as argument.
    pub fn choose_data_integer<F>(var: Rc<Name>, callback: F, otherwise: &Term<Name>) -> Self
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 









}

    /// Continue a computation provided that the current term is a Data-wrapped
    /// bytearray. The 'callback' receives a bytearray constant Term as argument.
    pub fn choose_data_bytearray<F>(var: Rc<Name>, callback: F, otherwise: &Term<Name>) -> Self
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 









}

    /// Continue a computation provided that the current term is a Data-wrapped
    /// list. The 'callback' receives a ProtoList Term as argument.
    pub fn choose_data_list<F>(var: Rc<Name>, callback: F, otherwise: &Term<Name>) -> Self
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 









}

    /// Continue a computation provided that the current term is a Data-wrapped
    /// list. The 'callback' receives a ProtoMap Term as argument.
    pub fn choose_data_map<F>(var: Rc<Name>, callback: F, otherwise: &Term<Name>) -> Self
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 









}

    /// Continue a computation provided that the current term is a Data-wrapped
    /// constr. The 'callback' receives a Data as argument.
    pub fn choose_data_constr<F>(var: Rc<Name>, callback: F, otherwise: &Term<Name>) -> Self
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 









}

    /// Convert an arbitrary 'term' into a bool term and pass it into a 'callback'.
    /// Continue the execution 'otherwise' with a different branch.
    ///
    /// Note that the 'otherwise' term is expected
    /// to be a delayed term.
    pub fn unwrap_bool_or<F>(self, callback: F, otherwise: &Term<Name>) -> Term<Name>
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 




















}

    /// Convert an arbitrary 'term' into a unit term and pass it into a 'callback'.
    /// Continue the execution 'otherwise' with a different branch.
    ///
    /// Note that the 'otherwise' term is expected
    /// to be a delayed term.
    pub fn unwrap_void_or<F>(self, callback: F, otherwise: &Term<Name>) -> Term<Name>
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 










}

    /// Convert an arbitrary 'term' into a pair and pass it into a 'callback'.
    /// Continue the execution 'otherwise' with a different branch.
    ///
    /// Note that the 'otherwise' term is expected
    /// to be a delayed term.
    pub fn unwrap_pair_or<F>(self, callback: F, otherwise: &Term<Name>) -> Term<Name>
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 
























}

    /// Continue with the tail of a list, if any; or fallback 'otherwise'.
    ///
    /// Note that the 'otherwise' term is expected
    /// to be a delayed term.
    pub fn unwrap_tail_or<F>(var: Rc<Name>, callback: F, otherwise: &Term<Name>) -> Term<Name>
    where
        F: FnOnce(Term<Name>) -> Term<Name>,
    { unreachable!() 




}
}

#[cfg(test)]
mod tests {
    use crate::{
        ast::{Data, Name, NamedDeBruijn, Program, Term},
        builder::Constant,
        machine::{Error, cost_model::ExBudget},
        optimize::interner::CodeGenInterner,
    };

    fn quick_eval(term: Term<Name>) -> Result<Term<NamedDeBruijn>, Error> {
        let version = (1, 0, 0);
        let mut program = Program { version, term };
        CodeGenInterner::new().program(&mut program);
        program
            .to_named_debruijn()
            .expect("failed to convert program to NamedDeBruijn")
            .eval(ExBudget::default())
            .result()
    }

    #[test]
    fn unwrap_bool_or_false() {
        let result = quick_eval(
            Term::data(Data::constr(0, vec![])).unwrap_bool_or(|b| b, &Term::Error.delay()),
        );

        assert_eq!(result, Ok(Term::bool(false)));
    }

    #[test]
    fn unwrap_bool_or_true() {
        let result = quick_eval(
            Term::data(Data::constr(1, vec![])).unwrap_bool_or(|b| b, &Term::Error.delay()),
        );

        assert_eq!(result, Ok(Term::bool(true)));
    }

    #[test]
    fn unwrap_bool_or_extra_args() {
        let result = quick_eval(
            Term::data(Data::constr(1, vec![Data::integer(42.into())]))
                .unwrap_bool_or(|b| b, &Term::Error.delay()),
        );

        assert_eq!(result, Err(Error::EvaluationFailure));
    }

    #[test]
    fn unwrap_bool_or_invalid_constr_hi() {
        let result = quick_eval(
            Term::data(Data::constr(2, vec![])).unwrap_bool_or(|b| b, &Term::Error.delay()),
        );

        assert_eq!(result, Err(Error::EvaluationFailure));
    }

    #[test]
    fn unwrap_tail_or_0_elems() {
        let result = quick_eval(Term::list_values(vec![]).as_var("__tail", |tail| {
            Term::unwrap_tail_or(tail, |p| p, &Term::Error.delay())
        }));

        assert_eq!(result, Err(Error::EvaluationFailure));
    }

    #[test]
    fn unwrap_tail_or_1_elem() {
        let result = quick_eval(
            Term::list_values(vec![Constant::Data(Data::integer(1.into()))])
                .as_var("__tail", |tail| {
                    Term::unwrap_tail_or(tail, |p| p, &Term::Error.delay())
                }),
        );

        assert_eq!(result, Ok(Term::list_values(vec![])),);
    }

    #[test]
    fn unwrap_tail_or_2_elems() {
        let result = quick_eval(
            Term::list_values(vec![
                Constant::Data(Data::integer(1.into())),
                Constant::Data(Data::integer(2.into())),
            ])
            .as_var("__tail", |tail| {
                Term::unwrap_tail_or(tail, |p| p, &Term::Error.delay())
            }),
        );

        assert_eq!(
            result,
            Ok(Term::list_values(vec![Constant::Data(Data::integer(
                2.into()
            ))]))
        );
    }

    #[test]
    fn unwrap_pair_or() {
        let result = quick_eval(
            Term::list_values(vec![
                Constant::Data(Data::integer(14.into())),
                Constant::Data(Data::bytestring(vec![1, 2, 3])),
            ])
            .unwrap_pair_or(|p| p, &Term::Error.delay()),
        );

        assert_eq!(
            result,
            Ok(Term::pair_values(
                Constant::Data(Data::integer(14.into())),
                Constant::Data(Data::bytestring(vec![1, 2, 3])),
            ))
        );
    }

    #[test]
    fn unwrap_pair_or_not_enough_args_1() {
        let result = quick_eval(
            Term::list_values(vec![Constant::Data(Data::integer(1.into()))])
                .unwrap_pair_or(|p| p, &Term::Error.delay()),
        );

        assert_eq!(result, Err(Error::EvaluationFailure));
    }

    #[test]
    fn unwrap_pair_or_not_enough_args_0() {
        let result =
            quick_eval(Term::list_values(vec![]).unwrap_pair_or(|p| p, &Term::Error.delay()));

        assert_eq!(result, Err(Error::EvaluationFailure));
    }

    #[test]
    fn unwrap_pair_or_too_many_args() {
        let result = quick_eval(
            Term::list_values(vec![
                Constant::Data(Data::integer(1.into())),
                Constant::Data(Data::integer(2.into())),
                Constant::Data(Data::integer(3.into())),
            ])
            .unwrap_pair_or(|p| p, &Term::Error.delay()),
        );

        assert_eq!(result, Err(Error::EvaluationFailure));
    }

    #[test]
    fn unwrap_void_or_happy() {
        let result = quick_eval(
            Term::data(Data::constr(0, vec![])).as_var("__unit", |unit| {
                Term::Var(unit).unwrap_void_or(|u| u, &Term::Error.delay())
            }),
        );

        assert_eq!(result, Ok(Term::unit()));
    }

    #[test]
    fn unwrap_void_or_wrong_constr() {
        let result = quick_eval(
            Term::data(Data::constr(14, vec![])).as_var("__unit", |unit| {
                Term::Var(unit).unwrap_void_or(|u| u, &Term::Error.delay())
            }),
        );

        assert_eq!(result, Err(Error::EvaluationFailure));
    }

    #[test]
    fn unwrap_void_or_too_many_args() {
        let result = quick_eval(
            Term::data(Data::constr(0, vec![Data::integer(0.into())])).as_var("__unit", |unit| {
                Term::Var(unit).unwrap_void_or(|u| u, &Term::Error.delay())
            }),
        );

        assert_eq!(result, Err(Error::EvaluationFailure));
    }
}
