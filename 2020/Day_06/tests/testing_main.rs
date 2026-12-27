#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::{PopulationAudit, SurveyGroup};

#[test]
fn new_survey_group_exp0() {
    assert_eq!(
        SurveyGroup::new(concat!("abcx\n", "abcy\n", "abcz\n",)),
        SurveyGroup {
            answers: vec![
                vec!['a', 'b', 'c', 'x'],
                vec!['a', 'b', 'c', 'y'],
                vec!['a', 'b', 'c', 'z'],
            ],
        }
    );
}

#[test]
fn new_survey_group_exp1() {
    assert_eq!(
        SurveyGroup::new("abc\n"),
        SurveyGroup {
            answers: vec![vec!['a', 'b', 'c']],
        }
    );
}

#[test]
fn new_survey_group_exp2() {
    assert_eq!(
        SurveyGroup::new(concat!("a\nb\nc\n",)),
        SurveyGroup {
            answers: vec![vec!['a',], vec!['b',], vec!['c',],],
        }
    );
}

#[test]
fn new_survey_group_exp3() {
    assert_eq!(
        SurveyGroup::new(concat!("ab\n", "ac\n")),
        SurveyGroup {
            answers: vec![vec!['a', 'b',], vec!['a', 'c'],],
        }
    );
}

#[test]
fn new_survey_group_exp4() {
    assert_eq!(
        SurveyGroup::new("a\na\na\na\n"),
        SurveyGroup {
            answers: vec![vec!['a',], vec!['a',], vec!['a',], vec!['a',],],
        }
    );
}

#[test]
fn new_survey_group_exp5() {
    assert_eq!(
        SurveyGroup::new(concat!("b\n",)),
        SurveyGroup {
            answers: vec![vec!['b'],],
        }
    );
}

#[test]
fn unique_answers_count_exp0() {
    assert_eq!(
        SurveyGroup {
            answers: vec![
                vec!['a', 'b', 'c', 'x'],
                vec!['a', 'b', 'c', 'y'],
                vec!['a', 'b', 'c', 'z'],
            ],
        }
        .unique_answers_count(),
        6
    );
}

#[test]
fn unique_answers_count_exp1() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['a', 'b', 'c']],
        }
        .unique_answers_count(),
        3
    );
}

#[test]
fn unique_answers_count_exp2() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['a',], vec!['b',], vec!['c',],],
        }
        .unique_answers_count(),
        3
    );
}

#[test]
fn unique_answers_count_exp3() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['a', 'b',], vec!['a', 'c'],],
        }
        .unique_answers_count(),
        3
    );
}

#[test]
fn unique_answers_count_exp4() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['a',], vec!['a',], vec!['a',], vec!['a',],],
        }
        .unique_answers_count(),
        1
    );
}

#[test]
fn unique_answers_count_exp5() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['b'],],
        }
        .unique_answers_count(),
        1
    );
}

#[test]
fn universal_answer_count_exp0() {
    assert_eq!(
        SurveyGroup {
            answers: vec![
                vec!['a', 'b', 'c', 'x'],
                vec!['a', 'b', 'c', 'y'],
                vec!['a', 'b', 'c', 'z'],
            ],
        }
        .universal_answer_count(),
        3
    );
}

#[test]
fn universal_answer_count_exp1() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['a', 'b', 'c']],
        }
        .universal_answer_count(),
        3
    );
}

#[test]
fn universal_answer_count_exp2() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['a',], vec!['b',], vec!['c',],],
        }
        .universal_answer_count(),
        0
    );
}

#[test]
fn universal_answer_count_exp3() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['a', 'b',], vec!['a', 'c'],],
        }
        .universal_answer_count(),
        1
    );
}

#[test]
fn universal_answer_count_exp4() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['a',], vec!['a',], vec!['a',], vec!['a',],],
        }
        .universal_answer_count(),
        1
    );
}

#[test]
fn universal_answer_count_exp5() {
    assert_eq!(
        SurveyGroup {
            answers: vec![vec!['b'],],
        }
        .universal_answer_count(),
        1
    );
}

#[test]
fn new_population_audit_exp0() {
    assert_eq!(
        PopulationAudit::new("./data/example_0.txt"),
        PopulationAudit {
            all_responses: vec![SurveyGroup {
                answers: vec![
                    vec!['a', 'b', 'c', 'x'],
                    vec!['a', 'b', 'c', 'y'],
                    vec!['a', 'b', 'c', 'z'],
                ],
            }],
        }
    );
}

#[test]
fn new_population_audit_exp1() {
    assert_eq!(
        PopulationAudit::new("./data/example_1.txt"),
        PopulationAudit {
            all_responses: vec![
                SurveyGroup {
                    answers: vec![vec!['a', 'b', 'c']],
                },
                SurveyGroup {
                    answers: vec![vec!['a',], vec!['b',], vec!['c',],],
                },
                SurveyGroup {
                    answers: vec![vec!['a', 'b',], vec!['a', 'c'],],
                },
                SurveyGroup {
                    answers: vec![vec!['a',], vec!['a',], vec!['a',], vec!['a',],],
                },
                SurveyGroup {
                    answers: vec![vec!['b'],],
                },
            ],
        }
    );
}

#[test]
fn group_answer_sum_exp0() {
    assert_eq!(
        PopulationAudit::new("./data/example_0.txt").group_answer_sum(),
        6
    );
}

#[test]
fn group_answer_sum_exp1() {
    assert_eq!(
        PopulationAudit::new("./data/example_1.txt").group_answer_sum(),
        11
    );
}

#[test]
fn group_universal_sum_exp0() {
    assert_eq!(
        PopulationAudit::new("./data/example_0.txt").group_universal_sum(),
        3
    );
}

#[test]
fn group_universal_sum_exp1() {
    assert_eq!(
        PopulationAudit::new("./data/example_1.txt").group_universal_sum(),
        6
    );
}
