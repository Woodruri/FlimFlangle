/*******************************************************************************
 * VOXEL STRUCT
 *******************************************************************************/

#[derive(Clone, Copy)]
pub struct Voxel {
	pub health: u8,
	/*
	TODO: materials and whatever else eventually
	 */
}

/*******************************************************************************
 * VOXELGRID STRUCT
 *******************************************************************************/

pub struct VoxelGrid {
	// number of voxels along that coord
	size_x: usize,
	size_y: usize,
	size_z: usize,

	// full 3d space in a single vec because I think triple nested vectors would be very gross and disgusting and I don't wanna do that
	// Indexed by: (x) + (y * size_x) + (z * size_x * size_y)
	cells: Vec<Option<Voxel>>,
}

/*******************************************************************************
 * VOXELGRID IMPL
 *******************************************************************************/

impl VoxelGrid {
	pub fn new(size_x: usize, size_y: usize, size_z: usize) -> Self {
		let cells = vec![Some(Voxel { health: 3}); size_x * size_y * size_z];

		VoxelGrid { size_x, size_y, size_z, cells }
	}

	pub fn slot_count(&self) -> usize {
		self.cells.len()
	}

	// pousition into a specific slot number
	pub fn index(&self, x: usize, y: usize, z: usize) -> usize {
		x + (y * self.size_x) + (z * self.size_y * self.size_x)
	}

	// position directly, reverse of index
	pub fn position(&self, slot: usize) -> (usize, usize, usize) {
		let x = slot % self.size_x;
		let y = (slot / self.size_x) % self.size_y;
		let z = slot / (self.size_x * self.size_y);
		
		(x, y, z)
	}

	// returns true if the slot is not none
	pub fn is_filled(&self, x: usize, y: usize, z: usize) -> bool {
		// retrieve slot #
		let slot_num = self.index(x, y, z);

		// return if slot number is not none
		self.cells[slot_num].is_some()
	}

	// removes slot from grid
	pub fn remove(&mut self, x: usize, y: usize, z: usize) {
		// retrieve slot #
		let slot_num = self.index(x, y, z);

		self.cells[slot_num] = None;
	}
}