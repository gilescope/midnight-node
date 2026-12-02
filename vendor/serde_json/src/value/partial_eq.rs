use super::Value;
use alloc::string::String;

fn eq_i64(value: &Value, other: i64) -> bool { unreachable!() 

}

fn eq_u64(value: &Value, other: u64) -> bool { unreachable!() 

}

fn eq_f32(value: &Value, other: f32) -> bool { unreachable!() 




}

fn eq_f64(value: &Value, other: f64) -> bool { unreachable!() 

}

fn eq_bool(value: &Value, other: bool) -> bool { unreachable!() 

}

fn eq_str(value: &Value, other: &str) -> bool { unreachable!() 

}

impl PartialEq<str> for Value {
    fn eq(&self, other: &str) -> bool { unreachable!() 

}
}

impl PartialEq<&str> for Value {
    fn eq(&self, other: &&str) -> bool { unreachable!() 

}
}

impl PartialEq<Value> for str {
    fn eq(&self, other: &Value) -> bool { unreachable!() 

}
}

impl PartialEq<Value> for &str {
    fn eq(&self, other: &Value) -> bool { unreachable!() 

}
}

impl PartialEq<String> for Value {
    fn eq(&self, other: &String) -> bool { unreachable!() 

}
}

impl PartialEq<Value> for String {
    fn eq(&self, other: &Value) -> bool { unreachable!() 

}
}

macro_rules! partialeq_numeric {
    ($($eq:ident [$($ty:ty)*])*) => {
        $($(
            impl PartialEq<$ty> for Value {
                fn eq(&self, other: &$ty) -> bool {
                    $eq(self, *other as _)
                }
            }

            impl PartialEq<Value> for $ty {
                fn eq(&self, other: &Value) -> bool {
                    $eq(other, *self as _)
                }
            }

            impl<'a> PartialEq<$ty> for &'a Value {
                fn eq(&self, other: &$ty) -> bool {
                    $eq(*self, *other as _)
                }
            }

            impl<'a> PartialEq<$ty> for &'a mut Value {
                fn eq(&self, other: &$ty) -> bool {
                    $eq(*self, *other as _)
                }
            }
        )*)*
    }
}

partialeq_numeric! {
    eq_i64[i8 i16 i32 i64 isize]
    eq_u64[u8 u16 u32 u64 usize]
    eq_f32[f32]
    eq_f64[f64]
    eq_bool[bool]
}
