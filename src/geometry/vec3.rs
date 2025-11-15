use std::ops::*;

#[derive(
    Clone,
    Copy,
    PartialEq,
    bytemuck::Zeroable,
    bytemuck::Pod,
)]
#[repr(C)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

pub const ORIGIN: Vec3 = Vec3 { x: 0., y: 0., z: 0. };
pub const UP: Vec3 = Vec3 { x: 0., y: 0., z: 1. };
pub const DOWN: Vec3 = Vec3 { x: 0., y:0., z: -1. };
pub const RIGHT: Vec3 = Vec3 { x: 1., y: 0., z: 0. };
pub const LEFT: Vec3 = Vec3 { x: -1., y: 0., z: 0. };
pub const FORWARD: Vec3 = Vec3 { x: 0., y: -1., z: 0. };
pub const BACKWARD: Vec3 = Vec3 { x: 0., y: 1., z: 0. };

//#region Operator Overloads
impl Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl SubAssign for Vec3 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self {
        self * -1.
    }
}

impl Div<f64> for Vec3 {
    type Output = Self;

    fn div(self, rhs: f64) -> Self {
        self * (1.0 / rhs)
    }
}

// impl PartialEq for Vec3 {
//     fn eq(&self, other: &Self) -> bool {
//         // 
//         (self.x - other.x).abs() <= 0.0
//             && (self.y - other.y).abs() <= 0.0
//             && (self.z - other.z).abs() <= 0.0
//     }

//     fn ne(&self, other: &Self) -> bool {
//         !self.eq(other)
//     }
// }
//#endregion

// Vector functions
impl Vec3 {
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }

    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn normalize(self) -> Self {
        self / self.length()
    }

    pub fn lerp(self, other: Self, t: f64) -> Self {
        // if t > 1. {
        //     println!("Big T");
        // }
        self * (1. - t) + other * t
    }

    pub fn dist_sq(&self, other: &Self) -> f64 {
        (*self - *other).length_squared()
    }

    pub fn angle_between(&self, other: &Self) -> f64 {
        (self.dot(*other) / (self.length() * other.length() )).acos()
    }

    pub fn min(&self, other: &Self) -> Self {
        Self {
            x: self.x.min(other.x),
            y: self.y.min(other.y),
            z: self.z.min(other.z),
        }
    }

    pub fn max(&self, other: &Self) -> Self {
        Self {
            x: self.x.max(other.x),
            y: self.y.max(other.y),
            z: self.z.max(other.z),
        }
    }

}

// Display
impl std::fmt::Display for Vec3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl std::fmt::Debug for Vec3 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}


pub fn vec3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

fn test() {
    vec3(1.0, 2.0, 3.) + vec3(0.1, 0.1, 0.1);
}
