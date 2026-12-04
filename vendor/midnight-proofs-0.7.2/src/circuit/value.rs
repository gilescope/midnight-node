use std::{
    borrow::Borrow,
    ops::{Add, Mul, Neg, Sub},
};

use group::ff::Field;

use crate::{plonk::Error, utils::rational::Rational};

/// A value that might exist within a circuit.
///
/// This behaves like `Option<V>` but differs in two key ways:
/// - It does not expose the enum cases, or provide an `Option::unwrap`
///   equivalent. This helps to ensure that unwitnessed values correctly
///   propagate.
/// - It provides pass-through implementations of common traits such as `Add`
///   and `Mul`, for improved usability.
#[derive(Clone, Copy, Debug)]
pub struct Value<V> {
    inner: Option<V>,
}

impl<V> Default for Value<V> {
    fn default() -> Self { unreachable!() 

}
}

impl<V> Value<V> {
    /// Constructs an unwitnessed value.
    pub const fn unknown() -> Self {
        Self { inner: None }
    }

    /// Constructs a known value.
    ///
    /// # Examples
    ///
    /// ```
    /// use midnight_proofs::circuit::Value;
    ///
    /// let v = Value::known(37);
    /// ```
    pub const fn known(value: V) -> Self {
        Self { inner: Some(value) }
    }










}

impl<V, W> Value<(V, W)> {
}

impl<V> Value<&V> {

}

impl<V> Value<&mut V> {

}

impl<V: Copy, const LEN: usize> Value<[V; LEN]> {
}

impl<V, I> Value<I>
where
    I: IntoIterator<Item = V>,
    I::IntoIter: ExactSizeIterator,
{
}

//
// FromIterator
//

impl<A, V: FromIterator<A>> FromIterator<Value<A>> for Value<V> {
    /// Takes each element in the [`Iterator`]: if it is [`Value::unknown()`],
    /// no further elements are taken, and the [`Value::unknown()`] is
    /// returned. Should no [`Value::unknown()`] occur, a container of type
    /// `V` containing the values of each [`Value`] is returned.
    fn from_iter<I: IntoIterator<Item = Value<A>>>(iter: I) -> Self { unreachable!() 



}
}

//
// Neg
//

impl<V: Neg> Neg for Value<V> {
    type Output = Value<V::Output>;

    fn neg(self) -> Self::Output { unreachable!() 



}
}

//
// Add
//

impl<V, O> Add for Value<V>
where
    V: Add<Output = O>,
{
    type Output = Value<O>;

    fn add(self, rhs: Self) -> Self::Output { unreachable!() 



}
}

impl<V, O> Add for &Value<V>
where
    for<'v> &'v V: Add<Output = O>,
{
    type Output = Value<O>;

    fn add(self, rhs: Self) -> Self::Output { unreachable!() 



}
}

impl<V, O> Add<Value<&V>> for Value<V>
where
    for<'v> V: Add<&'v V, Output = O>,
{
    type Output = Value<O>;

    fn add(self, rhs: Value<&V>) -> Self::Output { unreachable!() 



}
}

impl<V, O> Add<Value<V>> for Value<&V>
where
    for<'v> &'v V: Add<V, Output = O>,
{
    type Output = Value<O>;

    fn add(self, rhs: Value<V>) -> Self::Output { unreachable!() 



}
}

impl<V, O> Add<&Value<V>> for Value<V>
where
    for<'v> V: Add<&'v V, Output = O>,
{
    type Output = Value<O>;

    fn add(self, rhs: &Self) -> Self::Output { unreachable!() 

}
}

impl<V, O> Add<Value<V>> for &Value<V>
where
    for<'v> &'v V: Add<V, Output = O>,
{
    type Output = Value<O>;

    fn add(self, rhs: Value<V>) -> Self::Output { unreachable!() 

}
}

//
// Sub
//

impl<V, O> Sub for Value<V>
where
    V: Sub<Output = O>,
{
    type Output = Value<O>;

    fn sub(self, rhs: Self) -> Self::Output { unreachable!() 



}
}

impl<V, O> Sub for &Value<V>
where
    for<'v> &'v V: Sub<Output = O>,
{
    type Output = Value<O>;

    fn sub(self, rhs: Self) -> Self::Output { unreachable!() 



}
}

impl<V, O> Sub<Value<&V>> for Value<V>
where
    for<'v> V: Sub<&'v V, Output = O>,
{
    type Output = Value<O>;

    fn sub(self, rhs: Value<&V>) -> Self::Output { unreachable!() 



}
}

impl<V, O> Sub<Value<V>> for Value<&V>
where
    for<'v> &'v V: Sub<V, Output = O>,
{
    type Output = Value<O>;

    fn sub(self, rhs: Value<V>) -> Self::Output { unreachable!() 



}
}

