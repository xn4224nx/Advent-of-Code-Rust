#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::TreeSlope;

#[test]
fn new_expenses_report_exp0() {
    assert_eq!(
        TreeSlope::new("./data/example_0.txt"),
        TreeSlope {
            slope_dims: (10, 10),
            tree_coord: vec![
                (0, 2),
                (0, 3),
                (1, 0),
                (1, 4),
                (1, 8),
                (2, 1),
                (2, 6),
                (2, 9),
                (3, 2),
                (3, 4),
                (3, 8),
                (3, 10),
                (4, 1),
                (4, 5),
                (4, 6),
                (4, 9),
                (5, 2),
                (5, 4),
                (5, 5),
                (6, 1),
                (6, 3),
                (6, 5),
                (6, 10),
                (7, 1),
                (7, 10),
                (8, 0),
                (8, 2),
                (8, 3),
                (8, 7),
                (9, 0),
                (9, 4),
                (9, 5),
                (9, 10),
                (10, 1),
                (10, 4),
                (10, 8),
                (10, 10),
            ],
        }
    );
}

#[test]
fn count_tree_colisions_exp0() {
    assert_eq!(
        TreeSlope::new("./data/example_0.txt").tree_encounters(3, 1),
        7
    );
}

#[test]
fn count_tree_colisions_exp1() {
    assert_eq!(
        TreeSlope::new("./data/example_0.txt").tree_encounters(0, 1),
        3
    );
}

#[test]
fn count_tree_colisions_exp2() {
    assert_eq!(
        TreeSlope::new("./data/example_0.txt").tree_encounters(1, 1),
        2
    );
}

#[test]
fn count_tree_colisions_exp3() {
    assert_eq!(
        TreeSlope::new("./data/example_0.txt").tree_encounters(5, 1),
        3
    );
}

#[test]
fn count_tree_colisions_exp4() {
    assert_eq!(
        TreeSlope::new("./data/example_0.txt").tree_encounters(7, 1),
        4
    );
}

#[test]
fn count_tree_colisions_exp5() {
    assert_eq!(
        TreeSlope::new("./data/example_0.txt").tree_encounters(1, 2),
        2
    );
}

#[test]
fn best_path_value_exp0() {
    assert_eq!(
        TreeSlope::new("./data/example_0.txt").best_path_value(),
        336
    );
}
