use rapier3d::prelude::*;

pub struct Sim {
	world: PhysicsWorld,
}

impl Sim {
	pub fn new() -> Self {
		let mut world = PhysicsWorld::new();

		// insert ground

		Sim {world}
	}
}