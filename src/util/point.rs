use std::ops::{Add, Sub};

#[derive(Debug)]
pub struct Point<T> {
    pub x: T,
    pub y: T
}

pub trait PointTrait: Add<Output = Self> + Sub<Output = Self> + Into<f64> + Copy {

}
impl<T: Add<Output = T> + Sub<Output = T> + Into<f64> + Copy> PointTrait for T {

}

impl<T: PointTrait> Point<T>
{
    pub fn new(x: T, y: T) -> Point<T> {
        Point { x, y }
    }

    pub fn distance(&self, other: &Point<T>) -> f64 {
        let dx: f64 = self.x.into() - other.x.into();
        let dy: f64 = self.y.into() - other.y.into();
        (dx*dx + dy*dy).sqrt()
    }

    pub fn distance_from_origin(&self) -> f64 {
        let x = self.x.into();
        let y = self.y.into();
        (x*x + y*y).sqrt()
    }
}

impl<T: PointTrait> Add for Point<T> {
    type Output = Point<T>;

    fn add(self, rhs: Self) -> Self {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T: PointTrait> Sub for Point<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}