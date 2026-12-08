use sdl2::{pixels::Color, render::Canvas, video::Window};

use crate::{
    CANVAS, WINDOW_FRAME_X, WINDOW_FRAME_Y,
    world::{
        OwnedEntity, World,
        model::{Mass, Position, Velocity},
        system::{position::position_update_by_velocity, velocity::velocity_update},
    },
};

pub mod position;
pub mod velocity;

const N_OF_BODYS: usize = 1;

pub fn word_init(ecs: World) -> World {
    let mut ecs = ecs;
    ecs.position.add_mut_system(position_update_by_velocity);
    ecs.velocity.add_mut_system(velocity_update);
    ecs.add_void_system(render);

    ecs.spawn_entity(OwnedEntity {
        mass: 1_000_000.0,
        position: Position((WINDOW_FRAME_X / 2) as f64, (WINDOW_FRAME_Y / 2) as f64),
        velocity: Velocity(0.0, 0.0),
    });

    for _ in 0..N_OF_BODYS {
        let pos_x: f64 = rand::random_range(100.0..(WINDOW_FRAME_X as f64 - 100.0));
        let pos_y: f64 = rand::random_range(100.0..(WINDOW_FRAME_Y as f64 - 100.0));

        //let vel_x: f64 = rand::random_range(-1.0..=1.0);
        //let vel_y: f64 = rand::random_range(-1.0..=1.0);
        let vel_x: f64 = 0.0;
        let vel_y: f64 = 0.0;

        //let mass: Mass = rand::random_range(1.0..=1.0);
        let mass: Mass = 1.0;
        ecs.spawn_entity(OwnedEntity {
            mass: mass,
            position: Position(pos_x, pos_y),
            velocity: Velocity(vel_x, vel_y),
        });
    }

    println!("Init kész!");

    ecs
}

// HACK --- ezt nagyon nem kéne így csinálni de tényleg
pub fn render(ecs: &World) {
    unsafe {
        let canvas: *mut Canvas<Window> = CANVAS.unwrap();

        (*canvas).set_draw_color(Color::RGB(0, 0, 0));
        (*canvas).clear();

        for id in &ecs.id.component {
            let index = ecs.id_to_index(id).unwrap();
            let mass: Mass = ecs.mass.component[index].clone();
            let position: Position = ecs.position.component[index].clone();
            (*canvas).set_draw_color(Color::RGB(
                255,
                255 - (mass * 20.0) as u8,
                255 - (mass * 20.0) as u8,
            ));
            let res = (*canvas).draw_point(position);
            match res {
                Err(e) => eprintln!("valami hiba {}", e),
                Ok(()) => (),
            }
        }

        (*canvas).present();
    }
}
