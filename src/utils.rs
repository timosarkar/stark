use blake3;

pub fn hash() {
    let hash1 = blake3::hash(b"foobarbaz");
    println!("{}",hash1);
}

// Modular arithmetic utilities
pub fn mod_pow(base: i32, exponent: usize, modulus: i32) -> i32 {
    let mut result = 1;
    let mut base = base % modulus;
    let mut exp = exponent;
    
    while exp > 0 {
        if exp % 2 == 1 {
            result = (result * base) % modulus;
        }
        base = (base * base) % modulus;
        exp /= 2;
    }
    
    result
}