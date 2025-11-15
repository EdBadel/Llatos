use core::f64;
use std::fmt::Debug;

use super::*;

#[derive(Copy, Clone, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Line {
    pub start: Vec3,
    pub end: Vec3,
}

pub trait Pathable {
    fn start(&self) -> Vec3;
    fn end(&self) -> Vec3;
    fn reverse(&self) -> Self;
    fn points(&self) -> Vec<Vec3>;
}

impl Pathable for Line {
    fn start(&self) -> Vec3 {
        self.start
    }

    fn end(&self) -> Vec3 {
        self.end
    }

     fn reverse(&self) -> Line {
        Line::new(self.end, self.start)
    }

    fn points(&self) -> Vec<Vec3> {
        vec![self.start, self.end]
    }
}

impl Line {
    pub fn new(start: Vec3, end: Vec3) -> Line {
        Line { start, end }
    }

    // Returns a stable orientation of the line, works by checking (in order) if there are differences in x, y, or z
    // Once it finds a difference, it returns the line with the smaller value first
    pub fn to_stable_orientation(&self) -> Line {
        if self.start.x != self.end.x {
            if self.start.x < self.end.x {
                return *self;
            } else {
                return Line::new(self.end, self.start);
            }
        } else if self.start.y != self.end.y {
            if self.start.y < self.end.y {
                return *self;
            } else {
                return Line::new(self.end, self.start);
            }
        } else {
            if self.start.z < self.end.z {
                return *self;
            } else {
                return Line::new(self.end, self.start);
            }
        }
    }

    pub fn to_f32_bytes(&self) -> [f32; 6] {
        [
            self.start.x as f32,
            self.start.y as f32,
            self.start.z as f32,
            self.end.x as f32,
            self.end.y as f32,
            self.end.z as f32,
        ]
    }

    pub fn length(&self) -> f64 {
        (self.end - self.start).length()
    }

    pub fn length_squared(&self) -> f64 {
        (self.end - self.start).length_squared()
    }

    pub fn delta_x(&self) -> f64 {
        self.end.x - self.start.x
    }

    pub fn delta_y(&self) -> f64 {
        self.end.y - self.start.y
    }

    pub fn delta_z(&self) -> f64 {
        self.end.z - self.start.z
    }

    pub fn direction(&self) -> Vec3 {
        (self.end - self.start).normalize()
    }


    pub fn point(&self, t: f64) -> Vec3 {
        self.start + (self.end - self.start) * t
    }

    pub fn intersection(&self, other: &Line) -> Option<(Vec3, f64)> {
        let p = self.start;
        let q = other.start;
        let r = self.end - self.start;
        let s = other.end - other.start;
    
        let r_cross_s = r.cross(s);
        let q_minus_p = q - p;
    
        // Check if lines are parallel (or nearly parallel)
        if r_cross_s.length_squared() < 1e-8 {
            return None;
        }
    
        let t = q_minus_p.cross(s).dot(r_cross_s) / r_cross_s.length_squared();
        let u = q_minus_p.cross(r).dot(r_cross_s) / r_cross_s.length_squared();
    
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            return Some((p + r * t, t));
        }
    
        None
    }

    pub fn offset(&self, start_normal: Vec3, end_normal: Vec3, offset: f64) -> Option<Line>{
        let dir = self.direction();

        let start_offset_dist = offset / ( start_normal.angle_between(&dir)).sin();
        let end_offset_dist = offset / ( end_normal.angle_between(&dir)).sin();

        if(start_offset_dist.is_nan() || end_offset_dist.is_nan()) {
            return None;
        }

        return Some(Line::new(self.start + start_normal * start_offset_dist, self.end + end_normal * end_offset_dist));


    }
    
    /// Returns true if the other line extends this line's end point
    pub fn extends(&self, other: &Line) -> Option<LinePoint> {
        if self.end == other.start {
            return Some(LinePoint::Start);
        } else if self.end == other.end {
            return Some(LinePoint::End);
        }
        None
    }

    pub fn parallel(&self, other: &Line) -> bool {
        return true;
        let cross = (self.end - self.start).cross(other.end - other.start);
        cross.length_squared() < 0.1
    }

    /// Assumes lines are parallel
    pub fn try_merge(&mut self, other: &Line) -> bool {
        if self.end == other.start {
            self.end = other.end;
            return true;
        } else if self.end == other.end {
            self.end = other.start;
            return true;
        } else if self.start == other.start {
            self.start = other.end;
            return true;
        } else if self.start == other.end {
            self.start = other.start;
            return true;
        }
        false
    }

    pub fn dist_to_point(&self, point: &Vec3) -> f64 {
        let l2 = self.length_squared();
        if l2 == 0. {
            return (*point - self.start).length();
        }

        let t = ((*point - self.start).dot(self.end - self.start)) / l2;
        if t < 0. {
            return (*point - self.start).length();
        } else if t > 1. {
            return (*point - self.end).length();
        }

        let projection = self.start + (self.end - self.start) * t;
        (*point - projection).length()
    }
}


impl Debug for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:?}, {:?})", self.start, self.end)
    }
}

pub enum LinePoint {
    Start,
    End,
}