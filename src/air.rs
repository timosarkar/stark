// AIR (Algebraic Intermediate Representation) Module
#![allow(dead_code)]

#[derive(Debug, Clone)]
pub struct TraceColumn {
    pub name: String,
    pub values: Vec<i32>,
}

#[derive(Debug, Clone)]
pub struct ExecutionTrace {
    pub columns: Vec<TraceColumn>,
    pub num_rows: usize,
}

impl ExecutionTrace {
    pub fn new(columns: Vec<TraceColumn>) -> Self {
        let num_rows = if columns.is_empty() { 0 } else { columns[0].values.len() };
        ExecutionTrace { columns, num_rows }
    }

    pub fn get_column(&self, name: &str) -> Option<&TraceColumn> {
        self.columns.iter().find(|col| col.name == name)
    }

    pub fn get_value(&self, column: &str, row: usize) -> Option<i32> {
        self.get_column(column)?.values.get(row).copied()
    }
}

// Constraint types
#[derive(Debug, Clone)]
pub enum ConstraintType {
    Boundary,      // Constraints on first/last row
    Transition,    // Constraints between consecutive rows
    Periodic,      // Constraints that repeat every N steps
}

#[derive(Debug, Clone)]
pub struct Constraint {
    pub constraint_type: ConstraintType,
    pub polynomial_degree: usize,
    pub description: String,
}

// AIR specification trait
pub trait AirSpec {
    fn num_columns(&self) -> usize;
    fn num_public_inputs(&self) -> usize;
    fn constraints(&self) -> Vec<Constraint>;
    fn evaluate_constraint(
        &self,
        constraint_idx: usize,
        current_row: &[i32],
        next_row: Option<&[i32]>,
        public_inputs: &[i32],
        prime: i32,
        row_index: usize,
        trace: &ExecutionTrace,
    ) -> i32;
    fn generate_trace(&self, inputs: &[i32], prime: i32) -> ExecutionTrace;
}

// ---------------------------------
// Quadratic AIR: x^2 - c = 0
// ---------------------------------
#[derive(Debug)]
pub struct QuadraticAir {
    pub constant: i32,
    pub trace_length: usize,
}

impl QuadraticAir {
    pub fn new(constant: i32, trace_length: usize) -> Self {
        QuadraticAir { constant, trace_length }
    }
}

impl AirSpec for QuadraticAir {
    fn num_columns(&self) -> usize { 3 } // x, x^2, intermediate
    fn num_public_inputs(&self) -> usize { 1 } // the constant c

    fn constraints(&self) -> Vec<Constraint> {
        vec![
            Constraint {
                constraint_type: ConstraintType::Boundary,
                polynomial_degree: 1,
                description: "Initial x value".to_string(),
            },
            Constraint {
                constraint_type: ConstraintType::Transition,
                polynomial_degree: 2,
                description: "x_squared = x * x".to_string(),
            },
            Constraint {
                constraint_type: ConstraintType::Boundary,
                polynomial_degree: 1,
                description: "x^2 - c = 0 at last row".to_string(),
            },
        ]
    }

    fn evaluate_constraint(
        &self,
        constraint_idx: usize,
        current_row: &[i32],
        _next_row: Option<&[i32]>,
        public_inputs: &[i32],
        prime: i32,
        _row_index: usize,
        _trace: &ExecutionTrace,
    ) -> i32 {
        match constraint_idx {
            0 => {
                // First row boundary: always satisfied for demo
                (current_row[0] - current_row[0] + prime) % prime
            }
            1 => {
                // Transition: x_squared = x * x
                let x = current_row[0];
                let x_squared = current_row[1];
                (x_squared - (x * x) % prime + prime) % prime
            }
            2 => {
                // Last row boundary: x^2 - c = 0
                let x_squared = current_row[1];
                let c = public_inputs[0];
                (x_squared - c + prime) % prime
            }
            _ => 0,
        }
    }

