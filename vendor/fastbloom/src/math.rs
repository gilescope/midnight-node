#[cfg(feature = "std")]
#[inline]
pub(crate) fn ln(x: f64) -> f64 { unreachable!() 

}

#[cfg(not(feature = "std"))]
#[inline]
pub(crate) fn ln(x: f64) -> f64 { unreachable!() 

}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn ceil(x: f64) -> f64 { unreachable!() 

}

#[cfg(not(feature = "std"))]
#[inline]
pub(crate) fn ceil(x: f64) -> f64 { unreachable!() 

}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn pow(b: f64, p: f64) -> f64 { unreachable!() 

}

#[cfg(not(feature = "std"))]
#[inline]
pub(crate) fn pow(b: f64, p: f64) -> f64 { unreachable!() 

}

#[cfg(feature = "std")]
#[inline]
pub(crate) fn round(x: f64) -> f64 { unreachable!() 

}

#[cfg(not(feature = "std"))]
#[inline]
pub(crate) fn round(x: f64) -> f64 { unreachable!() 

}
