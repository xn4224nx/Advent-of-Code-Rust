#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::{BoardingPass, Location, PassSearch};

#[test]
fn new_location_exp0() {
    assert_eq!(Location::new('F'), Location::Front);
}

#[test]
fn new_location_exp1() {
    assert_eq!(Location::new('B'), Location::Front);
}

#[test]
fn new_location_exp2() {
    assert_eq!(Location::new('L'), Location::Front);
}

#[test]
fn new_location_exp3() {
    assert_eq!(Location::new('R'), Location::Front);
}

#[test]
#[should_panic]
fn new_location_exp4() {
    let _ = Location::new('A');
}

#[test]
fn new_boarding_pass_exp0() {
    assert_eq!(
        BoardingPass::new("FBFBBFFRLR"),
        BoardingPass {
            seat_data: vec![
                Location::Front,
                Location::Back,
                Location::Front,
                Location::Back,
                Location::Back,
                Location::Front,
                Location::Front,
                Location::Right,
                Location::Left,
                Location::Right
            ],
        }
    );
}

#[test]
fn new_boarding_pass_exp1() {
    assert_eq!(
        BoardingPass::new("BFFFBBFRRR"),
        BoardingPass {
            seat_data: vec![
                Location::Back,
                Location::Front,
                Location::Front,
                Location::Front,
                Location::Back,
                Location::Back,
                Location::Front,
                Location::Right,
                Location::Right,
                Location::Right
            ],
        }
    );
}

#[test]
fn new_boarding_pass_exp2() {
    assert_eq!(
        BoardingPass::new("FFFBBBFRRR"),
        BoardingPass {
            seat_data: vec![
                Location::Front,
                Location::Front,
                Location::Front,
                Location::Back,
                Location::Back,
                Location::Back,
                Location::Front,
                Location::Right,
                Location::Right,
                Location::Right
            ],
        }
    );
}

#[test]
fn new_boarding_pass_exp3() {
    assert_eq!(
        BoardingPass::new("BBFFBBFRLL"),
        BoardingPass {
            seat_data: vec![
                Location::Back,
                Location::Back,
                Location::Front,
                Location::Front,
                Location::Back,
                Location::Back,
                Location::Front,
                Location::Right,
                Location::Left,
                Location::Left
            ],
        }
    );
}

#[test]
fn boarding_pass_seat_coord_exp0() {
    assert_eq!(BoardingPass::new("FBFBBFFRLR").seat_coord(), (44, 5));
}

#[test]
fn boarding_pass_seat_coord_exp1() {
    assert_eq!(BoardingPass::new("BFFFBBFRRR").seat_coord(), (70, 7));
}

#[test]
fn boarding_pass_seat_coord_exp2() {
    assert_eq!(BoardingPass::new("FFFBBBFRRR").seat_coord(), (14, 7));
}

#[test]
fn boarding_pass_seat_coord_exp3() {
    assert_eq!(BoardingPass::new("BBFFBBFRLL").seat_coord(), (102, 4));
}

#[test]
fn boarding_pass_seat_id_exp0() {
    assert_eq!(BoardingPass::new("FBFBBFFRLR").seat_id(), 357);
}

#[test]
fn boarding_pass_seat_id_exp1() {
    assert_eq!(BoardingPass::new("BFFFBBFRRR").seat_id(), 567);
}

#[test]
fn boarding_pass_seat_id_exp2() {
    assert_eq!(BoardingPass::new("FFFBBBFRRR").seat_id(), 119);
}

#[test]
fn boarding_pass_seat_id_exp3() {
    assert_eq!(BoardingPass::new("BBFFBBFRLL").seat_id(), 820);
}

#[test]
fn new_pass_search_exp0() {
    assert_eq!(
        PassSearch::new("./data/example_01.txt"),
        PassSearch {
            boarding_passes: vec![
                BoardingPass::new("FBFBBFFRLR"),
                BoardingPass::new("BFFFBBFRRR"),
                BoardingPass::new("FFFBBBFRRR"),
                BoardingPass::new("BBFFBBFRLL"),
            ],
        }
    );
}

#[test]
fn pass_search_highest_seat_id_exp0() {
    assert_eq!(
        PassSearch::new("./data/example_01.txt").highest_seat_id(),
        567
    );
}
