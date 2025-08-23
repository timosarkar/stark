mod air;
mod polynomial;
mod proof;
mod utils;

use air::{AirSpec, QuadraticAir, FibonacciAir};
use proof::verify_stark_proof_with_air;
use utils::hash;

fn main() {
    hash();
    println!("=== STARK with AIR Demo ===\n");
    
    let prime_modulus = 97;
    
    // Demo 1: Quadratic equation AIR
    println!("Demo 1: Quadratic Equation AIR (x^2 - 4 = 0)");
    println!("-------------------------------------------");
    
    let quadratic_air = QuadraticAir::new(4, 4);  // x^2 - 4 = 0
    let witness = 2;  // x = 2 is a solution since 2^2 = 4
    let public_inputs = vec![4];  // The constant c = 4
    
    // Generate execution trace
    let trace = quadratic_air.generate_trace(&[witness], prime_modulus);
    
    println!("Execution trace:");
    for (i, _row) in (0..trace.num_rows).enumerate() {
        print!("Row {}: ", i);
        for column in &trace.columns {
            print!("{}: {}, ", column.name, column.values[i]);
        }
        println!();
    }
    
    // Verify STARK proof
    let result = verify_stark_proof_with_air(&quadratic_air, &trace, &public_inputs, prime_modulus);
    
    if result {
        println!("✓ Quadratic STARK proof verification successful!");
        println!("  The prover demonstrated knowledge of x = {} such that x^2 = 4 (mod 17)", witness);
    } else {
        println!("✗ Quadratic STARK proof verification failed!");
    }
    
    //println!("\n" + &"=".repeat(50) + "\n");
    println!("\n{}\n", "=".repeat(50));

    // Demo 2: Fibonacci AIR  
    println!("Demo 2: Fibonacci Sequence AIR");
    println!("------------------------------");
    
    let fib_air = FibonacciAir::new(191);
    let fib_inputs = vec![1, 1];  // F(0) = 1, F(1) = 1
    
    // Generate execution trace
    let fib_trace = fib_air.generate_trace(&fib_inputs, prime_modulus);
    
    println!("Fibonacci execution trace:");
    if let Some(fib_column) = fib_trace.get_column("fibonacci") {
        for (i, &value) in fib_column.values.iter().enumerate() {
            println!("F({}) = {}", i, value);
        }
    }
    
    // Verify Fibonacci STARK proof
    let fib_result = verify_stark_proof_with_air(&fib_air, &fib_trace, &fib_inputs, prime_modulus);
    
    if fib_result {
        println!("✓ Fibonacci STARK proof verification successful!");
        println!("  The prover demonstrated correct computation of Fibonacci sequence");
    } else {
        println!("✗ Fibonacci STARK proof verification failed!");
    }
    
    //println!("\n" + &"=".repeat(50) + "\n");
    println!("\n{}\n", "=".repeat(50));
}
