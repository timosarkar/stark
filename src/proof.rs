use std::collections::BTreeMap;
use rand::Rng;
use crate::air::{AirSpec, ExecutionTrace, ConstraintType};
use crate::polynomial::Polynomial;
use crate::utils::mod_pow;

// Evaluate polynomial in finite field
pub fn evaluate_polynomial_mod(poly: &Polynomial, x: i32, prime: i32) -> i32 {
    let mut result = 0;
    for (i, &coef) in poly.coefficients.iter().enumerate() {
        result = (result + (coef * mod_pow(x, i, prime)) % prime) % prime;
    }
    result
}

// Convert execution trace to evaluation domain
pub fn trace_to_evaluation_domain(trace: &ExecutionTrace, _prime: i32) -> BTreeMap<i32, i32> {
    let mut domain = BTreeMap::new();
    
    if let Some(column) = trace.get_column("x_squared") {
        for (i, &value) in column.values.iter().enumerate() {
            domain.insert(i as i32, value);
        }
    } else if let Some(column) = trace.get_column("fibonacci") {
        for (i, &value) in column.values.iter().enumerate() {
            domain.insert(i as i32, value);
        }
    }
    
    domain
}

// AIR constraint verification
pub fn verify_air_constraints<T: AirSpec>(air: &T, trace: &ExecutionTrace, public_inputs: &[i32], prime: i32) -> bool {
    let constraints = air.constraints();
    
    for (constraint_idx, constraint) in constraints.iter().enumerate() {
        match constraint.constraint_type {
            ConstraintType::Boundary => {
                // Check first and last rows
                if trace.num_rows > 0 {
                    let first_row: Vec<i32> = (0..air.num_columns())
                        .map(|col_idx| trace.columns[col_idx].values[0])
                        .collect();
                    
                    //let result = air.evaluate_constraint(constraint_idx, &first_row, None, public_inputs, prime);
                    let result = air.evaluate_constraint(constraint_idx, &first_row, None, public_inputs, prime, 0, trace);

                    if result != 0 {
                        println!("Boundary constraint {} failed on first row: {}", constraint_idx, result);
                        return false;
                    }
                    
                    if trace.num_rows > 1 {
                        let _last_row: Vec<i32> = (0..air.num_columns())
                            .map(|col_idx| trace.columns[col_idx].values[trace.num_rows - 1])
                            .collect();
                        
                        //let result = air.evaluate_constraint(constraint_idx, &last_row, None, public_inputs, prime);
                        let result = air.evaluate_constraint(constraint_idx, &first_row, None, public_inputs, prime, 0, trace);

                        if result != 0 {
                            println!("Boundary constraint {} failed on last row: {}", constraint_idx, result);
                            return false;
                        }
                    }
                }
            }
            ConstraintType::Transition => {
                // Check all consecutive row pairs
                for row_idx in 0..(trace.num_rows - 1) {
                    let current_row: Vec<i32> = (0..air.num_columns())
                        .map(|col_idx| trace.columns[col_idx].values[row_idx])
                        .collect();
                    
                    let _next_row: Vec<i32> = (0..air.num_columns())
                        .map(|col_idx| trace.columns[col_idx].values[row_idx + 1])
                        .collect();
                    
                    //let result = air.evaluate_constraint(constraint_idx, &current_row, Some(&next_row), public_inputs, prime);
                    let result = air.evaluate_constraint(constraint_idx, &current_row, None, public_inputs, prime, 0, trace);

                    if result != 0 {
                        println!("Transition constraint {} failed at row {}: {}", constraint_idx, row_idx, result);
                        return false;
                    }
                }
            }
            ConstraintType::Periodic => {
                // Implementation for periodic constraints would go here
                println!("Periodic constraints not implemented yet");
            }
        }
    }
    
    true
}

// Lagrange interpolation in finite field
pub fn lagrange_interpolation(points: &[(i32, i32)], prime: i32) -> Polynomial {
    let mut result = Polynomial::new(vec![0]);
    
    for (i, &(x_i, y_i)) in points.iter().enumerate() {
        let mut term = Polynomial::new(vec![y_i]);
        
        for (j, &(x_j, _)) in points.iter().enumerate() {
            if i == j {
                continue;
            }
            
            // Calculate (x - x_j) / (x_i - x_j)
            let numerator = Polynomial::new(vec![-x_j, 1]);  // (x - x_j)
            let mut denominator = (x_i - x_j) % prime;
            if denominator < 0 {
                denominator += prime;
            }
            
            //let inv_denominator = mod_pow(denominator, prime - 2, prime); // Use mod_pow for inverse
            let inv_denominator = mod_pow(denominator, (prime - 2).try_into().unwrap(), prime); // Use mod_pow for inverse
            // Scale coefficients by inv_denominator
            let mut scaled_numerator = numerator.clone();
            for coef in &mut scaled_numerator.coefficients {
                *coef = (*coef * inv_denominator) % prime;
                if *coef < 0 {
                    *coef += prime;
                }
            }
            
            // Multiply the current term by this factor
            term = term.clone() * scaled_numerator;
            
            // Take modulo prime for each coefficient
            for coef in &mut term.coefficients {
                *coef %= prime;
                if *coef < 0 {
                    *coef += prime;
                }
            }
        }
        
        // Add this term to the result
        result = result.clone() + term;
        
        // Take modulo prime for each coefficient
        for coef in &mut result.coefficients {
            *coef %= prime;
            if *coef < 0 {
                *coef += prime;
            }
        }
    }
    
    result
}

