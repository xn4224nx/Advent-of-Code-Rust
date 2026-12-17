#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::ExpensesReport;

#[test]
fn new_expenses_report_exp0() {
    assert_eq!(
        ExpensesReport::new("./data/example_0.txt"),
        ExpensesReport {
            entries: vec![1721, 979, 366, 299, 675, 1456]
        }
    );
}

#[test]
fn entry_sum_exp0() {
    assert_eq!(
        ExpensesReport::new("./data/example_0.txt")
            .entry_sum(2020)
            .unwrap(),
        514579
    );
}

#[test]
fn triple_entry_sum_exp0() {
    assert_eq!(
        ExpensesReport::new("./data/example_0.txt")
            .triple_entry_sum(2020)
            .unwrap(),
        241861950
    );
}
