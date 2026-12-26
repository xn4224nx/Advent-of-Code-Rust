/*
 * --- Day 5: Binary Boarding ---
 *
 * You board your plane only to discover a new problem: you dropped your
 * boarding pass! You aren't sure which seat is yours, and all of the flight
 * attendants are busy with the flood of people that suddenly made it through
 * passport control.
 *
 * You write a quick program to use your phone's camera to scan all of the
 * nearby boarding passes (your puzzle input); perhaps you can find your seat
 * through process of elimination.
 *
 * Instead of zones or groups, this airline uses binary space partitioning to
 * seat people. A seat might be specified like FBFBBFFRLR, where F means
 * "front", B means "back", L means "left", and R means "right".
 *
 * The first 7 characters will either be F or B; these specify exactly one of
 * the 128 rows on the plane (numbered 0 through 127). Each letter tells you
 * which half of a region the given seat is in. Start with the whole list of
 * rows; the first letter indicates whether the seat is in the front (0 through
 * 63) or the back (64 through 127). The next letter indicates which half of
 * that region the seat is in, and so on until you're left with exactly one row.
 *
 * For example, consider just the first seven characters of FBFBBFFRLR:
 *
 *          - Start by considering the whole range, rows 0 through 127.
 *          - F means to take the lower half, keeping rows 0 through 63.
 *          - B means to take the upper half, keeping rows 32 through 63.
 *          - F means to take the lower half, keeping rows 32 through 47.
 *          - B means to take the upper half, keeping rows 40 through 47.
 *          - B keeps rows 44 through 47.
 *          - F keeps rows 44 through 45.
 *          - The final F keeps the lower of the two, row 44.
 *
 * The last three characters will be either L or R; these specify exactly one
 * of the 8 columns of seats on the plane (numbered 0 through 7). The same
 * process as above proceeds again, this time with only three steps. L means to
 * keep the lower half, while R means to keep the upper half.
 *
 * For example, consider just the last 3 characters of FBFBBFFRLR:
 *
 *          - Start by considering the whole range, columns 0 through 7.
 *          - R means to take the upper half, keeping columns 4 through 7.
 *          - L means to take the lower half, keeping columns 4 through 5.
 *          - The final R keeps the upper of the two, column 5.
 *
 * So, decoding FBFBBFFRLR reveals that it is the seat at row 44, column 5.
 *
 * Every seat also has a unique seat ID: multiply the row by 8, then add the
 * column. In this example, the seat has ID 44 * 8 + 5 = 357.
 *
 * Here are some other boarding passes:
 *
 *          - BFFFBBFRRR: row 70, column 7, seat ID 567.
 *          - FFFBBBFRRR: row 14, column 7, seat ID 119.
 *          - BBFFBBFRLL: row 102, column 4, seat ID 820.
 *
 * PART 1:  As a sanity check, look through your list of boarding passes. What
 *          is the highest seat ID on a boarding pass?
 *
 * Ding! The "fasten seat belt" signs have turned on. Time to find your seat.
 *
 * It's a completely full flight, so your seat should be the only missing
 * boarding pass in your list. However, there's a catch: some of the seats at
 * the very front and back of the plane don't exist on this aircraft, so they'll
 * be missing from your list as well.
 *
 * Your seat wasn't at the very front or back, though; the seats with IDs +1 and
 * -1 from yours will be in your list.
 *
 * PART 2: What is the ID of your seat?
 */

use std::fs::read_to_string;

const NUM_ROWS: usize = 127;
const NUM_COLS: usize = 7;
const NUM_ROW_DATA: usize = 7;
const NUM_COL_DATA: usize = 3;

#[derive(Debug, PartialEq)]
pub enum Location {
    Front,
    Back,
    Left,
    Right,
}

#[derive(Debug, PartialEq)]
pub struct BoardingPass {
    pub seat_data: Vec<Location>,
}

#[derive(PartialEq, Debug)]
pub struct PassSearch {
    pub boarding_passes: Vec<BoardingPass>,
}

impl Location {
    pub fn new(raw_sign: char) -> Self {
        match raw_sign {
            'B' => Location::Back,
            'F' => Location::Front,
            'L' => Location::Left,
            'R' => Location::Right,
            _ => panic!("Unsupported character!"),
        }
    }
}

impl BoardingPass {
    pub fn new(raw_boarding_pass: &str) -> Self {
        BoardingPass {
            seat_data: raw_boarding_pass
                .trim_end()
                .chars()
                .map(|x| Location::new(x))
                .collect(),
        }
    }

    pub fn seat_coord(&self) -> (usize, usize) {
        let mut row_range = (0, NUM_ROWS);
        let mut col_range = (0, NUM_COLS);

        /* Minimise the row range to find the seats row. */
        for idx in 0..(NUM_ROW_DATA - 1) {
            row_range = if self.seat_data[idx] == Location::Front {
                (row_range.0, (row_range.0 + row_range.1) / 2)
            } else {
                ((row_range.0 + row_range.1 + 1) / 2, row_range.1)
            };
        }

        /* Minimise the column range to find the seats column. */
        for idx in NUM_ROW_DATA..(NUM_ROW_DATA + NUM_COL_DATA - 1) {
            col_range = if self.seat_data[idx] == Location::Left {
                (col_range.0, (col_range.0 + col_range.1) / 2)
            } else {
                ((col_range.0 + col_range.1 + 1) / 2, col_range.1)
            };
        }

        /* The last data point for each dimension decides the used part of the range. */
        return if self.seat_data[NUM_ROW_DATA - 1] == Location::Front {
            if self.seat_data[NUM_ROW_DATA + NUM_COL_DATA - 1] == Location::Left {
                (row_range.0, col_range.0)
            } else {
                (row_range.0, col_range.1)
            }
        } else {
            if self.seat_data[NUM_ROW_DATA + NUM_COL_DATA - 1] == Location::Left {
                (row_range.1, col_range.0)
            } else {
                (row_range.1, col_range.1)
            }
        };
    }

    pub fn seat_id(&self) -> usize {
        let (row, col) = self.seat_coord();
        return row * (NUM_COLS + 1) + col;
    }
}

impl PassSearch {
    pub fn new(data_file_path: &str) -> Self {
        PassSearch {
            boarding_passes: read_to_string(data_file_path)
                .unwrap()
                .trim()
                .split("\n")
                .map(|x| BoardingPass::new(x))
                .collect(),
        }
    }

    pub fn highest_seat_id(&self) -> usize {
        self.boarding_passes
            .iter()
            .map(|x| x.seat_id())
            .max()
            .unwrap()
    }

    pub fn missing_seat_id(&self) -> std::option::Option<usize> {
        let mut missing_seat_id = None;

        /* Generate all the seat ids that exist. */
        let mut all_seat_ids = self
            .boarding_passes
            .iter()
            .map(|x| x.seat_id())
            .collect::<Vec<usize>>();

        /* The missing seat will be in the middle of a single integer gap. */
        all_seat_ids.sort();
        for seat_idx in 1..all_seat_ids.len() {
            if all_seat_ids[seat_idx - 1] + 1 != all_seat_ids[seat_idx] {
                missing_seat_id = Some(all_seat_ids[seat_idx - 1] + 1);
                break;
            }
        }
        return missing_seat_id;
    }
}

fn main() {
    println!(
        "\nPart 1 = {}\nPart 2 = {}",
        PassSearch::new("./data/input_0.txt").highest_seat_id(),
        PassSearch::new("./data/input_0.txt")
            .missing_seat_id()
            .unwrap()
    );
}
