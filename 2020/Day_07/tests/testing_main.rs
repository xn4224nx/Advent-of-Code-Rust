#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::LuggageProcessing;
use std::collections::HashMap;

#[test]
fn new_luggage_processing_exp0() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt"),
        LuggageProcessing {
            bag_contents: HashMap::from([
                (
                    String::from("light red"),
                    vec![
                        (String::from("bright white"), 1),
                        (String::from("muted yellow"), 2),
                    ]
                ),
                (
                    String::from("dark orange"),
                    vec![
                        (String::from("bright white"), 3),
                        (String::from("muted yellow"), 4),
                    ]
                ),
                (
                    String::from("bright white"),
                    vec![(String::from("shiny gold"), 1),]
                ),
                (
                    String::from("muted yellow"),
                    vec![
                        (String::from("shiny gold"), 2),
                        (String::from("faded blue"), 9),
                    ]
                ),
                (
                    String::from("shiny gold"),
                    vec![
                        (String::from("dark olive"), 1),
                        (String::from("vibrant plum"), 2),
                    ]
                ),
                (
                    String::from("dark olive"),
                    vec![
                        (String::from("faded blue"), 3),
                        (String::from("dotted black"), 4),
                    ]
                ),
                (
                    String::from("vibrant plum"),
                    vec![
                        (String::from("faded blue"), 5),
                        (String::from("dotted black bags"), 6),
                    ]
                ),
                (String::from("faded blue"), Vec::new(),),
                (String::from("dotted black"), Vec::new(),),
            ]),
        }
    );
}

#[test]
fn can_bag_contain_bag_exp0() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("light red", "shiny gold"),
        true
    );
}

#[test]
fn can_bag_contain_bag_exp1() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("dark orange", "shiny gold"),
        true
    );
}

#[test]
fn can_bag_contain_bag_exp2() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("bright white", "shiny gold"),
        true
    );
}

#[test]
fn can_bag_contain_bag_exp3() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("muted yellow", "shiny gold"),
        true
    );
}

#[test]
fn can_bag_contain_bag_exp4() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("shiny gold", "shiny gold"),
        false
    );
}

#[test]
fn can_bag_contain_bag_exp5() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("dark olive", "shiny gold"),
        false
    );
}

#[test]
fn can_bag_contain_bag_exp6() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("vibrant plum", "shiny gold"),
        false
    );
}

#[test]
fn can_bag_contain_bag_exp7() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("faded blue", "shiny gold"),
        false
    );
}

#[test]
fn can_bag_contain_bag_exp8() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .can_bag_contain_bag("dotted black", "shiny gold"),
        false
    );
}

#[test]
fn how_many_contain_bag_exp0() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt").how_many_contain_bag("shiny gold"),
        4
    );
}