impl<V, O> Sub<&Value<V>> for Value<V>
where
    for<'v> V: Sub<&'v V, Output = O>,
{
    type Output = Value<O>;

    fn sub(self, rhs: &Self) -> Self::Output { unreachable!() 

}
}

impl<V, O> Sub<Value<V>> for &Value<V>
where
    for<'v> &'v V: Sub<V, Output = O>,
{
    type Output = Value<O>;

    fn sub(self, rhs: Value<V>) -> Self::Output { unreachable!() 

}
}

//
// Mul
//

impl<V, O> Mul for Value<V>
where
    V: Mul<Output = O>,
{
    type Output = Value<O>;

    fn mul(self, rhs: Self) -> Self::Output { unreachable!() 



}
}

impl<V, O> Mul for &Value<V>
where
    for<'v> &'v V: Mul<Output = O>,
{
    type Output = Value<O>;

    fn mul(self, rhs: Self) -> Self::Output { unreachable!() 



}
}

impl<V, O> Mul<Value<&V>> for Value<V>
where
    for<'v> V: Mul<&'v V, Output = O>,
{
    type Output = Value<O>;

    fn mul(self, rhs: Value<&V>) -> Self::Output { unreachable!() 



}
}

impl<V, O> Mul<Value<V>> for Value<&V>
where
    for<'v> &'v V: Mul<V, Output = O>,
{
    type Output = Value<O>;

    fn mul(self, rhs: Value<V>) -> Self::Output { unreachable!() 



}
}

impl<V, O> Mul<&Value<V>> for Value<V>
where
    for<'v> V: Mul<&'v V, Output = O>,
{
    type Output = Value<O>;

    fn mul(self, rhs: &Self) -> Self::Output { unreachable!() 

}
}

impl<V, O> Mul<Value<V>> for &Value<V>
where
    for<'v> &'v V: Mul<V, Output = O>,
{
    type Output = Value<O>;

    fn mul(self, rhs: Value<V>) -> Self::Output { unreachable!() 

}
}

//
// Rational<Field>
//

impl<F: Field> From<Value<F>> for Value<Rational<F>> {
    fn from(value: Value<F>) -> Self { unreachable!() 



}
}

impl<F: Field> Add<Value<F>> for Value<Rational<F>> {
    type Output = Value<Rational<F>>;

    fn add(self, rhs: Value<F>) -> Self::Output { unreachable!() 



}
}

impl<F: Field> Add<F> for Value<Rational<F>> {
    type Output = Value<Rational<F>>;

    fn add(self, rhs: F) -> Self::Output { unreachable!() 

}
}

impl<F: Field> Add<Value<F>> for Value<&Rational<F>> {
    type Output = Value<Rational<F>>;

    fn add(self, rhs: Value<F>) -> Self::Output { unreachable!() 



}
}

impl<F: Field> Add<F> for Value<&Rational<F>> {
    type Output = Value<Rational<F>>;

    fn add(self, rhs: F) -> Self::Output { unreachable!() 

}
}

impl<F: Field> Sub<Value<F>> for Value<Rational<F>> {
    type Output = Value<Rational<F>>;

    fn sub(self, rhs: Value<F>) -> Self::Output { unreachable!() 



}
}

impl<F: Field> Sub<F> for Value<Rational<F>> {
    type Output = Value<Rational<F>>;

    fn sub(self, rhs: F) -> Self::Output { unreachable!() 

}
}

impl<F: Field> Sub<Value<F>> for Value<&Rational<F>> {
    type Output = Value<Rational<F>>;

    fn sub(self, rhs: Value<F>) -> Self::Output { unreachable!() 



}
}

impl<F: Field> Sub<F> for Value<&Rational<F>> {
    type Output = Value<Rational<F>>;

    fn sub(self, rhs: F) -> Self::Output { unreachable!() 

}
}

impl<F: Field> Mul<Value<F>> for Value<Rational<F>> {
    type Output = Value<Rational<F>>;

    fn mul(self, rhs: Value<F>) -> Self::Output { unreachable!() 



}
}

impl<F: Field> Mul<F> for Value<Rational<F>> {
    type Output = Value<Rational<F>>;

    fn mul(self, rhs: F) -> Self::Output { unreachable!() 

}
}

impl<F: Field> Mul<Value<F>> for Value<&Rational<F>> {
    type Output = Value<Rational<F>>;

    fn mul(self, rhs: Value<F>) -> Self::Output { unreachable!() 



}
}

impl<F: Field> Mul<F> for Value<&Rational<F>> {
    type Output = Value<Rational<F>>;

    fn mul(self, rhs: F) -> Self::Output { unreachable!() 

}
}

impl<V> Value<V> {





}

impl<F: Field> Value<Rational<F>> {
    /// Evaluates this value directly, performing an unbatched inversion if
    /// necessary.
    ///
    /// If the denominator is zero, the returned value is zero.
    pub fn evaluate(self) -> Value<F> { unreachable!() 



}
}
