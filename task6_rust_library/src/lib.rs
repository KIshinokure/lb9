//! Fibonacci library
//! 
//! This library provides a function to compute the nth Fibonacci number.
//! 
//! # Examples
//! 
//! ```
//! use fibonacci_lib::fibonacci;
//! 
//! assert_eq!(fibonacci(0), 0);
//! assert_eq!(fibonacci(1), 1);
//! assert_eq!(fibonacci(10), 55);
//! ```

/// Compute the nth Fibonacci number
/// 
/// Returns the nth Fibonacci number using an iterative approach.
/// For n < 0, returns 0.
/// 
/// # Arguments
/// 
/// * `n` - The position in the Fibonacci sequence (0-indexed)
/// 
/// # Examples
/// 
/// ```
/// let result = fibonacci_lib::fibonacci(7);
/// assert_eq!(result, 13);
/// ```
pub fn fibonacci(n: i32) -> u64 {
    if n <= 0 {
        return 0;
    }
    
    if n == 1 {
        return 1;
    }
    
    let mut prev = 0;
    let mut curr = 1;
    
    for _ in 2..=n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }
    
    curr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fibonacci_zero() {
        assert_eq!(fibonacci(0), 0);
    }

    #[test]
    fn test_fibonacci_one() {
        assert_eq!(fibonacci(1), 1);
    }

    #[test]
    fn test_fibonacci_two() {
        assert_eq!(fibonacci(2), 1);
    }

    #[test]
    fn test_fibonacci_three() {
        assert_eq!(fibonacci(3), 2);
    }

    #[test]
    fn test_fibonacci_four() {
        assert_eq!(fibonacci(4), 3);
    }

    #[test]
    fn test_fibonacci_five() {
        assert_eq!(fibonacci(5), 5);
    }

    #[test]
    fn test_fibonacci_ten() {
        assert_eq!(fibonacci(10), 55);
    }

    #[test]
    fn test_fibonacci_negative() {
        assert_eq!(fibonacci(-5), 0);
    }

    #[test]
    fn test_fibonacci_large() {
        assert_eq!(fibonacci(20), 6765);
        assert_eq!(fibonacci(30), 832040);
    }
}