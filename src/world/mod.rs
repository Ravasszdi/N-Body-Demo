use ouroboros_ecs::Component_Builder;
use ouroboros_ecs::Ecs_builder;
use ouroboros_ecs::System_Builder;

use crate::world::model::{Mass, Position, Velocity};

pub mod model;
pub mod system;

//const GRAVITATIONAL_CONSTANT: f64 = 6.6743015 * 10.0_f64.powi(-11);

#[macro_export]
macro_rules! GRAVITATIONAL_CONSTANT {
    () => {
        //6.6743015f64 * 10.0_f64.powi(-11)
        6.6743015f64 * 10.0_f64.powi(-9)
    };
}

const STATIC_DELTA: f64 = 0.1;

Ecs_builder! {
    Components World {
        mass: Mass,
        position: Position,
        velocity: Velocity
    }
}
