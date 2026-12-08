use crate::{
    WINDOW_FRAME_X, WINDOW_FRAME_Y,
    world::{
        OwnedEntity, World,
        model::{Mass, Position, Velocity},
        system::{position::position_update_by_velocity, velocity::velocity_update},
    },
};

pub mod position;
pub mod velocity;

const N_OF_BODYS: usize = 10_000;

pub fn word_init(ecs: World) -> World {
    let mut ecs = ecs;
    ecs.position.add_mut_system(position_update_by_velocity);
    ecs.velocity.add_mut_system(velocity_update);

    let mass: Mass = 1.0;

    for _ in 0..N_OF_BODYS {
        let pos_x: f64 = rand::random_range(100.0..(WINDOW_FRAME_X as f64 - 100.0));
        let pos_y: f64 = rand::random_range(100.0..(WINDOW_FRAME_Y as f64 - 100.0));

        let vel_x: f64 = rand::random_range(0.0..=1.0);
        let vel_y: f64 = rand::random_range(0.0..=1.0);

        ecs.spawn_entity(OwnedEntity {
            mass: mass,
            position: Position(pos_x, pos_y),
            velocity: Velocity(vel_x, vel_y),
        });
    }

    ecs
}

pub fn render(ecs: &World) {}
