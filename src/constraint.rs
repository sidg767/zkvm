use crate::trace::TraceRow;
use crate::instruction::Instruction;
pub trait Constraint {
    fn name(&self) -> &'static str;

    fn check(
        &self,
        current: &TraceRow,
        next: &TraceRow,
    ) -> Result<(), String>;
}
pub struct PCConstraint;

impl Constraint for PCConstraint {

    fn name(&self) -> &'static str {
        "Program Counter"
    }

    fn check(
        &self,
        current: &TraceRow,
        next: &TraceRow,
    ) -> Result<(), String> {

        if next.pc == current.pc + 1 {

            Ok(())

        } else {

            Err(format!(
                "Expected PC {}, got {}",
                current.pc + 1,
                next.pc
            ))

        }
    }
}

pub struct StackDepthConstraint;

impl Constraint for StackDepthConstraint {

    fn name(&self) -> &'static str {
        "Stack Depth"
    }

    fn check(
        &self,
        current: &TraceRow,
        next: &TraceRow,
    ) -> Result<(), String> {

        let expected = match current.instruction {

            Instruction::Push(_) => current.stack_depth + 1,

            Instruction::Add
            | Instruction::Sub
            | Instruction::Mul
            | Instruction::Div => current.stack_depth - 1,

            Instruction::Dup => current.stack_depth + 1,

            Instruction::Swap => current.stack_depth,

            Instruction::Load => current.stack_depth,

            Instruction::Store => current.stack_depth - 2,

            Instruction::Halt => current.stack_depth,
        };

        if next.stack_depth == expected {

            Ok(())

        } else {

            Err(format!(
                "Expected depth {}, got {}",
                expected,
                next.stack_depth
            ))

        }
    }
}
