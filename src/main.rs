mod models;

use crate::models::bundle::Bundle;
use crate::models::node::Node;
use crate::models::parsers::{EsaNode, EsaTraffic};

fn main() {
    let test_bundle =   Bundle::new();
    let test_node   =   Node::new(1, 1000);

    println!("Initialize test_bundle and test_node...");
	println!("{:?}", test_bundle);
	println!("{:?}", test_node);

        let json_node_data = r#"
        {
            "node_label": "Rover",
            "node_name": "Mars Curiosity Rover",
            "node_id": {
                "node_id": 42,
                "service_id": 1
            }
        }
    "#;

    match serde_json::from_str::<EsaNode>(json_node_data) {
        Ok(parsed_node) => {
            println!("ok");
            println!("Label: {}", parsed_node.node_label);
            println!("eid {:?}", parsed_node.node_id)
        }
        Err(e) => println!("error: {:?}", e),
}

    let json_traffic_data = r#"
        {
            "info": "ScienceData Rover -> Base",
            "src": 42,
            "dst": {
                "node_id": 1,
                "service_id": 10
            },
            "start_time": 0,
            "end_time": -1,
            "adu_size": 4096,
            "interval": 60,
            "ttl": 3600
        }
    "#;

    match serde_json::from_str::<EsaTraffic>(json_traffic_data)
{
        Ok(parsed_traffic) => {
            println!("ok");
            println!("Type : {}", parsed_traffic.info);
            println!("adu_size : {} bytes", parsed_traffic.adu_size);
            println!("Lifetime (ttl) : {} seconds", parsed_traffic.ttl);
        }
        Err(e) => println!("feur {:?}", e),
}
}
