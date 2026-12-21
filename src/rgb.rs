#[derive(Debug)]
pub struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

#[allow(unused)]
impl Rgb {
    pub const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };
    pub const ORANGE: Rgb = Rgb {
        r: 255,
        g: 165,
        b: 0,
    };
    pub const YELLOW: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 0,
    };
    pub const GREEN: Rgb = Rgb { r: 0, g: 255, b: 0 };
    pub const CYAN: Rgb = Rgb {
        r: 0,
        g: 255,
        b: 255,
    };
    pub const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };
    pub const PURPLE: Rgb = Rgb {
        r: 128,
        g: 0,
        b: 128,
    };
    pub const WHITE: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 255,
    };

    pub fn new(r: u8, g: u8, b: u8) -> Self {
        return Self { r, g, b };
    }

    pub fn to_bytes(&self) -> [u8; 3] {
        return [self.r, self.g, self.b];
    }
}
