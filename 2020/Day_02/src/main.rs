/*
 * --- Day 2: Password Philosophy ---
 *
 * Your flight departs in a few days from the coastal airport; the easiest way
 * down to the coast from here is via toboggan.
 *
 * The shopkeeper at the North Pole Toboggan Rental Shop is having a bad day.
 * "Something's wrong with our computers; we can't log in!" You ask if you can
 * take a look.
 *
 * Their password database seems to be a little corrupted: some of the passwords
 * wouldn't have been allowed by the Official Toboggan Corporate Policy that was
 * in effect when they were chosen.
 *
 * To try to debug the problem, they have created a list (your puzzle input) of
 * passwords (according to the corrupted database) and the corporate policy when
 * that password was set.
 *
 * For example, suppose you have the following list:
 *
 *      1-3 a: abcde
 *      1-3 b: cdefg
 *      2-9 c: ccccccccc
 *
 * Each line gives the password policy and then the password. The password
 * policy indicates the lowest and highest number of times a given letter must
 * appear for the password to be valid. For example, 1-3 a means that the
 * password must contain a at least 1 time and at most 3 times.
 *
 * In the above example, 2 passwords are valid. The middle password, cdefg, is
 * not; it contains no instances of b, but needs at least 1. The first and third
 * passwords are valid: they contain one a or nine c, both within the limits of
 * their respective policies.
 *
 * PART 1:  How many passwords are valid according to their policies?
 */

use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, PartialEq)]
pub struct PasswordList {
    pub passwords: Vec<String>,
    pub key_letters: Vec<char>,
    pub letter_range: Vec<(usize, usize)>,
}

impl PasswordList {
    pub fn new(data_filepath: &str) -> Self {
        let password_re = Regex::new(r"([0-9]+)\-([0-9]+) ([A-z]): ([A-z]+)").unwrap();
        let mut buffer = String::new();
        let mut passwords = Vec::new();
        let mut key_letters = Vec::new();
        let mut letter_range = Vec::new();

        /* Open the file. */
        let file = File::open(data_filepath).unwrap();
        let mut file_ptr = BufReader::new(file);

        /* Read the file line by line. */
        while file_ptr.read_line(&mut buffer).unwrap() > 0 {
            let Some(line_cap) = password_re.captures(&buffer) else {
                continue;
            };

            /* Store the password and key letter for this line. */
            passwords.push(line_cap[4].to_string());
            key_letters.push(line_cap[3].chars().next().unwrap());

            /* Parse the letter ranges */
            letter_range.push((
                line_cap[1].parse::<usize>().unwrap(),
                line_cap[2].parse::<usize>().unwrap(),
            ));

            buffer.clear();
        }

        return PasswordList {
            passwords,
            key_letters,
            letter_range,
        };
    }

    pub fn is_password_valid(&self, password_idx: usize) -> bool {
        assert!(password_idx < self.passwords.len());

        /* Count the occurances of the key letter in the password. */
        let key_letter_cnt = self.passwords[password_idx]
            .chars()
            .filter(|x| *x == self.key_letters[password_idx])
            .count();

        /* Is it between the key letter range? */
        return self.letter_range[password_idx].1 >= key_letter_cnt
            && key_letter_cnt >= self.letter_range[password_idx].0;
    }

    pub fn number_of_valid_passwords(&self) -> usize {
        return (0..self.passwords.len())
            .filter(|x| self.is_password_valid(*x))
            .count();
    }
}

fn main() {
    println!(
        "Part 1 = {}\n",
        PasswordList::new("./data/input_0.txt").number_of_valid_passwords()
    );
}
