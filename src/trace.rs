use crate::instruction::Instruction;

#[derive(Debug, Clone)]
pub struct TraceRow {
     pub cycle: usize,
    pub pc: usize,

    pub instruction: Instruction,

    pub stack_depth: usize,
    pub stack_top: u64,
    pub stack_second: u64,

    pub memory: [u64; 256],
}

pub struct ExecutionTrace {
    pub rows: Vec<TraceRow>,
}

impl ExecutionTrace {
    pub fn new() -> Self {
        Self { rows: Vec::new() }
    }

    pub fn add_row(&mut self, row: TraceRow) {
        self.rows.push(row);
    }

    pub fn print(&self) {
        println!("\n===== EXECUTION TRACE =====");

        println!(
            "{:<5} {:<5} {:<12} {:<8} {:<8} {:<8}",
            "CYC",
            "PC",
            "INST",
            "DEPTH",
            "TOP",
            "SECOND"
        );

        for row in &self.rows {
            println!(
                "{:<5} {:<5} {:<12} {:<8} {:<8} {:<8}",
                row.cycle,
                row.pc,
                format!("{:?}", row.instruction),
                row.stack_depth,
                row.stack_top,
                row.stack_second,
            );
        }
    }
}