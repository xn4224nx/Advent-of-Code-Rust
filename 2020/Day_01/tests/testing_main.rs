#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::expense_report;

#[test]
fn expense_report_exp0() {
    assert_eq!(expense_report("./data/example_0.txt", 2020), 514579);
}
