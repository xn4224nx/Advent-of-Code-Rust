#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::{Command, GameConsole};

#[test]
fn new_cmd_exp0() {
    assert_eq!(Command::new("nop +0"), Command::Nop(0));
}

#[test]
fn new_cmd_exp1() {
    assert_eq!(Command::new("acc +1"), Command::Acc(1));
}

#[test]
fn new_cmd_exp2() {
    assert_eq!(Command::new("jmp +4"), Command::Jmp(4));
}

#[test]
fn new_cmd_exp3() {
    assert_eq!(Command::new("acc +3"), Command::Acc(3));
}

#[test]
fn new_cmd_exp4() {
    assert_eq!(Command::new("jmp -3"), Command::Jmp(-3));
}

#[test]
fn new_cmd_exp5() {
    assert_eq!(Command::new("acc -99"), Command::Acc(-99));
}

#[test]
fn new_cmd_exp6() {
    assert_eq!(Command::new("acc +1"), Command::Acc(1));
}

#[test]
fn new_cmd_exp7() {
    assert_eq!(Command::new("jmp -4"), Command::Jmp(-4));
}

#[test]
fn new_cmd_exp8() {
    assert_eq!(Command::new("acc +6"), Command::Acc(6));
}

#[test]
fn new_game_console_exp0() {
    assert_eq!(
        GameConsole::new("./data/example_0.txt"),
        GameConsole {
            boot_code: vec![
                Command::Nop(0),
                Command::Acc(1),
                Command::Jmp(4),
                Command::Acc(3),
                Command::Jmp(-3),
                Command::Acc(-99),
                Command::Acc(1),
                Command::Jmp(-4),
                Command::Acc(6),
            ],
            global_value: 0,
            curr_cmd_idx: 0
        }
    );
}

#[test]
fn execute_cmd_exp0() {
    let mut tst = GameConsole {
        boot_code: vec![Command::Acc(1), Command::Acc(2), Command::Acc(3)],
        global_value: 0,
        curr_cmd_idx: 0,
    };
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![Command::Acc(1), Command::Acc(2), Command::Acc(3)],
            global_value: 1,
            curr_cmd_idx: 1,
        }
    );
}

#[test]
fn execute_cmd_exp1() {
    let mut tst = GameConsole {
        boot_code: vec![Command::Acc(0), Command::Acc(0)],
        global_value: 0,
        curr_cmd_idx: 0,
    };
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![Command::Acc(0), Command::Acc(0)],
            global_value: 0,
            curr_cmd_idx: 1,
        }
    );
}

#[test]
fn execute_cmd_exp2() {
    let mut tst = GameConsole {
        boot_code: vec![Command::Acc(-1), Command::Acc(-1), Command::Acc(-1)],
        global_value: 0,
        curr_cmd_idx: 0,
    };
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![Command::Acc(-1), Command::Acc(-1), Command::Acc(-1),],
            global_value: -1,
            curr_cmd_idx: 1,
        }
    );
}

#[test]
fn execute_cmd_exp3() {
    let mut tst = GameConsole {
        boot_code: vec![
            Command::Jmp(2),
            Command::Jmp(4),
            Command::Jmp(4),
            Command::Jmp(4),
        ],
        global_value: 0,
        curr_cmd_idx: 0,
    };
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![
                Command::Jmp(2),
                Command::Jmp(4),
                Command::Jmp(4),
                Command::Jmp(4),
            ],
            global_value: 0,
            curr_cmd_idx: 2,
        }
    );
}

#[test]
fn execute_cmd_exp4() {
    let mut tst = GameConsole {
        boot_code: vec![Command::Jmp(0), Command::Jmp(0), Command::Jmp(0)],
        global_value: 0,
        curr_cmd_idx: 0,
    };
    tst.execute_cmd(false);
    tst.execute_cmd(false);
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![Command::Jmp(0), Command::Jmp(0), Command::Jmp(0)],
            global_value: 0,
            curr_cmd_idx: 0,
        }
    );
}

#[test]
fn execute_cmd_exp5() {
    let mut tst = GameConsole {
        boot_code: vec![
            Command::Jmp(0),
            Command::Jmp(0),
            Command::Jmp(0),
            Command::Jmp(-3),
        ],
        global_value: 0,
        curr_cmd_idx: 3,
    };
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![
                Command::Jmp(0),
                Command::Jmp(0),
                Command::Jmp(0),
                Command::Jmp(-3),
            ],
            global_value: 0,
            curr_cmd_idx: 0,
        }
    );
}

#[test]
fn execute_cmd_exp6() {
    let mut tst = GameConsole {
        boot_code: vec![
            Command::Nop(0),
            Command::Nop(0),
            Command::Nop(0),
            Command::Nop(0),
        ],
        global_value: 0,
        curr_cmd_idx: 0,
    };
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![
                Command::Nop(0),
                Command::Nop(0),
                Command::Nop(0),
                Command::Nop(0),
            ],
            global_value: 0,
            curr_cmd_idx: 1,
        }
    );
}

#[test]
fn execute_cmd_exp7() {
    let mut tst = GameConsole {
        boot_code: vec![
            Command::Nop(1),
            Command::Nop(1),
            Command::Nop(1),
            Command::Nop(1),
        ],
        global_value: 0,
        curr_cmd_idx: 0,
    };
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![
                Command::Nop(1),
                Command::Nop(1),
                Command::Nop(1),
                Command::Nop(1),
            ],
            global_value: 0,
            curr_cmd_idx: 1,
        }
    );
}

#[test]
fn execute_cmd_exp8() {
    let mut tst = GameConsole {
        boot_code: vec![
            Command::Nop(-10),
            Command::Nop(-10),
            Command::Nop(-10),
            Command::Nop(-10),
        ],
        global_value: 0,
        curr_cmd_idx: 0,
    };
    tst.execute_cmd(false);
    assert_eq!(
        tst,
        GameConsole {
            boot_code: vec![
                Command::Nop(-10),
                Command::Nop(-10),
                Command::Nop(-10),
                Command::Nop(-10),
            ],
            global_value: 0,
            curr_cmd_idx: 1,
        }
    );
}

#[test]
fn first_loop_value_exp0() {
    assert_eq!(
        GameConsole::new("./data/example_0.txt").first_loop_value(),
        5
    );
}

#[test]
fn repaired_boot_value_exp0() {
    assert_eq!(
        GameConsole::new("./data/example_0.txt").repaired_boot_value(),
        Some(8)
    );
}
