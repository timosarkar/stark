use std::ops::{Add, Mul};

#[derive(Debug, Clone)]
pub struct Polynomial {
    pub coefficients: Vec<i32>,
}

#[allow(dead_code)]
impl Polynomial {
    pub fn new(coefficients: Vec<i32>) -> Self {
        // Remove trailing zeros
        let mut coefs = coefficients;
        while coefs.len() > 1 && *coefs.last().unwrap() == 0 {
            coefs.pop();
        }
        Polynomial { coefficients: coefs }
    }

    pub fn evaluate(&self, x: i32) -> i32 {
        self.coefficients.iter().enumerate().map(|(i, &coef)| coef * x.pow(i as u32)).sum()
    }

    pub fn degree(&self) -> usize {
        if self.coefficients.is_empty() {
            0
        } else {
            self.coefficients.len() - 1
        }
    }
}

impl Add for Polynomial {
    type Output = Polynomial;

    fn add(self, other: Polynomial) -> Polynomial {
        let max_len = std::cmp::max(self.coefficients.len(), other.coefficients.len());
        let mut result = vec![0; max_len];

        for i in 0..max_len {
            result[i] = self.coefficients.get(i).unwrap_or(&0) + other.coefficients.get(i).unwrap_or(&0);
        }

        Polynomial::new(result)
    }
}

impl Mul for Polynomial {
    type Output = Polynomial;

    fn mul(self, other: Polynomial) -> Polynomial {
        let mut result = vec![0; self.coefficients.len() + other.coefficients.len() - 1];

        for (i, &coef1) in self.coefficients.iter().enumerate() {
            for (j, &coef2) in other.coefficients.iter().enumerate() {
                result[i + j] += coef1 * coef2;
            }
        }

        Polynomial::new(result)
    }
}