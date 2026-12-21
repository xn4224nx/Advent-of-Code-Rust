#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::{BatchProcess, Passport};

#[test]
fn new_passport_exp0() {
    assert_eq!(
        Passport::new(concat!(
            "ecl:gry pid:860033327 eyr:2020 hcl:#fffffd\n",
            "byr:1937 iyr:2017 cid:147 hgt:183cm\n",
        )),
        Passport {
            birth_year: Some(String::from("1937")),
            issue_year: Some(String::from("2017")),
            expiration_year: Some(String::from("2020")),
            height: Some(String::from("183cm")),
            hair_color: Some(String::from("#fffffd")),
            eye_color: Some(String::from("gry")),
            passport_id: Some(String::from("860033327")),
            country_id: Some(String::from("147")),
        }
    );
}

#[test]
fn new_passport_exp1() {
    assert_eq!(
        Passport::new(concat!(
            "iyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884\n",
            "hcl:#cfa07d byr:1929\n",
        )),
        Passport {
            birth_year: Some(String::from("1929")),
            issue_year: Some(String::from("2013")),
            expiration_year: Some(String::from("2023")),
            height: None,
            hair_color: Some(String::from("#cfa07d")),
            eye_color: Some(String::from("amb")),
            passport_id: Some(String::from("028048884")),
            country_id: Some(String::from("350")),
        }
    );
}

#[test]
fn new_passport_exp2() {
    assert_eq!(
        Passport::new(concat!(
            "hcl:#ae17e1 iyr:2013\n",
            "eyr:2024\n",
            "ecl:brn pid:760753108 byr:1931\n",
            "hgt:179cm\n",
        )),
        Passport {
            birth_year: Some(String::from("1931")),
            issue_year: Some(String::from("2013")),
            expiration_year: Some(String::from("2024")),
            height: Some(String::from("179cm")),
            hair_color: Some(String::from("#ae17e1")),
            eye_color: Some(String::from("brn")),
            passport_id: Some(String::from("760753108")),
            country_id: None,
        }
    );
}

#[test]
fn new_passport_exp3() {
    assert_eq!(
        Passport::new(concat!(
            "hcl:#cfa07d eyr:2025 pid:166559648\n",
            "iyr:2011 ecl:brn hgt:59in\n",
        )),
        Passport {
            birth_year: None,
            issue_year: Some(String::from("2011")),
            expiration_year: Some(String::from("2025")),
            height: Some(String::from("59in")),
            hair_color: Some(String::from("#cfa07d")),
            eye_color: Some(String::from("brn")),
            passport_id: Some(String::from("166559648")),
            country_id: None,
        }
    );
}

#[test]
fn is_passport_valid_exp0() {
    assert_eq!(
        Passport::new(concat!(
            "ecl:gry pid:860033327 eyr:2020 hcl:#fffffd\n",
            "byr:1937 iyr:2017 cid:147 hgt:183cm\n",
        ))
        .is_valid(),
        true
    );
}

#[test]
fn is_passport_valid_exp1() {
    assert_eq!(
        Passport::new(concat!(
            "iyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884\n",
            "hcl:#cfa07d byr:1929\n",
        ))
        .is_valid(),
        false
    );
}

#[test]
fn is_passport_valid_exp2() {
    assert_eq!(
        Passport::new(concat!(
            "hcl:#ae17e1 iyr:2013\n",
            "eyr:2024\n",
            "ecl:brn pid:760753108 byr:1931\n",
            "hgt:179cm\n",
        ))
        .is_valid(),
        true
    );
}

#[test]
fn is_passport_valid_exp3() {
    assert_eq!(
        Passport::new(concat!(
            "hcl:#cfa07d eyr:2025 pid:166559648\n",
            "iyr:2011 ecl:brn hgt:59in\n",
        ))
        .is_valid(),
        false
    );
}

#[test]
fn new_batch_process_exp0() {
    assert_eq!(
        BatchProcess::new("./data/example_0.txt"),
        BatchProcess {
            passport_collection: vec![
                Passport {
                    birth_year: Some(String::from("1937")),
                    issue_year: Some(String::from("2017")),
                    expiration_year: Some(String::from("2020")),
                    height: Some(String::from("183cm")),
                    hair_color: Some(String::from("#fffffd")),
                    eye_color: Some(String::from("gry")),
                    passport_id: Some(String::from("860033327")),
                    country_id: Some(String::from("147")),
                },
                Passport {
                    birth_year: Some(String::from("1929")),
                    issue_year: Some(String::from("2013")),
                    expiration_year: Some(String::from("2023")),
                    height: None,
                    hair_color: Some(String::from("#cfa07d")),
                    eye_color: Some(String::from("amb")),
                    passport_id: Some(String::from("028048884")),
                    country_id: Some(String::from("350")),
                },
                Passport {
                    birth_year: Some(String::from("1931")),
                    issue_year: Some(String::from("2013")),
                    expiration_year: Some(String::from("2024")),
                    height: Some(String::from("179cm")),
                    hair_color: Some(String::from("#ae17e1")),
                    eye_color: Some(String::from("brn")),
                    passport_id: Some(String::from("760753108")),
                    country_id: None,
                },
                Passport {
                    birth_year: None,
                    issue_year: Some(String::from("2011")),
                    expiration_year: Some(String::from("2025")),
                    height: Some(String::from("59in")),
                    hair_color: Some(String::from("#cfa07d")),
                    eye_color: Some(String::from("brn")),
                    passport_id: Some(String::from("166559648")),
                    country_id: None,
                },
            ],
        }
    );
}

#[test]
fn count_valid_passports_in_batch_exp0() {
    assert_eq!(
        BatchProcess::new("./data/example_0.txt").count_valid_passports(),
        2
    );
}
