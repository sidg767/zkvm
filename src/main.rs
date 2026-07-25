mod instruction;
mod memory;
mod program;
mod stack;
mod vm;
mod trace;
use program::sample_program;
use vm::VM;

fn main() {
    let program = sample_program();

    let mut vm = VM::new();

    vm.run(&program);
}