/*
 * --- Day 3: Toboggan Trajectory ---
 *
 * With the toboggan login problems resolved, you set off toward the airport.
 * While travel by toboggan might be easy, it's certainly not safe: there's very
 * minimal steering and the area is covered in trees. You'll need to see which
 * angles will take you near the fewest trees.
 *
 * Due to the local geology, trees in this area only grow on exact integer
 * coordinates in a grid. You make a map (your puzzle input) of the open squares
 * (.) and trees (#) you can see. For example:
 *
 *          ..##.......
 *          #...#...#..
 *          .#....#..#.
 *          ..#.#...#.#
 *          .#...##..#.
 *          ..#.##.....
 *          .#.#.#....#
 *          .#........#
 *          #.##...#...
 *          #...##....#
 *          .#..#...#.#
 *
 * These aren't the only trees, though; due to something you read about once
 * involving arboreal genetics and biome stability, the same pattern repeats to
 * the right many times. You start on the open square (.) in the top-left corner
 * and need to reach the bottom (below the bottom-most row on your map).
 *
 * The toboggan can only follow a few specific slopes (you opted for a cheaper
 * model that prefers rational numbers); start by counting all the trees you
 * would encounter for the slope right 3, down 1:
 *
 * From your starting position at the top-left, check the position that is right
 * 3 and down 1. Then, check the position that is right 3 and down 1 from there,
 * and so on until you go past the bottom of the map.
 *
 * PART 1:  Starting at the top-left corner of your map and following a slope of
 *          right 3 and down 1, how many trees would you encounter?
 *
 * Time to check the rest of the slopes - you need to minimize the probability
 * of a sudden arboreal stop, after all.
 *
 * Determine the number of trees you would encounter if, for each of the
 * following slopes, you start at the top-left corner and traverse the map all
 * the way to the bottom:
 *
 *      - Right 1, down 1.
 *      - Right 3, down 1. (This is the slope you already checked.)
 *      - Right 5, down 1.
 *      - Right 7, down 1.
 *      - Right 1, down 2.
 *
 * In the above example, these slopes would find 2, 7, 3, 4, and 2 tree(s)
 * respectively; multiplied together, these produce the answer 336.
 *
 * PART 2:  What do you get if you multiply together the number of trees
 *          encountered on each of the listed slopes?
 */

const TREE_AREA: char = '#';

use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, PartialEq)]
pub struct TreeSlope {
    pub slope_dims: (usize, usize),
    pub tree_coord: Vec<(usize, usize)>,
}

impl TreeSlope {
    pub fn new(tree_location_file: &str) -> Self {
        let mut row_idx = 0;
        let mut max_col_idx = 0;
        let mut tree_coord = Vec::new();
        let mut buffer = String::new();

        /* Open the file. */
        let file = File::open(tree_location_file).unwrap();
        let mut file_ptr = BufReader::new(file);

        /* Read the file line by line */
        while file_ptr.read_line(&mut buffer).unwrap() > 0 {
            for (col_idx, area) in buffer.trim_end().chars().enumerate() {
                /* Record the coordinates of each tree. */
                if TREE_AREA == area {
                    tree_coord.push((row_idx, col_idx));
                }

                /* Find the maximum column. */
                if col_idx > max_col_idx {
                    max_col_idx = col_idx;
                }
            }
            row_idx += 1;
            buffer.clear();
        }

        TreeSlope {
            slope_dims: (row_idx - 1, max_col_idx),
            tree_coord,
        }
    }

    pub fn tree_encounters(&self, gradient: usize, decent_mag: usize) -> usize {
        let mut collisions = 0;
        let mut curr_loc = (0, 0);

        /* Move the location down one and to the right by the gradient amount. */
        while curr_loc.0 <= self.slope_dims.0 {
            let scaled_loc = curr_loc.1 % (self.slope_dims.1 + 1);

            /* Search all the tree locations to see if there is a collision. */
            for tree_idx in 0..self.tree_coord.len() {
                if curr_loc.0 == self.tree_coord[tree_idx].0
                    && scaled_loc == self.tree_coord[tree_idx].1
                {
                    collisions += 1;
                }
            }

            /* Move the location down the slope. */
            curr_loc = (curr_loc.0 + decent_mag, curr_loc.1 + gradient);
        }
        return collisions;
    }

    pub fn best_path_value(&self) -> usize {
        return self.tree_encounters(1, 1)
            * self.tree_encounters(3, 1)
            * self.tree_encounters(5, 1)
            * self.tree_encounters(7, 1)
            * self.tree_encounters(1, 2);
    }
}

fn main() {
    println!(
        "Part 1 = {}\nPart 2 = {}\n",
        TreeSlope::new("./data/input_0.txt").tree_encounters(3, 1),
        TreeSlope::new("./data/input_0.txt").best_path_value()
    );
}
