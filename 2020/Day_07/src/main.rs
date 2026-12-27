/*
 * --- Day 7: Handy Haversacks ---
 *
 * You land at the regional airport in time for your next flight. In fact, it
 * looks like you'll even have time to grab some food: all flights are currently
 * delayed due to issues in luggage processing.
 *
 * Due to recent aviation regulations, many rules (your puzzle input) are being
 * enforced about bags and their contents; bags must be color-coded and must
 * contain specific quantities of other color-coded bags. Apparently, nobody
 * responsible for these regulations considered how long they would take to
 * enforce!
 *
 * For example, consider the following rules:
 *
 *      light red bags contain 1 bright white bag, 2 muted yellow bags.
 *      dark orange bags contain 3 bright white bags, 4 muted yellow bags.
 *      bright white bags contain 1 shiny gold bag.
 *      muted yellow bags contain 2 shiny gold bags, 9 faded blue bags.
 *      shiny gold bags contain 1 dark olive bag, 2 vibrant plum bags.
 *      dark olive bags contain 3 faded blue bags, 4 dotted black bags.
 *      vibrant plum bags contain 5 faded blue bags, 6 dotted black bags.
 *      faded blue bags contain no other bags.
 *      dotted black bags contain no other bags.
 *
 * These rules specify the required contents for 9 bag types. In this example,
 * every faded blue bag is empty, every vibrant plum bag contains 11 bags (5
 * faded blue and 6 dotted black), and so on.
 *
 * You have a shiny gold bag. If you wanted to carry it in at least one other
 * bag, how many different bag colors would be valid for the outermost bag? (In
 * other words: how many colors can, eventually, contain at least one shiny gold
 * bag?)
 *
 * In the above rules, the following options would be available to you:
 *
 *      -   A bright white bag, which can hold your shiny gold bag directly.
 *
 *      -   A muted yellow bag, which can hold your shiny gold bag directly,
 *          plus some other bags.
 *
 *      -   A dark orange bag, which can hold bright white and muted yellow
 *          bags, either of which could then hold your shiny gold bag.
 *
 *      -   A light red bag, which can hold bright white and muted yellow bags,
 *          either of which could then hold your shiny gold bag.
 *
 * So, in this example, the number of bag colors that can eventually contain at
 * least one shiny gold bag is 4.
 *
 * PART 1:  How many bag colors can eventually contain at least one shiny gold
 *          bag?
 */

use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

#[derive(Debug, PartialEq)]
pub struct BagOfHolding {
    pub direct_contents: HashMap<String, usize>,
}

#[derive(Debug, PartialEq)]
pub struct LuggageProcessing {
    pub bags: HashMap<String, BagOfHolding>,
}

impl BagOfHolding {
    pub fn new(bag_contents: &str) -> Self {
        let re_bg_conts = Regex::new(r"(\d+) ([a-z ]+) bag[s]?").unwrap();
        let mut direct_contents = HashMap::new();

        /* Extract every bag name and their count. */
        for (_, [bag_num, cnt_bag_name]) in
            re_bg_conts.captures_iter(bag_contents).map(|x| x.extract())
        {
            direct_contents.insert(
                String::from(cnt_bag_name),
                bag_num.parse::<usize>().unwrap(),
            );
        }
        return BagOfHolding { direct_contents };
    }
}

impl LuggageProcessing {
    pub fn new(data_file: &str) -> Self {
        let mut bags = HashMap::new();

        for line in read_to_string(data_file).unwrap().lines() {
            let (bag_name, bag_contents) = line.split_once(" bags contain ").unwrap();
            bags.insert(bag_name.to_string(), BagOfHolding::new(bag_contents));
        }
        return LuggageProcessing { bags };
    }

    pub fn is_bag_downstream(
        &self,
        upper_bag: &str,
        lower_bag: &str,
    ) -> core::option::Option<bool> {
        let mut seen_bags = HashSet::new();

        /* Start searching in bags directly below this one. */
        let mut bags_to_explore = self
            .bags
            .get(upper_bag)?
            .direct_contents
            .keys()
            .map(|x| x.clone())
            .collect::<HashSet<String>>();

        while !bags_to_explore.is_empty() {
            let mut new_bags_to_explore = HashSet::new();

            /* Has the bag we are looking for been found */
            if bags_to_explore.contains(lower_bag) {
                return Some(true);
            }

            for exp_bag_name in bags_to_explore.drain() {
                for dwn_bag_name in self.bags.get(&exp_bag_name)?.direct_contents.keys() {
                    if seen_bags.contains(dwn_bag_name) {
                        continue;
                    }
                    new_bags_to_explore.insert(dwn_bag_name.to_string());
                }
                seen_bags.insert(exp_bag_name);
            }
            bags_to_explore = new_bags_to_explore;
        }
        return Some(false);
    }

    pub fn how_many_contain_bag(&self, cont_bag_name: &str) -> usize {
        return self
            .bags
            .keys()
            .filter(|x| self.is_bag_downstream(x, cont_bag_name).unwrap())
            .count();
    }
}

fn main() {
    println!(
        "\nPart 1 = {}",
        LuggageProcessing::new("./data/input_0.txt").how_many_contain_bag("shiny gold")
    );
}
