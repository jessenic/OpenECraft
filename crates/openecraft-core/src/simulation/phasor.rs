//! Voltages and currents as complex numbers: the value of a direct quantity, the
//! root mean square value and the phase of an alternating one.

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Phasor {
    pub re: f64,
    pub im: f64,
}

impl Phasor {
    pub const ZERO: Phasor = Phasor { re: 0.0, im: 0.0 };

    pub const fn new(re: f64, im: f64) -> Phasor {
        Phasor { re, im }
    }

    pub const fn real(re: f64) -> Phasor {
        Phasor { re, im: 0.0 }
    }

    /// Magnitude and angle in degrees.
    pub fn polar(magnitude: f64, degrees: f64) -> Phasor {
        let a = degrees.to_radians();
        Phasor { re: magnitude * a.cos(), im: magnitude * a.sin() }
    }

    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// Angle in degrees, -180 to 180.
    pub fn angle(self) -> f64 {
        self.im.atan2(self.re).to_degrees()
    }

    pub fn conj(self) -> Phasor {
        Phasor { re: self.re, im: -self.im }
    }

    pub fn recip(self) -> Phasor {
        let d = self.re * self.re + self.im * self.im;
        Phasor { re: self.re / d, im: -self.im / d }
    }

    pub fn is_zero(self) -> bool {
        self.re == 0.0 && self.im == 0.0
    }
}

impl Add for Phasor {
    type Output = Phasor;
    fn add(self, o: Phasor) -> Phasor {
        Phasor { re: self.re + o.re, im: self.im + o.im }
    }
}

impl Sub for Phasor {
    type Output = Phasor;
    fn sub(self, o: Phasor) -> Phasor {
        Phasor { re: self.re - o.re, im: self.im - o.im }
    }
}

impl Mul for Phasor {
    type Output = Phasor;
    fn mul(self, o: Phasor) -> Phasor {
        Phasor { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }
}

impl Mul<f64> for Phasor {
    type Output = Phasor;
    fn mul(self, k: f64) -> Phasor {
        Phasor { re: self.re * k, im: self.im * k }
    }
}

impl Div for Phasor {
    type Output = Phasor;
    fn div(self, o: Phasor) -> Phasor {
        let d = o.re * o.re + o.im * o.im;
        Phasor { re: (self.re * o.re + self.im * o.im) / d, im: (self.im * o.re - self.re * o.im) / d }
    }
}

impl Neg for Phasor {
    type Output = Phasor;
    fn neg(self) -> Phasor {
        Phasor { re: -self.re, im: -self.im }
    }
}

impl AddAssign for Phasor {
    fn add_assign(&mut self, o: Phasor) {
        *self = *self + o;
    }
}

impl SubAssign for Phasor {
    fn sub_assign(&mut self, o: Phasor) {
        *self = *self - o;
    }
}
