use sdl2::rect::Point;

pub type Mass = f64;

#[derive(Clone)]
#[allow(dead_code)]
pub struct Velocity(pub f64, pub f64);
//                  x: f64   y: f64

#[derive(Clone)]
#[allow(dead_code)]
pub struct Position(pub f64, pub f64);
//                  x: f64   y: f64

pub type Distens = f64;
pub type Rad = f64;

impl Position {
    #[allow(dead_code)]
    pub fn distens_to(&self, other: &Position) -> Distens {
        (((self.0 - other.0) * (self.0 - other.0)) + ((self.1 - other.1) * (self.1 - other.1)))
            .sqrt()
    }

    #[allow(dead_code)]
    pub fn direction_to(&self, other: &Position) -> Rad {
        (self.0 - other.0) / (self.1 - other.1).tan()
    }
}

impl Into<Point> for Position {
    fn into(self) -> Point {
        Point::new(self.0 as i32, self.1 as i32)
    }
}