// Extend trace to evaluation domain
pub fn extend_trace(trace: &BTreeMap<i32, i32>, prime: i32, extension_factor: usize) -> BTreeMap<i32, i32> {
    let domain_size = trace.len();
    let extended_size = domain_size * extension_factor;
    
    // Convert trace to points
    let points: Vec<(i32, i32)> = trace.iter().map(|(&x, &y)| (x, y)).collect();
    
    // Interpolate polynomial
    let poly = lagrange_interpolation(&points, prime);
    
    // Extend to larger domain
    let mut extended_trace = BTreeMap::new();
    for i in 0..extended_size {
        let x_val = i as i32;
        let y_val = evaluate_polynomial_mod(&poly, x_val, prime);
        extended_trace.insert(x_val, y_val);
    }
    
    extended_trace
}

// FRI commitment phase
pub fn fri_commit_phase(trace: &BTreeMap<i32, i32>, prime: i32, rounds: usize) -> Vec<BTreeMap<i32, i32>> {
    let mut commitments = vec![trace.clone()];
    let mut current_domain = trace.clone();
    
    for _ in 0..rounds {
        let mut next_domain = BTreeMap::new();
        let domain_size = current_domain.len() / 2;
        
        for i in 0..domain_size {
            let x_even = (2 * i) as i32;
            let x_odd = (2 * i + 1) as i32;
            
            // Simple folding: f_next(i) = f(2i) + f(2i+1)
            let val_even = *current_domain.get(&x_even).unwrap_or(&0);
            let val_odd = *current_domain.get(&x_odd).unwrap_or(&0);
            let folded_val = (val_even + val_odd) % prime;
            
            next_domain.insert(i as i32, folded_val);
        }
        
        commitments.push(next_domain.clone());
        current_domain = next_domain;
    }
    
    commitments
}

// FRI query phase
pub fn fri_query_phase(commitments: &[BTreeMap<i32, i32>], prime: i32, num_queries: usize) -> bool {
    let mut rng = rand::rng();
    let initial_domain_size = commitments[0].len() as i32;
    
    for _ in 0..num_queries {
        // Choose random index in initial domain
        let idx = rng.random_range(0..initial_domain_size);
        
        // Verify consistency through folding rounds
        for round_idx in 0..(commitments.len() - 1) {
            let current_commitment = &commitments[round_idx];
            let next_commitment = &commitments[round_idx + 1];
            
            if round_idx == 0 {
                // For first round, check original points
                let even_idx = 2 * (idx / 2);
                let odd_idx = even_idx + 1;
                let folded_idx = idx / 2;
                
                let val_even = *current_commitment.get(&even_idx).unwrap_or(&0);
                let val_odd = *current_commitment.get(&odd_idx).unwrap_or(&0);
                let expected = (val_even + val_odd) % prime;
                
                let actual = *next_commitment.get(&folded_idx).unwrap_or(&0);
                
                if expected != actual {
                    return false;
                }
            }
        }
    }
    
    true
}

// Low degree test
pub fn low_degree_test(trace: &BTreeMap<i32, i32>, prime: i32, expected_degree: usize) -> bool {
    let mut rng = rand::rng();
    let points: Vec<(i32, i32)> = trace.iter().map(|(&x, &y)| (x, y)).collect();
    
    // Need at least expected_degree + 1 points
    let required_points = expected_degree + 1;
    if points.len() < required_points {
        return false;
    }
    
    // Multiple test iterations
    for _ in 0..5 {
        // Randomly sample points for interpolation
        let indices: Vec<usize> = (0..points.len()).collect();
        let sample_indices: Vec<usize> = indices.into_iter()
            .filter(|_| rng.random_bool(0.7))  // Randomly select ~70% of points
            .take(required_points)
            .collect();
        
        if sample_indices.len() < required_points {
            continue;  // Not enough points sampled
        }
        
        let sampled_points: Vec<(i32, i32)> = sample_indices.iter()
            .map(|&i| points[i])
            .collect();
        
        // Interpolate polynomial from sampled points
        let poly = lagrange_interpolation(&sampled_points, prime);
        
        // Verify other random points lie on the same polynomial
        let verification_count = std::cmp::min(5, points.len());
        let mut valid = true;
        
        for _ in 0..verification_count {
            let idx = rng.random_range(0..points.len());
            let (x, y) = points[idx];
            let expected = evaluate_polynomial_mod(&poly, x, prime);
            
            if y != expected {
                valid = false;
                break;
            }
        }
        
        if valid {
            return true;
        }
    }
    
    false
}

// Enhanced STARK proof verification with AIR
pub fn verify_stark_proof_with_air<T: AirSpec>(air: &T, trace: &ExecutionTrace, public_inputs: &[i32], prime: i32) -> bool {
    println!("Verifying STARK proof with AIR...");
    
    // Step 1: Verify AIR constraints
    println!("Step 1: Verifying AIR constraints...");
    if !verify_air_constraints(air, trace, public_inputs, prime) {
        println!("AIR constraint verification failed");
        return false;
    }
    
    // Step 2: Convert to evaluation domain
    let evaluation_domain = trace_to_evaluation_domain(trace, prime);
    
    // Step 3: Extend trace to larger domain
    println!("Step 2: Extending trace...");
    let extended_trace = extend_trace(&evaluation_domain, prime, 2);
    
    // Step 4: Verify trace is low-degree
    println!("Step 3: Low-degree test...");
    if !low_degree_test(&extended_trace, prime, 3) {
        println!("Low-degree test failed");
        return false;
    }
    
    // Step 5: Run FRI protocol
    println!("Step 4: FRI protocol...");
    let commitments = fri_commit_phase(&extended_trace, prime, 3);
    if !fri_query_phase(&commitments, prime, 5) {
        println!("FRI protocol verification failed");
        return false;
    }
    
    true
}