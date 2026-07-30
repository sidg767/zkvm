#[derive(Debug, Clone)]
pub enum Instruction {
    Push(u64),
    Add,
    Sub,
    Mul,
    Div,
    Dup,
    Swap,
    Load,
    Store,
    Halt,
}
