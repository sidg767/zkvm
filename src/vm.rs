use crate::instruction::Instruction;
use crate::memory::Memory;
use crate::stack::Stack;
use crate::trace::{ExecutionTrace, TraceRow};
pub struct VM {
    pub pc: usize,
    pub stack: Stack,
    pub memory: Memory,
    pub trace: ExecutionTrace,
    cycle: usize,
}

impl VM {
    pub fn new() -> Self {
        Self {
            pc: 0,
            stack: Stack::new(),
            memory: Memory::new(),
            trace: ExecutionTrace::new(),
            cycle: 0,
        }
    }

    pub fn run(&mut self, program: &[Instruction]) {
        loop {
            if self.pc >= program.len() {
                break;
            }

            let instruction = program[self.pc].clone();

            // Snapshot BEFORE execution
            let row = TraceRow {
                cycle: self.cycle,
                pc: self.pc,
                instruction: instruction.clone(),

                stack_depth: self.stack.len(),
                stack_top: self.stack.top(),
                stack_second: self.stack.second(),

                memory: self.memory.snapshot(),
            };

            self.trace.add_row(row);

            println!("PC {} {:?}", self.pc, instruction);

            match instruction {
                Instruction::Push(x) => {
                    self.stack.push(x);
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

                    self.trace.print();

                    break;
                }
            }

            self.stack.print();

            self.cycle += 1;
            self.pc += 1;
        }
    }
}