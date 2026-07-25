use crate::instruction::Instruction;
use crate::memory::Memory;
use crate::stack::Stack;

pub struct VM {
    pub pc: usize,
    pub stack: Stack,
    pub memory: Memory,
}

impl VM {
    pub fn new() -> Self {
        Self {
            pc: 0,
            stack: Stack::new(),
            memory: Memory::new(),
        }
    }

    pub fn run(&mut self, program: &[Instruction]) {
        loop {
            let instruction = &program[self.pc];

            println!("PC {} {:?}", self.pc, instruction);

            match instruction {
                Instruction::Push(x) => {
                    self.stack.push(*x);
                }

                Instruction::Add => {
                    let b = self.stack.pop();
                    let a = self.stack.pop();
                    self.stack.push(a + b);
                }

                Instruction::Sub => {
                    let b = self.stack.pop();
                    let a = self.stack.pop();
                    self.stack.push(a - b);
                }

                Instruction::Mul => {
                    let b = self.stack.pop();
                    let a = self.stack.pop();
                    self.stack.push(a * b);
                }

                Instruction::Div => {
                    let b = self.stack.pop();
                    let a = self.stack.pop();
                    self.stack.push(a / b);
                }

                Instruction::Dup => {
                    let x = self.stack.peek();
                    self.stack.push(x);
                }

                Instruction::Swap => {
                    self.stack.swap();
                }

                Instruction::Load => {
                    let addr = self.stack.pop() as usize;
                    let value = self.memory.load(addr);
                    self.stack.push(value);
                }

                Instruction::Store => {
                    let addr = self.stack.pop() as usize;
                    let value = self.stack.pop();
                    self.memory.store(addr, value);
                }

                Instruction::Halt => {
                    println!("Program halted.");
                    break;
                }
            }

            self.stack.print();

            self.pc += 1;
        }
    }
}