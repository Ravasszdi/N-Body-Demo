use std::f64::consts::PI;

use sdl2::rect::Point;

pub type Mass = f64;
pub type Distens = f64;
pub type Rad = f64;

#[derive(Clone)]
pub struct Velocity(pub f64, pub f64);
//                  x: f64   y: f64

#[derive(Clone)]
pub struct Position(pub f64, pub f64);
//                  x: f64   y: f64

impl Position {
    pub fn distens_to(&self, other: &Position) -> Distens {
        let x = self.0 - other.0;
        let y = self.1 - other.1;
        ((x * x) + (y * y)).sqrt()
    }

    pub fn direction_to(&self, other: &Position) -> Rad {
        let da = self.0 - other.0;
        let db = self.1 - other.1;

        let alpha = (db / da).atan();
        println!("szög: {}", alpha);
        debug_assert!(
            alpha <= PI && alpha >= -PI,
            "A radián nem lehet 2-nél nagyobb vagy 0-nál kisseb!"
        );
        alpha
    }
}

impl Into<Point> for Position {
    fn into(self) -> Point {
        Point::new(self.0 as i32, self.1 as i32)
    }
}
