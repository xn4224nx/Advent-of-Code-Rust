#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::{BagOfHolding, LuggageProcessing};
use std::collections::{HashMap, HashSet};

#[test]
fn new_luggage_processing_exp0() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt"),
        LuggageProcessing {
            bags: HashMap::from([
                (
                    String::from("light red"),
                    BagOfHolding {
                        direct_contents: HashMap::from([
                            (String::from("bright white"), 1),
                            (String::from("muted yellow"), 2),
                        ]),
                    }
                ),
                (
                    String::from("dark orange"),
                    BagOfHolding {
                        direct_contents: HashMap::from([
                            (String::from("bright white"), 3),
                            (String::from("muted yellow"), 4),
                        ]),
                    }
                ),
                (
                    String::from("bright white"),
                    BagOfHolding {
                        direct_contents: HashMap::from([(String::from("shiny gold"), 1),]),
                    }
                ),
                (
                    String::from("muted yellow"),
                    BagOfHolding {
                        direct_contents: HashMap::from([
                            (String::from("shiny gold"), 2),
                            (String::from("faded blue"), 9),
                        ]),
                    }
                ),
                (
                    String::from("shiny gold"),
                    BagOfHolding {
                        direct_contents: HashMap::from([
                            (String::from("dark olive"), 1),
                            (String::from("vibrant plum"), 2),
                        ]),
                    }
                ),
                (
                    String::from("dark olive"),
                    BagOfHolding {
                        direct_contents: HashMap::from([
                            (String::from("faded blue"), 3),
                            (String::from("dotted black"), 4),
                        ]),
                    }
                ),
                (
                    String::from("vibrant plum"),
                    BagOfHolding {
                        direct_contents: HashMap::from([
                            (String::from("faded blue"), 5),
                            (String::from("dotted black"), 6),
                        ]),
                    }
                ),
                (
                    String::from("faded blue"),
                    BagOfHolding {
                        direct_contents: HashMap::new(),
                    },
                ),
                (
                    String::from("dotted black"),
                    BagOfHolding {
                        direct_contents: HashMap::new(),
                    }
                ),
            ]),
        }
    );
}

#[test]
fn is_bag_downstream_exp0() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt").is_bag_downstream("light red", "shiny gold"),
        Some(true)
    );
}

#[test]
fn is_bag_downstream_exp1() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .is_bag_downstream("dark orange", "shiny gold"),
        Some(true)
    );
}

#[test]
fn is_bag_downstream_exp2() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .is_bag_downstream("bright white", "shiny gold"),
        Some(true)
    );
}

#[test]
fn is_bag_downstream_exp3() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .is_bag_downstream("muted yellow", "shiny gold"),
        Some(true)
    );
}

#[test]
fn is_bag_downstream_exp4() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .is_bag_downstream("shiny gold", "shiny gold"),
        Some(false)
    );
}

#[test]
fn is_bag_downstream_exp5() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .is_bag_downstream("dark olive", "shiny gold"),
        Some(false)
    );
}

#[test]
fn is_bag_downstream_exp6() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .is_bag_downstream("vibrant plum", "shiny gold"),
        Some(false)
    );
}

#[test]
fn is_bag_downstream_exp7() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .is_bag_downstream("faded blue", "shiny gold"),
        Some(false)
    );
}

#[test]
fn is_bag_downstream_exp8() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt")
            .is_bag_downstream("dotted black", "shiny gold"),
        Some(false)
    );
}

#[test]
fn how_many_contain_bag_exp0() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt").how_many_contain_bag("shiny gold"),
        4
    );
}

#[test]
fn required_bags_exp0() {
    assert_eq!(
        LuggageProcessing::new("./data/example_0.txt").required_bags("shiny gold"),
        32
    );
}

#[test]
fn required_bags_exp1() {
    assert_eq!(
        LuggageProcessing::new("./data/example_1.txt").required_bags("shiny gold"),
        126
    );
}
