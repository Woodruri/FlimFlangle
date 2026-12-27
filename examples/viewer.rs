use macroquad::input::KeyCode::P;
use macroquad::prelude::*;
use flimflangle::sim::Sim;
use flimflangle::voxels::VoxelGrid;

const GRID_SIZE_X: usize = 8;
const GRID_SIZE_Y: usize = 8;
const GRID_SIZE_Z: usize = 8;

#[macroquad::main("Viewer")]
async fn main() {

	let mut sim = Sim::new();
	let mut grid = VoxelGrid::new(GRID_SIZE_X, GRID_SIZE_Y, GRID_SIZE_Z);
	grid.remove(7, 7, 7);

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

		// check each voxel
		for slot in 0..grid.slot_count() {
			
			let (x,y,z) = grid.position(slot);
			if grid.is_filled(x, y, z) {
				// the .25 scale is because of the way it is (each voxel is .25 meter)
				let pos = vec3(x as f32, y as f32, z as f32) * 0.25;
				draw_cube_wires(pos, vec3(2.0, 1.5, 2.0), PINK);
			}
		}

		// self-explanatory
		next_frame().await
	}
}