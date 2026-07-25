use crate::instruction::Instruction;

#[derive(Debug, Clone)]
pub struct TraceRow {
    pub cycle: usize,
    pub pc: usize,
    pub instruction: String,

    pub stack_depth: usize,

    pub top: u64,
    pub second: u64,
}

pub struct ExecutionTrace {
    pub rows: Vec<TraceRow>,
}

impl ExecutionTrace {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
        }
    }

    pub fn add_row(&mut self, row: TraceRow) {
        self.rows.push(row);
    }

    pub fn print(&self) {
        println!("\n===== EXECUTION TRACE =====");

        println!(
            "{:<5} {:<5} {:<15} {:<10} {:<10} {:<10}",
            "CYC", "PC", "INST", "DEPTH", "TOP", "SECOND"
        );

        for row in &self.rows {
            println!(
                "{:<5} {:<5} {:<15} {:<10} {:<10} {:<10}",
                row.cycle,
                row.pc,
                row.instruction,
                row.stack_depth,
                row.top,
                row.second
            );
        }
    }
}