use sdl2::{
    event::Event,
    keyboard::Keycode,
    pixels::Color,
    rect::{Point, Rect},
    render::{Canvas, RendererContext},
    video::{Window, WindowContext},
};

use crate::world::{World, model::Position, system::word_init};

pub mod world;

const WINDOW_FRAME_X: u32 = 1000;
const WINDOW_FRAME_Y: u32 = 1000;

// HACK --- ezt nagyon nem kéne így csinálni de tényleg
static mut CANVAS: Option<*mut Canvas<Window>> = None;

fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("n_body demo", WINDOW_FRAME_X, WINDOW_FRAME_Y)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();

    let mut world: World = World::init_with(word_init);

    // HACK --- ezt nagyon nem kéne így csinálni de tényleg
    unsafe {
        CANVAS = Some(&mut canvas);
    }

    canvas.set_draw_color(Color::RGB(0, 255, 255));
    canvas.clear();
    canvas.present();
    let mut event_pump = sdl_context.event_pump().unwrap();
    'running: loop {
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        canvas.fill_rect(Rect::new(500, 500, 1, 1));
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }
        world = world.tick();

        //::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}
