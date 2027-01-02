/*
 * --- Day 8: Handheld Halting ---
 *
 * Your flight to the major airline hub reaches cruising altitude without
 * incident. While you consider checking the in-flight menu for one of those
 * drinks that come with a little umbrella, you are interrupted by the kid
 * sitting next to you.
 *
 * Their handheld game console won't turn on! They ask if you can take a look.
 *
 * You narrow the problem down to a strange infinite loop in the boot code (your
 * puzzle input) of the device. You should be able to fix it, but first you need
 * to be able to run the code in isolation.
 *
 * The boot code is represented as a text file with one instruction per line of
 * text. Each instruction consists of an operation (acc, jmp, or nop) and an
 * argument (a signed number like +4 or -20).
 *
 *      -   acc increases or decreases a single global value called the
 *          accumulator by the value given in the argument. For example, acc +7
 *          would increase the accumulator by 7. The accumulator starts at 0.
 *          After an acc instruction, the instruction immediately below it is
 *          executed next.
 *
 *      -   jmp jumps to a new instruction relative to itself. The next
 *          instruction to execute is found using the argument as an offset from
 *          the jmp instruction; for example, jmp +2 would skip the next
 *          instruction, jmp +1 would continue to the instruction immediately
 *          below it, and jmp -20 would cause the instruction 20 lines above to
 *          be executed next.
 *
 *      -   nop stands for No OPeration - it does nothing. The instruction
 *          immediately below it is executed next.
 *
 * For example, consider the following program:
 *
 *      nop +0
 *      acc +1
 *      jmp +4
 *      acc +3
 *      jmp -3
 *      acc -99
 *      acc +1
 *      jmp -4
 *      acc +6
 *
 * These instructions are visited in this order:
 *
 *      nop +0  | 1
 *      acc +1  | 2, 8(!)
 *      jmp +4  | 3
 *      acc +3  | 6
 *      jmp -3  | 7
 *      acc -99 |
 *      acc +1  | 4
 *      jmp -4  | 5
 *      acc +6  |
 *
 * First, the nop +0 does nothing. Then, the accumulator is increased from 0 to
 * 1 (acc +1) and jmp +4 sets the next instruction to the other acc +1 near the
 * bottom. After it increases the accumulator from 1 to 2, jmp -4 executes,
 * setting the next instruction to the only acc +3. It sets the accumulator to
 * 5, and jmp -3 causes the program to continue back at the first acc +1.
 *
 * This is an infinite loop: with this sequence of jumps, the program will run
 * forever. The moment the program tries to run any instruction a second time,
 * you know it will never terminate.
 *
 * Immediately before the program would run an instruction a second time, the
 * value in the accumulator is 5.
 *
 * PART 1:  Run your copy of the boot code. Immediately before any instruction
 *          is executed a second time, what value is in the accumulator?
 */

use std::fs::read_to_string;

#[derive(Debug, PartialEq)]
pub enum Command {
    Acc(i32),
    Jmp(i32),
    Nop(i32),
}

#[derive(Debug, PartialEq)]
pub struct GameConsole {
    pub boot_code: Vec<Command>,
    pub global_value: i32,
    pub curr_cmd_idx: usize,
}

impl GameConsole {
    pub fn new(command_file_path: &str) -> Self {
        return GameConsole {
            boot_code: read_to_string(command_file_path)
                .unwrap()
                .lines()
                .map(|x| Command::new(x.trim()))
                .collect(),
            global_value: 0,
            curr_cmd_idx: 0,
        };
    }

    pub fn execute_cmd(&mut self, cmd_idx: usize) {
        match self.boot_code[cmd_idx] {
            Command::Acc(value) => {
                self.global_value += value;
                self.curr_cmd_idx += 1;
            }
            Command::Jmp(value) => {
                if value > 0 {
                    self.curr_cmd_idx += value as usize
                } else {
                    self.curr_cmd_idx = self.curr_cmd_idx.saturating_sub(value.abs() as usize)
                };
            }
            Command::Nop(_) => {
                self.curr_cmd_idx += 1;
            }
        };

        /* Ensure the command index does go beyond the possible commands. */
        self.curr_cmd_idx %= self.boot_code.len()
    }

    pub fn first_loop_value(&mut self) -> i32 {
        let mut used_commands = vec![false; self.boot_code.len()];

        /* Execute commands until a command is attempted a second time. */
        while !used_commands[self.curr_cmd_idx] {
            used_commands[self.curr_cmd_idx] = true;
            self.execute_cmd(self.curr_cmd_idx);
        }
        return self.global_value;
    }
}

impl Command {
    pub fn new(raw_cmd: &str) -> Self {
        let (cmd_name, cmd_value) = raw_cmd.split_once(" ").unwrap();
        let value = cmd_value.parse::<i32>().unwrap();

        return match cmd_name {
            "nop" => Command::Nop(value),
            "acc" => Command::Acc(value),
            "jmp" => Command::Jmp(value),
            _ => panic!("Unrecognised command!"),
        };
    }
}

fn main() {
    println!(
        "\nPart 1 = {}",
        GameConsole::new("./data/input_0.txt").first_loop_value()
    );
}
