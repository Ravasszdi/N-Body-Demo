use crate::{
    GRAVITATIONAL_CONSTANT,
    world::{
        ID, RawEcs, STATIC_DELTA, Second,
        model::{Distens, Position, Rad, Velocity},
    },
};

pub fn velocity_update(ecs: &RawEcs, _delta: &Second, id: ID) -> Velocity {
    let index = ecs.id_to_index(&id).unwrap();
    let mass = ecs.mass[index];
    let mut v: Velocity = ecs.velocity[index].clone();
    let position: Position = ecs.position[index].clone();

    for other_id in &ecs.id {
        let other_index = ecs.id_to_index(other_id).unwrap();

        let distent: Distens = position.distens_to(&ecs.position[other_index]);
        if distent != 0.0 {
            let direction: Rad = position.direction_to(&ecs.position[other_index]);
            let other_mass = ecs.mass[other_index];

            let f_newton: f64 = GRAVITATIONAL_CONSTANT!() * (mass * other_mass / distent);

            /* !!!! */
            //let a: f64 = f_newton / mass;
            // x
            v.0 += ((f_newton * STATIC_DELTA) / mass) * direction.cos();
            // y
            v.1 += ((f_newton * STATIC_DELTA) / mass) * direction.sin();
        }
    }

    v
}
