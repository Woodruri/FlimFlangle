use rapier3d::prelude::*;

/*******************************************************************************
 * SIM STRUCT
 *******************************************************************************/

pub struct Sim {
	world: PhysicsWorld,
}

/*******************************************************************************
 * SIM IMPL
 *******************************************************************************/

impl Sim {
	pub fn new() -> Self {
		//init shtuff
		let mut world = PhysicsWorld::new();
		let ground = RigidBodyBuilder::fixed().translation(Vector::new(0., -0.5, 0.));
		let ground_shape = ColliderBuilder::cuboid(50., 0.5, 50.);
		let test_box = RigidBodyBuilder::dynamic().translation(Vector::new(0., 1.5, 0.));
		let test_box_shape = ColliderBuilder::cuboid(1., 0.5, 1.);

		// insert objs
		world.insert(ground, ground_shape);
		world.insert(test_box, test_box_shape);

		// return
		Sim {world}
	}

	// progress forward one unit of time
	pub fn step(&mut self) {
		self.world.step();
	}

	//retrieve list of all rigid body translations in world
	pub fn positions(&self) -> Vec<Vector> {
		let mut list = Vec::new();

		for (_, body) in self.world.rigid_bodies() {
			list.push(body.translation());
		}

		list
	}
}