#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::PasswordList;

#[test]
fn new_expenses_report_exp0() {
    assert_eq!(
        PasswordList::new("./data/example_0.txt"),
        PasswordList {
            passwords: vec![
                String::from("abcde"),
                String::from("cdefg"),
                String::from("ccccccccc"),
            ],
            key_letters: vec!['a', 'b', 'c',],
            letter_range: vec![(1, 3), (1, 3), (2, 9),],
        }
    );
}

#[test]
fn is_valid_password_exp0() {
    assert_eq!(
        PasswordList::new("./data/example_0.txt").is_password_valid(0),
        true
    );
}

#[test]
fn is_valid_password_exp1() {
    assert_eq!(
        PasswordList::new("./data/example_0.txt").is_password_valid(1),
        false
    );
}

#[test]
fn is_valid_password_exp2() {
    assert_eq!(
        PasswordList::new("./data/example_0.txt").is_password_valid(2),
        true
    );
}

#[test]
fn count_valid_passwords_exp0() {
    assert_eq!(
        PasswordList::new("./data/example_0.txt").number_of_valid_passwords(),
        2
    );
}