    fn generate_trace(&self, inputs: &[i32], prime: i32) -> ExecutionTrace {
        let x0 = inputs[0];
        let mut x_col = vec![0; self.trace_length];
        let mut x2_col = vec![0; self.trace_length];
        let mut inter_col = vec![0; self.trace_length];

        x_col[0] = x0 % prime;
        x2_col[0] = (x0 * x0) % prime;
        inter_col[0] = (x2_col[0] - self.constant + prime) % prime;

        for i in 1..self.trace_length {
            x_col[i] = (x_col[i - 1] + 1) % prime;
            x2_col[i] = (x_col[i] * x_col[i]) % prime;
            inter_col[i] = (x2_col[i] - self.constant + prime) % prime;
        }

        ExecutionTrace::new(vec![
            TraceColumn { name: "x".to_string(), values: x_col },
            TraceColumn { name: "x_squared".to_string(), values: x2_col },
            TraceColumn { name: "intermediate".to_string(), values: inter_col },
        ])
    }
}

// ---------------------------------
// Fibonacci AIR
// ---------------------------------
#[derive(Debug)]
pub struct FibonacciAir {
    pub sequence_length: usize,
}

impl FibonacciAir {
    pub fn new(sequence_length: usize) -> Self {
        FibonacciAir { sequence_length }
    }
}

impl AirSpec for FibonacciAir {
    fn num_columns(&self) -> usize { 1 }
    fn num_public_inputs(&self) -> usize { 2 } // F0, F1

    fn constraints(&self) -> Vec<Constraint> {
        vec![
            Constraint {
                constraint_type: ConstraintType::Boundary,
                polynomial_degree: 1,
                description: "F0".to_string(),
            },
            Constraint {
                constraint_type: ConstraintType::Boundary,
                polynomial_degree: 1,
                description: "F1".to_string(),
            },
            Constraint {
                constraint_type: ConstraintType::Transition,
                polynomial_degree: 1,
                description: "F(n+1) = F(n) + F(n-1)".to_string(),
            },
        ]
    }

    fn evaluate_constraint(
        &self,
        constraint_idx: usize,
        current_row: &[i32],
        next_row: Option<&[i32]>,
        public_inputs: &[i32],
        prime: i32,
        row_index: usize,
        trace: &ExecutionTrace,
    ) -> i32 {
        match constraint_idx {
            0 => {
                // F0 boundary
                (current_row[0] - public_inputs[0] + prime) % prime
            }
            1 => {
                // F1 boundary
                (current_row[0] - public_inputs[1] + prime) % prime
            }
            2 => {
                // Transition F(n+1) = F(n) + F(n-1)
                if let Some(next) = next_row {
                    let fn_ = current_row[0];
                    let fn_minus_1 = if row_index == 1 {
                        public_inputs[0]
                    } else {
                        trace.get_value("fibonacci", row_index - 1).unwrap_or(0)
                    };
                    (next[0] - (fn_ + fn_minus_1) % prime + prime) % prime
                } else { 0 }
            }
            _ => 0,
        }
    }

    fn generate_trace(&self, inputs: &[i32], prime: i32) -> ExecutionTrace {
      // Initialize Fibonacci vector with the correct length
      let mut fib = vec![0; self.sequence_length];
  
      // Set first two entries, reduced modulo prime
      if self.sequence_length >= 1 { fib[0] = ((inputs[0] % prime) + prime) % prime; }
      if self.sequence_length >= 2 { fib[1] = ((inputs[1] % prime) + prime) % prime; }
  
      // Generate rest of the sequence modulo prime
      for i in 2..self.sequence_length {
          fib[i] = (fib[i - 1] + fib[i - 2]) % prime;
      }
  
      // Return as a single-column execution trace
      ExecutionTrace::new(vec![
          TraceColumn { name: "fibonacci".to_string(), values: fib },
      ])
  }
  
}
