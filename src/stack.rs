pub struct Stack {
    data: Vec<u64>,
}

impl Stack {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn push(&mut self, value: u64) {
        self.data.push(value);
    }

    pub fn pop(&mut self) -> u64 {
        self.data.pop().expect("Stack underflow")
    }

    pub fn peek(&self) -> u64 {
        *self.data.last().expect("Empty stack")
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn swap(&mut self) {
        let n = self.data.len();

        if n < 2 {
            panic!("Need two elements");
        }

        self.data.swap(n - 1, n - 2);
    }

    pub fn print(&self) {
        println!("{:?}", self.data);
    }

    pub fn top(&self) -> u64 {
        *self.data.last().unwrap_or(&0)
    }

    pub fn second(&self) -> u64 {
        if self.data.len() >= 2 {
            self.data[self.data.len() - 2]
        } else {
            0
        }
    }
}
