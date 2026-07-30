use crate::constraint::{Constraint, PCConstraint, StackDepthConstraint};

use crate::trace::ExecutionTrace;

pub struct Verifier;

impl Verifier {
    pub fn verify(trace: &ExecutionTrace) -> bool {
        let constraints: Vec<Box<dyn Constraint>> =
            vec![Box::new(PCConstraint), Box::new(StackDepthConstraint)];

        println!("\n===== VERIFYING =====");

        for window in trace.rows.windows(2) {
            let current = &window[0];
            let next = &window[1];

            for constraint in &constraints {
                if let Err(err) = constraint.check(current, next) {
                    println!("{} failed:", constraint.name());
                    println!("{}", err);
                    return false;
                }
            }
        }

        println!("All constraints passed.");
        true
    }
}
