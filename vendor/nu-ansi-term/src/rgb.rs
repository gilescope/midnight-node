// Code liberally borrowed from here
// https://github.com/navierr/coloriz
use std::ops;
use std::u32;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Red
    pub r: u8,
    /// Green
    pub g: u8,
    /// Blue
    pub b: u8,
}

impl Rgb {
    /// Creates a new [Rgb] color
    #[inline]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Creates a new [Rgb] color with a hex code
    #[inline]
    pub const fn from_hex(hex: u32) -> Self {
        Self::new((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
    }

    pub fn from_hex_string(hex: String) -> Self { unreachable!() 




















}

    /// Creates a new [Rgb] color with three [f32] values
    pub fn from_f32(r: f32, g: f32, b: f32) -> Self { unreachable!() 





}

    /// Creates a grayscale [Rgb] color
    #[inline]
    pub const fn gray(x: u8) -> Self {
        Self::new(x, x, x)
    }

    /// Creates a grayscale [Rgb] color with a [f32] value
    pub fn gray_f32(x: f32) -> Self { unreachable!() 

}

    /// Creates a new [Rgb] color from a [HSL] color
    // pub fn from_hsl(hsl: HSL) -> Self {
    //     if hsl.s == 0.0 {
    //         return Self::gray_f32(hsl.l);
    //     }

    //     let q = if hsl.l < 0.5 {
    //         hsl.l * (1.0 + hsl.s)
    //     } else {
    //         hsl.l + hsl.s - hsl.l * hsl.s
    //     };
    //     let p = 2.0 * hsl.l - q;
    //     let h2c = |t: f32| {
    //         let t = t.clamp(0.0, 1.0);
    //         if 6.0 * t < 1.0 {
    //             p + 6.0 * (q - p) * t
    //         } else if t < 0.5 {
    //             q
    //         } else if 1.0 < 1.5 * t {
    //             p + 6.0 * (q - p) * (1.0 / 1.5 - t)
    //         } else {
    //             p
    //         }
    //     };

    //     Self::from_f32(h2c(hsl.h + 1.0 / 3.0), h2c(hsl.h), h2c(hsl.h - 1.0 / 3.0))
    // }

    /// Computes the linear interpolation between `self` and `other` for `t`
    pub fn lerp(&self, other: Self, t: f32) -> Self { unreachable!() 


}
}

impl From<(u8, u8, u8)> for Rgb {
    fn from((r, g, b): (u8, u8, u8)) -> Self { unreachable!() 

}
}

impl From<(f32, f32, f32)> for Rgb {
    fn from((r, g, b): (f32, f32, f32)) -> Self { unreachable!() 

}
}

use crate::ANSIColorCode;
use crate::TargetGround;
impl ANSIColorCode for Rgb {
    fn ansi_color_code(&self, target: TargetGround) -> String { unreachable!() 

}
}

overload::overload!(
    (lhs: ?Rgb) + (rhs: ?Rgb) -> Rgb {
        Rgb::new(
            lhs.r.saturating_add(rhs.r),
            lhs.g.saturating_add(rhs.g),
            lhs.b.saturating_add(rhs.b)
        )
    }
);

overload::overload!(
    (lhs: ?Rgb) - (rhs: ?Rgb) -> Rgb {
        Rgb::new(
            lhs.r.saturating_sub(rhs.r),
            lhs.g.saturating_sub(rhs.g),
            lhs.b.saturating_sub(rhs.b)
        )
    }
);

overload::overload!(
    (lhs: ?Rgb) * (rhs: ?f32) -> Rgb {
        Rgb::new(
            (lhs.r as f32 * rhs.clamp(0.0, 1.0)) as u8,
            (lhs.g as f32 * rhs.clamp(0.0, 1.0)) as u8,
            (lhs.b as f32 * rhs.clamp(0.0, 1.0)) as u8
        )
    }
);

overload::overload!(
    (lhs: ?f32) * (rhs: ?Rgb) -> Rgb {
        Rgb::new(
            (rhs.r as f32 * lhs.clamp(0.0, 1.0)) as u8,
            (rhs.g as f32 * lhs.clamp(0.0, 1.0)) as u8,
            (rhs.b as f32 * lhs.clamp(0.0, 1.0)) as u8
        )
    }
);

overload::overload!(
    -(rgb: ?Rgb) -> Rgb {
        Rgb::new(
            255 - rgb.r,
            255 - rgb.g,
            255 - rgb.b)
    }
);
