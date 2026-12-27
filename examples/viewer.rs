use macroquad::prelude::*;
use flimflangle::sim::Sim;
use flimflangle::voxels::VoxelGrid;

/*******************************************************************************
 * CONSTS
 *******************************************************************************/
// grid stuff
 const GRID_SIZE_X: usize = 8;
const GRID_SIZE_Y: usize = 8;
const GRID_SIZE_Z: usize = 8;
const VOXEL_SIZE: f32 = 0.25;
const VOXEL_BLOCK_SIZE: Vec3 = vec3(VOXEL_SIZE, VOXEL_SIZE, VOXEL_SIZE);

// camera stuff
const CAMERA_POS: Vec3 = vec3(8.0, 8.0, 8.0);
const CAMERA_TARGET: Vec3 = vec3(0., 0., 0.);
const CAMERA_UP: Vec3 = vec3(0., 1., 0.);

/*******************************************************************************
 * MAIN
 *******************************************************************************/

#[macroquad::main("Viewer")]
async fn main() {

	let mut sim = Sim::new();
	let mut grid = VoxelGrid::new(GRID_SIZE_X, GRID_SIZE_Y, GRID_SIZE_Z);
	grid.remove(7, 7, 7);
	let camera = Camera3D {
			position: CAMERA_POS,
			target: CAMERA_TARGET,
			up: CAMERA_UP,
			..Default::default()};

	loop {
		// progress physics one step
		sim.step();

		if is_mouse_button_pressed(MouseButton::Left) {
			let (start, direction) = mouse_ray(&camera);
			println!("{start} {direction}")
		}

		// doesn't change
		clear_background(BLACK);
		set_camera(&camera);
		draw_grid(32, 1.0, GRAY, ORANGE);

		// check each voxel
		for slot in 0..grid.slot_count() {
			
			let (x,y,z) = grid.position(slot);
			if grid.is_filled(x, y, z) {
				let pos = vec3(x as f32, y as f32, z as f32) * VOXEL_SIZE;
				draw_cube(pos, VOXEL_BLOCK_SIZE, None, PINK);
				draw_cube_wires(pos, VOXEL_BLOCK_SIZE, BLACK);
			}
		}

		// self-explanatory
		next_frame().await
	}
}

// takes mouse mouse position on the screen and returns 2 vec3s. 
// first one contains 
fn mouse_ray(camera: &Camera3D) -> (Vec3, Vec3) {
	// get mouse position
	let (mouse_x, mouse_y) = mouse_position();

	// convert mouse pos into -1.0 - 1.0 scale from pixel position
	let cam_x = (mouse_x / screen_width() * 2.0) - 1.0; 
	// y is flipped because pixels count down from the top on the screen on mouse_position
	let cam_y = 1.0 - (mouse_y / screen_height() * 2.0); 

	// finds the furthest visible point under the cursor
	let far_pos = camera.matrix().inverse().project_point3(vec3(cam_x,cam_y,1.0));

	(camera.position, (far_pos - camera.position).normalize())
}