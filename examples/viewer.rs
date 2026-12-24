use macroquad::prelude::*;

#[macroquad::main("Viewer")]
async fn main() {


	loop {
		clear_background(BLACK);

		set_camera(&Camera3D {
			position: vec3(8.0, 8.0, 8.0),
			target: vec3(0., 0., 0.),
			up: vec3(0., 1., 0.),
			..Default::default()
		});

		draw_grid(32, 1.0, GRAY, ORANGE);

		draw_cube_wires(vec3(0.0, 2.0, 0.0), vec3(2.0, 1.5, 2.0), PINK);

		next_frame().await
	}
}