mod constraint;
mod instruction;
mod memory;
mod program;
mod stack;
mod trace;
mod verifier;
mod vm;

use program::sample_program;
use verifier::Verifier;
use vm::VM;

fn main() {
    let program = sample_program();

    let mut vm = VM::new();

    vm.run(&program);

    Verifier::verify(&vm.trace);
}
