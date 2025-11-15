use super::*;

#[derive(Clone, Copy, Debug)]
pub struct AABB {
    pub min: Vec3,
    pub max: Vec3,
}

impl AABB {
    pub fn new(min: Vec3, max: Vec3) -> AABB {
        AABB { min, max }
    }

    pub fn width(&self) -> f64 {
        self.max.x - self.min.x
    }

    pub fn depth(&self) -> f64 {
        self.max.y - self.min.y
    }

    pub fn height(&self) -> f64 {
        self.max.z - self.min.z
    }

    pub fn z_slice(&self, z: f64) -> AABB {
        AABB {
            min: Vec3::new(self.min.x, self.min.y, z),
            max: Vec3::new(self.max.x, self.max.y, z),
        }
    }
}

pub trait Boundable {
    fn aabb(&self) -> AABB;
}

impl Boundable for Vec<Line> {
    fn aabb(&self) -> AABB {
        let mut min = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut max = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

        for line in self {
            min = min.min(&line.start);
            min = min.min(&line.end);
            max = max.max(&line.start);
            max = max.max(&line.end);
        }

        AABB::new(min, max)
    }
}