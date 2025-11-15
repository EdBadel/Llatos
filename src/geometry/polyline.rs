use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct PolyLine {
    pub points: Vec<Vec3>,
}


#[derive(Clone, Debug, PartialEq)]
pub struct NormalPolyLine {
    pub points: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    // pub length: f64,
}

pub trait Lineable {
    fn to_lines(&self) -> Vec<Line>;
}

impl PolyLine {
    pub fn new(points: Vec<Vec3>) -> Self {
        Self { points }
    }



    pub fn extend(&mut self, other: PolyLine) {
        self.points.extend(other.points);
    }

    pub fn try_join<T: Pathable>(&mut self, other: &T) -> bool {
        if self.end() == other.start() {
            self.points.extend(other.points()[1..].iter());
            return true;
        }

        if self.start() == other.end() {
            let mut temp = other.points();
            temp.extend(self.points[1..].iter());
            self.points = temp;
            return true;
        }

        if self.end() == other.end() {
            return self.try_join(&other.reverse());
        }

        if self.start() == other.start() {
            return self.try_join(&other.reverse());
        }

        false
    }

    pub fn simplify(&mut self, tolerance: f64) {
        if self.points.len() <= 3 {
            return;
        }

        let mut i = 1;
        while i < self.points.len() - 2 {
            let before = self.points[i - 1];
            let current = self.points[i];
            let after = self.points[i + 1];

            if (current - before).cross(after - current).length() < tolerance {
                self.points.remove(i);
            } else {
                i += 1;
            }
        }
        // let mut new_points = vec![self.points[0]];
        // let mut last = self.points[0];

        // new_points.push(self.points[self.points.len() - 1]);
        // self.points = new_points;
    }
    
    pub fn offset(&self, offset: f64, normals: &Vec<Vec3>) -> PolyLine {
        let mut new_points = Vec::new();

        // We have to check if each line segment "flips", which means the first
        // one has to be 
        let lines: Vec<Line> = self.to_lines().iter().enumerate().filter_map(|(i, line)| {
            let origial_dir = line.end - line.start;
            let new_line = line.offset(normals[i], normals[i+1], offset)?;
            let new_line_dir = new_line.end - new_line.start;

            if(origial_dir.dot(new_line_dir) < 0.0) {
                return None;
            }
            return Some(new_line);
        }).collect();

        for line in &lines {
            new_points.push(line.start);
        }
        if lines.len() > 0 {
            new_points.push(lines[lines.len() - 1].end);
        }

        return PolyLine::new(new_points);
    }

    pub fn aabb(&self) -> AABB {
        let mut min = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut max = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

        for point in &self.points {
            min.x = min.x.min(point.x);
            min.y = min.y.min(point.y);
            min.z = min.z.min(point.z);
            max.x = max.x.max(point.x);
            max.y = max.y.max(point.y);
            max.z = max.z.max(point.z);
        }

        AABB::new(min, max)
    }
}

impl Lineable for PolyLine {
    fn to_lines(&self) -> Vec<super::Line> {
        if self.points.len() < 2 {
            return Vec::new();
        }

        let mut lines = Vec::new();
        for i in 0..self.points.len() - 1 {
            if(self.points[i] == self.points[i + 1]) {
                continue;
            }

            lines.push(super::Line::new(self.points[i], self.points[i + 1]));
        }
        lines
    }
}

impl NormalPolyLine {
    pub fn simplify(&mut self, tolerance: f64) -> Vec<usize> {
        if self.points.len() <= 3 {
            return vec![];
        }

        let mut removed = vec![];

        let mut i = 1;
        while i < self.points.len() - 2 {
            let before = self.points[i - 1];
            let current = self.points[i];
            let after = self.points[i + 1];

            if (current - before).cross(after - current).length() < tolerance {
                removed.push(i + removed.len());
                self.points.remove(i);
                self.normal.remove(i);
            } else {
                i += 1;
            }
        }

        return  removed;
    }

    pub fn offset_lines(&self, offset: f64) -> Vec<Line> {

        // We have to check if each line segment "flips", which means the first
        // one has to be 
        let lines: Vec<Line> = self.to_lines().iter().enumerate().filter_map(|(i, line)| {
            let origial_dir = line.end - line.start;
            let new_line = line.offset(self.normal[i], self.normal[i+1], offset)?;
            let new_line_dir = new_line.end - new_line.start;

            if(origial_dir.dot(new_line_dir) < 0.0) {
                return None;
            }
            return Some(new_line);
        }).collect();

        return lines;
    }

    pub fn to_polyline(&self) -> PolyLine {
        PolyLine::new(self.points.clone())
    }

    pub fn split_at_indexes(&self, indexes: Vec<usize>) -> Vec<NormalPolyLine> {
        let mut result = Vec::new();
        let mut start = 0;
        for i in indexes {
            result.push(NormalPolyLine {
                points: self.points[start..i].to_vec(),
                normal: self.normal[start..i].to_vec(),
            });
            start = i + 1;
        }
              
        result.push(NormalPolyLine {
            points: self.points[start..].to_vec(),
            normal: self.normal[start..].to_vec(),
        });

        return result;
    }
}

impl Lineable for NormalPolyLine {
    fn to_lines(&self) -> Vec<Line> {
        if self.points.len() < 2 {
            return Vec::new();
        }

        let mut lines = Vec::new();
        for i in 0..self.points.len() - 1 {
            if(self.points[i] == self.points[i + 1]) {
                continue;
            }

            lines.push(Line::new(self.points[i], self.points[i + 1]));
        }
        lines
    }

}

impl Pathable for PolyLine {
    fn start(&self) -> Vec3 {
        self.points[0]
    }
    fn end(&self) -> Vec3 {
        self.points[self.points.len() - 1]
    }
    fn reverse(&self) -> Self {
        Self {
            points: self.points.iter().rev().copied().collect(),
        }
    }
    fn points(&self) -> Vec<Vec3> {
        self.points.clone()
    }
}