use std::io::{Result};
use aoc::util::{example_input_files, input_file, read_lines};

type LightNodeId = usize;

#[derive(Clone, Debug, Default, PartialEq)]
struct LightNode {
    light_id: LightNodeId,
    connections: Vec<LightNodeId>
}

struct GridGraph {
    light_nodes: Vec<LightNode>
}

impl GridGraph {
    fn new(n: usize) -> Self {
        GridGraph {
            light_nodes: vec![LightNode::default(); n]
        }
    }
}

fn solve_puzzle(lines: Vec<String>) -> Result<()> {
    // we need to know the size of the graph - we rely on the light ids to be subsequent numbers
    // so we try to find the biggest over all lines
    // important: light ids are 1-based
    let max_light_id = lines
        .iter()
        .flat_map(|line| {
            let mut line_split = line.split("-");
            let first = line_split.next().unwrap().parse::<usize>().unwrap();
            let connected_split = line_split.next().unwrap().split(",");
            let connected: Vec<usize> = connected_split.into_iter().map(|light| light.parse().unwrap()).collect();
            let mut numbers = vec![first];
            numbers.extend(connected);

            numbers
        })
        .max()
        .unwrap();

    // read and complete connections between every light
    let mut lights: GridGraph = GridGraph::new(max_light_id + 1);
    for line in lines {
        let mut line_split = line.split("-");
        let light_id: LightNodeId = line_split.next().unwrap().parse().unwrap();
        let connected_lights: Vec<LightNodeId> = line_split.next().unwrap()
            .split(",")
            .map(|light| light.parse().unwrap())
            .collect();

        // back-link
        for connected_light_id in &connected_lights {
            let connected_light = &mut lights.light_nodes[*connected_light_id];
            connected_light.light_id = *connected_light_id;
            if !connected_light.connections.contains(&light_id) {
                connected_light.connections.push(light_id);
            }
        }

        let light_node = &mut lights.light_nodes[light_id];
        if *light_node == LightNode::default() {
            light_node.light_id = light_id;
            light_node.connections = connected_lights;
        } else {
            for light in &connected_lights {
                if !light_node.connections.contains(light) {
                    light_node.connections.push(*light);
                }
            }
        }
    }

    // find grid corners and edges
    let grid_corners: Vec<LightNodeId> = lights.light_nodes
        .iter()
//        .inspect(|light| println!("grid_corner search - checking light {}", light.light_id))
        .filter(|light| light.light_id != 0)
        .filter(|light| light.connections.len() == 2)
        .map(|light| light.light_id)
        .collect();

    let grid_edges: Vec<LightNodeId> = lights.light_nodes
        .iter()
        .filter(|light| light.light_id != 0)
        .filter(|light| light.connections.len() < 4)
        .map(|light| light.light_id)
        .collect();

    // now the hard part: orientation of lights on the grid
    // we take one of the corners and start connecting the grid edges to figure out the
    // edges and all corners
    // painful learning: The grid is _not_ a square!

    let mut grid_width = 0;
    let mut grid_height = 0;
    let mut addressable_grid: Box<[LightNodeId]> = vec![0; max_light_id].into_boxed_slice();

    // for debug purposes (easier to read in debugger)
    let _addressable_grid_view: &[LightNodeId] = &addressable_grid;

    macro_rules! xy {
        ($x:expr, $y:expr) => {{(($y) * (grid_width as isize) + ($x)) as usize}}
    }

    addressable_grid[xy!(0, 0)] = grid_corners[0];
    let mut origin_node_id = grid_corners[0];
    let mut next_node_id = lights.light_nodes[origin_node_id].connections[0]; // just one of the two

    // walk once around the full grid - start on what we think is "top left" to the right, down, left, up
    let x_steps = [1, 0, -1, 0];
    let y_steps = [0, 1, 0, -1];
    let mut start_x = 0;
    let mut start_y = 0;
    for w in 0..4 {
        let mut x;
        let mut y= 0;
        let mut i: isize = 1;
        while !grid_corners.contains(&next_node_id) {
            let node_id = next_node_id;
            x = start_x + i * x_steps[w];
            y = start_y + i * y_steps[w];
            addressable_grid[xy!(x, y)] = node_id;

            // next node is a grid edge. It has three connections - one leads back, exclude it
            // one leads to another grid edge, the third leads "into the grid" - exclude the latter as well
            let node = &lights.light_nodes[node_id];
            if node.connections[0] != origin_node_id &&
                grid_edges.contains(&node.connections[0]) {

                next_node_id = node.connections[0];
            } else if node.connections[1] != origin_node_id &&
                grid_edges.contains(&node.connections[1]) {

                next_node_id = node.connections[1];
            } else {
                next_node_id = node.connections[2];
            }

            origin_node_id = node_id;
            i += 1;
        }

        if grid_width == 0 {
            grid_width = i + 1;
        }

        grid_height = grid_height.max(y);

        // at this point, the next_node_id is one of the corners
        let node_id = next_node_id;
        x = start_x + (grid_width - 1) as isize * x_steps[w];
        y = start_y + (grid_width - 1) as isize * y_steps[w];
        addressable_grid[xy!(x, y)] = node_id;

        let node = &lights.light_nodes[node_id];
        if node.connections[0] != origin_node_id {
            next_node_id = node.connections[0]
        } else {
            next_node_id = node.connections[1]
        };

        origin_node_id = node_id;
        start_x = x;
        start_y = y;
    }

    grid_height += 1;

    // fill in the inner lights - walk from "top left" to "top right" line by line
    for y in 1..grid_width - 1 {
        let y: isize = y as isize;
        for x in 1..grid_height - 1 {
            let x: isize = x as isize;

            // take the light above and on the left - any light id that is contained in both, is the right piece
            let above_and_left_light_id = addressable_grid[xy!(x - 1, y - 1)];
            let above_light = &lights.light_nodes[addressable_grid[xy!(x, y - 1)]];
            let left_light = &lights.light_nodes[addressable_grid[xy!(x - 1, y)]];
            let above_light_connections = &above_light.connections;
            let left_light_connections = &left_light.connections;

            let matching_light = above_light_connections
                .iter()
                .find(|&&light| {
                    light != above_and_left_light_id &&
                    left_light_connections.contains(&light)
                });
            addressable_grid[xy!(x, y)] = *matching_light.unwrap();
        }
    }

    // and FINALLY - the center piece
    let address = xy!(grid_width / 2, grid_height / 2);
    let result = addressable_grid[address];
    println!("Result: {result}");
    Ok(())
}

fn main() -> Result<()> {
    for example in example_input_files(None)? {
        println!("{}", example.display());
        let lines = read_lines(example)?;
        solve_puzzle(lines)?;
    }

    println!("Main input file");
    let lines = read_lines(input_file()?)?;
    solve_puzzle(lines)?;

    Ok(())
}