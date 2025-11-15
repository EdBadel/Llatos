use super::{Line, Vec3};

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Triangle(pub Vec3, pub Vec3, pub Vec3);

impl Triangle {
    pub fn normal(&self) -> Vec3 {
        let u = self.1 - self.0;
        let v = self.2 - self.0;
        let normal = Vec3::new(
            u.y * v.z - u.z * v.y,
            u.z * v.x - u.x * v.z,
            u.x * v.y - u.y * v.x,
        );
        normal
    }

    pub fn sides(&self) -> [Vec3; 3] {
        [self.1 - self.0, self.2 - self.1, self.0 - self.2]
    }

    pub fn lines(&self) -> [Line; 3] {
        [
            Line::new(self.0, self.1),
            Line::new(self.1, self.2),
            Line::new(self.2, self.0),
        ]
    }

    pub fn min_z(&self) -> f64 {
        self.0.z.min(self.1.z).min(self.2.z) 
        // f64::MIN
    }

    pub fn max_z(&self) -> f64 {
        self.0.z.max(self.1.z).max(self.2.z) 
        // f64::MAX
    }

    pub fn min(&self, func: impl Fn(Vec3) -> f64) -> f64 {
        func(self.0)
            .min(func(self.1))
            .min(func(self.2))
    }

    pub fn max(&self, func: impl Fn(Vec3) -> f64) -> f64 {
        func(self.0)
            .max(func(self.1))
            .max(func(self.2))
    }
}
