#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_f32(r: f32, g: f32, b: f32) -> Self {
        Self::from_rgba_f32(r, g, b, 1.0)
    }

    pub fn from_rgba_f32(r: f32, g: f32, b: f32, a: f32) -> Self {
        fn channel(value: f32) -> u8 {
            if !value.is_finite() {
                0
            } else {
                (value.clamp(0.0, 1.0) * 255.0).round() as u8
            }
        }

        Self::from_rgba(channel(r), channel(g), channel(b), channel(a))
    }

    pub fn from_rgba_f64(r: f64, g: f64, b: f64, a: f64) -> Self {
        fn channel(value: f64) -> u8 {
            if !value.is_finite() {
                0
            } else {
                (value.clamp(0.0, 1.0) * 255.0).round() as u8
            }
        }

        Self::from_rgba(channel(r), channel(g), channel(b), channel(a))
    }

    pub fn from_hex(hex: &str) -> anyhow::Result<Color> {
        let hex = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            anyhow::bail!("invalid hex color: #{hex}");
        }

        let bytes = match hex.len() {
            3 | 4 => {
                let mut expanded = String::with_capacity(hex.len() * 2);
                for digit in hex.chars() {
                    expanded.push(digit);
                    expanded.push(digit);
                }
                expanded
            }
            6 | 8 => hex.to_owned(),
            _ => anyhow::bail!("hex color must contain 3, 4, 6, or 8 digits"),
        };

        let r = u8::from_str_radix(&bytes[0..2], 16)?;
        let g = u8::from_str_radix(&bytes[2..4], 16)?;
        let b = u8::from_str_radix(&bytes[4..6], 16)?;
        let a = if bytes.len() == 8 {
            u8::from_str_radix(&bytes[6..8], 16)?
        } else {
            255
        };

        Ok(Self::from_rgba(r, g, b, a))
    }

    pub const fn as_array(&self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub const fn rgb_array(&self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    pub fn to_rgba_f32(&self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        ]
    }

    pub fn to_rgba_f64(&self) -> [f64; 4] {
        [
            self.r as f64 / 255.0,
            self.g as f64 / 255.0,
            self.b as f64 / 255.0,
            self.a as f64 / 255.0,
        ]
    }

    pub fn to_linear_srgb(&self) -> [f32; 4] {
        fn channel(encoded: u8) -> f32 {
            let value = encoded as f32 / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        }

        [
            channel(self.r),
            channel(self.g),
            channel(self.b),
            self.a as f32 / 255.0,
        ]
    }

    pub const fn with_alpha(mut self, alpha: u8) -> Self {
        self.a = alpha;
        self
    }

    pub fn opaque(self) -> Self {
        self.with_alpha(255)
    }

    pub fn lerp(self, target: Self, amount: f32) -> Self {
        let amount = amount.clamp(0.0, 1.0);
        let channel = |from: u8, to: u8| {
            (from as f32 + (to as f32 - from as f32) * amount)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self::from_rgba(
            channel(self.r, target.r),
            channel(self.g, target.g),
            channel(self.b, target.b),
            channel(self.a, target.a),
        )
    }

    pub const TRANSPARENT: Self = Self::from_rgba(0, 0, 0, 0);
    pub const WHITE: Self = Self::from_rgb(255, 255, 255);
    pub const BLACK: Self = Self::from_rgb(0, 0, 0);
    pub const RED: Self = Self::from_rgb(255, 0, 0);
    pub const GREEN: Self = Self::from_rgb(0, 255, 0);
    pub const BLUE: Self = Self::from_rgb(0, 0, 255);
    pub const YELLOW: Self = Self::from_rgb(255, 255, 0);
    pub const CYAN: Self = Self::from_rgb(0, 255, 255);
    pub const MAGENTA: Self = Self::from_rgb(255, 0, 255);
}

impl From<Color> for wgpu::Color {
    fn from(color: Color) -> Self {
        let [r, g, b, a] = color.to_linear_srgb();
        Self {
            r: r as f64,
            g: g as f64,
            b: b as f64,
            a: a as f64,
        }
    }
}
impl From<wgpu::Color> for Color {
    fn from(color: wgpu::Color) -> Self {
        Self::from_rgba_f64(color.r, color.g, color.b, color.a)
    }
}

impl From<[u8; 3]> for Color {
    fn from([r, g, b]: [u8; 3]) -> Self {
        Self::from_rgb(r, g, b)
    }
}

impl From<[u8; 4]> for Color {
    fn from([r, g, b, a]: [u8; 4]) -> Self {
        Self::from_rgba(r, g, b, a)
    }
}

impl From<(u8, u8, u8)> for Color {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Self::from_rgb(r, g, b)
    }
}

impl From<(u8, u8, u8, u8)> for Color {
    fn from((r, g, b, a): (u8, u8, u8, u8)) -> Self {
        Self::from_rgba(r, g, b, a)
    }
}

impl From<Color> for [u8; 4] {
    fn from(color: Color) -> Self {
        color.as_array()
    }
}

#[cfg(test)]
mod tests {
    use super::Color;

    #[test]
    fn parses_rgb_rgba_and_short_hex_colors() {
        assert_eq!(
            Color::from_hex("#09F").unwrap(),
            Color::from_rgb(0, 153, 255)
        );
        assert_eq!(
            Color::from_hex("#0f08").unwrap(),
            Color::from_rgba(0, 255, 0, 136)
        );
        assert_eq!(
            Color::from_hex("ff000080").unwrap(),
            Color::from_rgba(255, 0, 0, 128)
        );
        assert!(Color::from_hex("#12").is_err());
        assert!(Color::from_hex("#GG0000").is_err());
    }

    #[test]
    fn normalized_construction_clamps_values() {
        assert_eq!(
            Color::from_rgba_f32(-1.0, 0.5, 2.0, 1.0),
            Color::from_rgba(0, 128, 255, 255)
        );
        assert_eq!(Color::from_rgba_f64(f64::NAN, 1.0, 0.0, 0.25).r, 0);
    }

    #[test]
    fn alpha_and_lerp_preserve_rgba() {
        assert_eq!(Color::RED.with_alpha(128).a, 128);
        assert_eq!(
            Color::BLACK.lerp(Color::WHITE, 0.5),
            Color::from_rgb(128, 128, 128)
        );
        assert_eq!(<[u8; 4]>::from(Color::GREEN), [0, 255, 0, 255]);
    }

    #[test]
    fn converts_srgb_channels_to_linear_for_gpu_output() {
        let linear = Color::from_rgb(30, 30, 34).to_linear_srgb();
        assert!(linear[0] < 30.0 / 255.0);
        assert!(linear[1] < 30.0 / 255.0);
        assert!(linear[2] < 34.0 / 255.0);
        assert_eq!(linear[3], 1.0);
    }
}
