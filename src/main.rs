use std::fs;

fn main() {
    // Load and parse the grid from JSON file
    let json = serde_json::from_str::<serde_json::Value>(
        &fs::read_to_string("src/input.json").unwrap()
    ).unwrap();

    // Convert JSON array into a 2D Rust vector
    let mut g: Vec<Vec<i32>> = json["grid"].as_array().unwrap().iter()
        .map(|r| r.as_array().unwrap().iter()
            .map(|v| v.as_i64().unwrap() as i32)
            .collect())
        .collect();

    let n = g.len();

    // Loop over each ring from outside in
    // e.g. 5x5 grid has 2 rings (d=0 outer, d=1 inner)
    for d in 0..n / 2 {
        let s = n - 2 * d; // size of current ring side

        // Collect the (row, col) coordinates of the ring in clockwise order:
        // top row → right col → bottom row → left col
        let coords: Vec<(usize, usize)> = (0..s).map(|i| (d, d+i))          // top
            .chain((1..s).map(|i| (d+i, d+s-1)))                             // right
            .chain((0..s-1).rev().map(|i| (d+s-1, d+i)))                     // bottom
            .chain((1..s-1).rev().map(|i| (d+i, d)))                         // left
            .collect();

        // Read the values at those coordinates into a flat list
        let mut ring: Vec<i32> = coords.iter().map(|&(r,c)| g[r][c]).collect();

        // Shift all elements one step counter-clockwise
        ring.rotate_left(1);

        // Write the rotated values back using the same coordinates
        coords.iter().zip(ring).for_each(|(&(r,c), v)| g[r][c] = v);
    }

    // Print the result
    for row in g { println!("{:?}", row); }
}