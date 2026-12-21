mod core;

use core::{create_add_kernel, Kernel};

fn main() {
    // Demonstration: add 2.5 to each element of a 5‑element buffer.
    let mut data = vec![0.0_f32; 5];
    let kernel = create_add_kernel("add_const", 5, 2.5);
    assert!(kernel.verify(data.len()));
    kernel.launch(&mut data);
    for &v in &data {
        assert!((v - 2.5).abs() < f32::EPSILON);
    }
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::core::{create_add_kernel, Kernel};

    #[test]
    fn test_add_kernel_basic() {
        let mut buffer = vec![1.0_f32, 2.0, 3.0];
        let k = create_add_kernel("add_one", 3, 1.0);
        assert!(k.verify(buffer.len()));
        k.launch(&mut buffer);
        assert_eq!(buffer, vec![2.0, 3.0, 4.0]);
    }

    #[test]
    #[should_panic(expected = "requires at least 4 elements")]
    fn test_insufficient_data_panics() {
        let mut buffer = vec![0.0_f32; 3];
        let k = create_add_kernel("add_one", 4, 1.0);
        // This should panic because the buffer is too small.
        k.launch(&mut buffer);
    }

    #[test]
    fn test_verify_true_false() {
        let k = create_add_kernel("verify_test", 10, 0.0);
        assert!(k.verify(10));
        assert!(k.verify(15));
        assert!(!k.verify(9));
    }

    #[test]
    fn test_multiple_kernels_sequential() {
        let mut data = vec![0.0_f32; 6];
        let add_five = create_add_kernel("add_five", 6, 5.0);
        let mul_two = {
            // A kernel that multiplies each element by 2.
            let op = move |buf: &mut [f32], idx: usize| {
                buf[idx] *= 2.0;
            };
            Kernel {
                name: "mul_two".to_string(),
                thread_count: 6,
                operation: Box::new(op),
            }
        };
        add_five.launch(&mut data);
        mul_two.launch(&mut data);
        assert_eq!(data, vec![10.0, 10.0, 10.0, 10.0, 10.0, 10.0]);
    }
}