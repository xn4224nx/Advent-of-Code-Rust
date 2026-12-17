/*
 * --- Day 1: Report Repair ---
 *
 * After saving Christmas five years in a row, you've decided to take a vacation
 * at a nice resort on a tropical island. Surely, Christmas will go on without
 * you.
 *
 * The tropical island has its own currency and is entirely cash-only. The gold
 * coins used there have a little picture of a starfish; the locals just call
 * them stars. None of the currency exchanges seem to have heard of them, but
 * somehow, you'll need to find fifty of these coins by the time you arrive so
 * you can pay the deposit on your room.
 *
 * To save your vacation, you need to get all fifty stars by December 25th.
 *
 * Collect stars by solving puzzles. Two puzzles will be made available on each
 * day in the Advent calendar; the second puzzle is unlocked when you complete
 * the first. Each puzzle grants one star. Good luck!
 *
 * Before you leave, the Elves in accounting just need you to fix your expense
 * report (your puzzle input); apparently, something isn't quite adding up.
 *
 * Specifically, they need you to find the two entries that sum to 2020 and then
 * multiply those two numbers together.
 *
 * For example, suppose your expense report contained the following:
 *
 *      1721
 *      979
 *      366
 *      299
 *      675
 *      1456
 *
 * In this list, the two entries that sum to 2020 are 1721 and 299. Multiplying
 * them together produces 1721 * 299 = 514579, so the correct answer is 514579.
 * Of course, your expense report is much larger.
 *
 * PART 1:  Find the two entries that sum to 2020; what do you get if you
 *          multiply them together?
 *
 * The Elves in accounting are thankful for your help; one of them even offers
 * you a starfish coin they had left over from a past vacation. They offer you a
 * second one if you can find three numbers in your expense report that meet the
 * same criteria.
 *
 * PART 2:  In your expense report, what is the product of the three entries
 *          that sum to 2020?
 */

use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, PartialEq)]
pub struct ExpensesReport {
    pub entries: Vec<usize>,
}

impl ExpensesReport {
    pub fn new(entries_file: &str) -> Self {
        let mut buffer = String::new();
        let mut entries = Vec::new();

        /* Open the file. */
        let file = File::open(entries_file).unwrap();
        let mut file_ptr = BufReader::new(file);

        /* Read the file line by line. */
        while file_ptr.read_line(&mut buffer).unwrap() > 0 {
            entries.push(buffer.trim().parse::<usize>().unwrap());
            buffer.clear();
        }
        return ExpensesReport { entries };
    }

    pub fn entry_sum(&self, target_value: usize) -> core::option::Option<usize> {
        for idx in 0..self.entries.len() {
            for jdx in idx..self.entries.len() {
                if idx == jdx {
                    continue;
                }

                /* Do these two entires sum to the target value? */
                if self.entries[idx] + self.entries[jdx] == target_value {
                    return Some(self.entries[idx] * self.entries[jdx]);
                }
            }
        }

        /* At this point no two entries could be found that sum to the target. */
        return None;
    }

    pub fn triple_entry_sum(&self, target_value: usize) -> core::option::Option<usize> {
        for idx in 0..self.entries.len() {
            for jdx in idx..self.entries.len() {
                for kdx in jdx..self.entries.len() {
                    if idx == jdx || idx == kdx {
                        continue;
                    }

                    /* Do these two entires sum to the target value? */
                    if self.entries[idx] + self.entries[jdx] + self.entries[kdx] == target_value {
                        return Some(self.entries[idx] * self.entries[jdx] * self.entries[kdx]);
                    }
                }
            }
        }

        /* At this point no two entries could be found that sum to the target. */
        return None;
    }
}

fn main() {
    let elves_bk = ExpensesReport::new("./data/input_0.txt");
    println!(
        "Part 1 = {}\nPart 2 = {}\n",
        elves_bk.entry_sum(2020).unwrap(),
        elves_bk.triple_entry_sum(2020).unwrap()
    );
}
