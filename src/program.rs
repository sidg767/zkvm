use crate::instruction::Instruction;

pub fn sample_program() -> Vec<Instruction> {
    vec![
        Instruction::Push(5),
        Instruction::Push(7),
        Instruction::Add,

        Instruction::Push(3),
        Instruction::Mul,

        Instruction::Halt,
    ]
}