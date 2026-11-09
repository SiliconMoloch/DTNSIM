mod models;

use crate::models::bundle::Bundle;
use crate::models::node::Node;

fn main() {
	let test: Bundle;
	let test2: Node;

	test = Bundle::new();
	test2 = Node::new(0, 0);

	println!("{:?}", test);
	println!("{:?}", test2);
}
