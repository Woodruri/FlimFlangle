use macroquad::prelude::*;
use flimflangle::sim::Sim;

#[macroquad::main("Viewer")]
async fn main() {

	let mut sim = Sim::new();



	loop {
		// progress physics one step
		sim.step();

		// doesn't change
		clear_background(BLACK);
		set_camera(&Camera3D {
			position: vec3(8.0, 8.0, 8.0),
			target: vec3(0., 0., 0.),
			up: vec3(0., 1., 0.),
			..Default::default()
		});
		draw_grid(32, 1.0, GRAY, ORANGE);


		// does change
		let box_pos = sim.positions()[1];
		draw_cube_wires(vec3(box_pos.x,box_pos.y, box_pos.z), vec3(2.0, 1.5, 2.0), PINK);


		// self-explanatory
		next_frame().await
	}
}