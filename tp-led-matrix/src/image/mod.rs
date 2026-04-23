mod gamma;
use gamma::*;
use micromath::F32Ext as _;

/// Color struct that represent a single RGB Led
///
/// ### Attributes
/// * `red` : 8 bits unsigned integer
/// * `greem` : 8 bits unsigned integer
/// * `bleu` : 8 bits usigned integer
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub bleu: u8,
}

/// Implementation of the Color struct
impl Color {
    /// Create a Red constant Color
    pub const RED: Color = Color {
        red: 0xff,
        green: 0x00,
        bleu: 0x00,
    };

    /// Create a Black constant Color
    pub const BLACK: Color = Color {
        red: 0x00,
        green: 0x00,
        bleu: 0x00,
    };

    /// Create a Green constant Color
    pub const GREEN: Color = Color {
        red: 0x00,
        green: 0xff,
        bleu: 0x00,
    };

    /// Create a Blue constant Color
    pub const BLEU: Color = Color {
        red: 0x00,
        green: 0x00,
        bleu: 0xff,
    };

    /// Create a White constant Color
    pub const WHITE: Color = Color {
        red: 0xff,
        green: 0xff,
        bleu: 0xff,
    };

    /// Apply gamma correction on the Color
    pub fn gamma_correct(&self) -> Self {
        Self {
            red: gamma_correct(self.red),
            green: gamma_correct(self.green),
            bleu: gamma_correct(self.bleu),
        }
    }
}

use core::ops::Mul;

/// Implement the Trait Mul for Color. This make it possible to multiply a Color by a f32 to change the vibration of the Color.
/// # Arguments
/// * `rhs` : f32 value
/// # Returns
/// * `Color` : new Color with the new value
impl Mul<f32> for Color {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self {
        let red_f = (self.red as f32) * rhs;
        let green_f = (self.green as f32) * rhs;
        let bleu_f = (self.bleu as f32) * rhs;

        Self {
            red: red_f.clamp(0.0, 255.0).round() as u8,
            green: green_f.clamp(0.0, 255.0).round() as u8,
            bleu: bleu_f.clamp(0.0, 255.0).round() as u8,
        }
    }
}

use core::ops::Div;

/// Implement the Trait Div for Color. This make it possible to divide a Color by a f32 to change the vibration of the Color.
/// # Arguments
/// * `rhs` : f32 value
/// # Returns
/// * `Color` : new Color with the new value
impl Div<f32> for Color {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        // multiply Color by the inverse of the argument
        self * (1.0 / rhs)
    }
}

#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct Image([Color; 64]);

/// Represent the size of a row of the Image
/// Since the image is 8x8, the size of a row is 8 led as well the size of a column
const ROW_SIZE: usize = 8;

/// Implementation of the Image struct
impl Image {
    /// Create an Image filled with the same Color
    /// # Arguments
    /// * `color` : Color to fill the Image with
    /// # Returns
    /// * `Image` : new Image
    pub const fn new_solid(color: Color) -> Self {
        Self([color; 64])
    }

    /// Get a row of the Image as a slice
    /// # Arguments
    /// * `row` : row number [1, 8]
    /// # Returns
    /// * `&[Color]` : slice of the row
    pub fn row(&self, row: usize) -> &[Color] {
        let start = (row - 1) * ROW_SIZE;
        let end = row * ROW_SIZE;
        &self.0[start..end]
    }

    /// Create a gradient Image
    /// # Arguments
    /// * `color` : Color to fill the Image
    /// # Returns
    /// * `Image` : new Image with the gradient
    pub fn gradient(color: Color) -> Self {
        let mut im: Self = Self::default();
        for row in 1..=ROW_SIZE {
            for col in 1..=ROW_SIZE {
                let div = (1 + row * row + col) as f32;
                im[(row, col)] = color / div;
            }
        }
        im
    }

    pub fn my_gradient(color: Color) -> Self {
        let mut im: Self = Self::default();
        let mut div = 1.0;
        for row in 1..=ROW_SIZE {
            for col in 1..=ROW_SIZE {
                im[(row, col)] = color / div;
            }
            div += (row * row * row) as f32;
        }
        im
    }
}

use core::ops::Index;

/// Implement the Trait default for Image
impl Default for Image {
    /// Create an Image filled with the default Color
    fn default() -> Self {
        Self::new_solid(Color::default())
    }
}

/// Implement the Trait Index for Image
/// image(row, column)
impl Index<(usize, usize)> for Image {
    type Output = Color;
    fn index(&self, index: (usize, usize)) -> &Self::Output {
        // index = (row - 1) * 8 led + column -1
        &self.0[(index.0 - 1) * ROW_SIZE + index.1 - 1]
    }
}

use core::ops::IndexMut;
/// Implement the Trait IndexMut for Image
impl IndexMut<(usize, usize)> for Image {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        &mut self.0[(index.0 - 1) * ROW_SIZE + index.1 - 1]
    }
}

use core::convert::AsRef;

/// Implement the Trait AsRef for Image
impl AsRef<[u8; 192]> for Image {
    fn as_ref(&self) -> &[u8; 192] {
        unsafe { core::mem::transmute::<&Self, &[u8; 192]>(self) }
    }
}

use core::convert::AsMut;

/// Implement the Trait AsMut for Image
impl AsMut<[u8; 192]> for Image {
    fn as_mut(&mut self) -> &mut [u8; 192] {
        unsafe { core::mem::transmute::<&mut Self, &mut [u8; 192]>(self) }
    }
}
