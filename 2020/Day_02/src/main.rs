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
 *
 * While it appears you validated the passwords correctly, they don't seem to be
 * what the Official Toboggan Corporate Authentication System is expecting.
 *
 * The shopkeeper suddenly realizes that he just accidentally explained the
 * password policy rules from his old job at the sled rental place down the
 * street! The Official Toboggan Corporate Policy actually works a little
 * differently.
 *
 * Each policy actually describes two positions in the password, where 1 means
 * the first character, 2 means the second character, and so on. (Be careful;
 * Toboggan Corporate Policies have no concept of "index zero"!) Exactly one of
 * these positions must contain the given letter. Other occurrences of the
 * letter are irrelevant for the purposes of policy enforcement.
 *
 * Given the same example list from above:
 *
 *      1-3 a: abcde is valid: position 1 contains a and position 3 does not.
 *      1-3 b: cdefg is invalid: neither position 1 nor position 3 contains b.
 *      2-9 c: ccccccccc is invalid: both position 2 and position 9 contain c.
 *
 * PART 2:  How many passwords are valid according to the new interpretation of
 *          the policies?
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

    pub fn is_password_valid_count(&self, password_idx: usize) -> bool {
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

    pub fn is_password_valid_position(&self, password_idx: usize) -> bool {
        assert!(password_idx < self.passwords.len());

        let password_decomp = self.passwords[password_idx].chars().collect::<Vec<char>>();

        /* One of the positions must have the key letter but not both. */
        return (password_decomp[self.letter_range[password_idx].1 - 1]
            == self.key_letters[password_idx]
            || password_decomp[self.letter_range[password_idx].0 - 1]
                == self.key_letters[password_idx])
            && password_decomp[self.letter_range[password_idx].0 - 1]
                != password_decomp[self.letter_range[password_idx].1 - 1];
    }

    pub fn number_of_valid_passwords(&self, use_count: bool) -> usize {
        return (0..self.passwords.len())
            .filter(|x| {
                if use_count {
                    self.is_password_valid_count(*x)
                } else {
                    self.is_password_valid_position(*x)
                }
            })
            .count();
    }
}

fn main() {
    println!(
        "Part 1 = {}\nPart 2 = {}\n",
        PasswordList::new("./data/input_0.txt").number_of_valid_passwords(true),
        PasswordList::new("./data/input_0.txt").number_of_valid_passwords(false)
    );
}
