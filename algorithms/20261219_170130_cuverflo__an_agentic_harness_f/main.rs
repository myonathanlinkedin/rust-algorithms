mod core;

use core::{generate_and_cache, Kernel, KernelCache};

fn main() {
    // Simple sanity checks executed at runtime
    let mut cache = KernelCache::new();

    // Valid kernel
    let k = Kernel::new("vec_add");
    // Build via helper
    let params = vec![
        ("float*".to_string(), "a".to_string()),
        ("float*".to_string(), "b".to_string()),
        ("float*".to_string(), "c".to_string()),
        ("int".to_string(), "n".to_string()),
    ];
    let body = vec![
        "int idx = threadIdx.x + blockIdx.x * blockDim.x;".to_string(),
        "if (idx < n) {".to_string(),
        "c[idx] = a[idx] + b[idx];".to_string(),
        "}".to_string(),
    ];
    let kernel = generate_and_cache(&mut cache, "vec_add", &params, &body).expect("valid kernel");
    assert_eq!(kernel.name, "vec_add");
    assert!(cache.get("vec_add").is_some());

    // Duplicate insertion should fail
    assert!(generate_and_cache(&mut cache, "vec_add", &params, &body).is_err());

    // Invalid kernel: duplicate param name
    let bad_params = vec![
        ("float*".to_string(), "a".to_string()),
        ("float*".to_string(), "a".to_string()),
    ];
    let bad_body = vec!["a[0] = 0.0;".to_string()];
    assert!(generate_and_cache(&mut cache, "bad_kernel", &bad_params, &bad_body).is_err());

    // Invalid kernel: forbidden token
    let bad_body2 = vec!["goto label;".to_string()];
    assert!(generate_and_cache(&mut cache, "bad2", &params, &bad_body2).is_err());

    // Invalid kernel: missing semicolon
    let bad_body3 = vec!["int x = 0".to_string()];
    assert!(generate_and_cache(&mut cache, "bad3", &params, &bad_body3).is_err());

    // Clear cache works
    cache.clear();
    assert!(cache.get("vec_add").is_none());
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_kernel_source_generation() {
        let mut k = Kernel::new("test");
        k.add_param("int", "i");
        k.add_line("int x = i;");
        let src = k.source();
        let expected = "__global__ void test(int i) {\n    int x = i;\n}\n";
        assert_eq!(src, expected);
    }

    #[test]
    fn test_verify_success() {
        let mut k = Kernel::new("ok");
        k.add_param("float*", "ptr");
        k.add_line("ptr[0] = 1.0;");
        assert!(k.verify().is_ok());
    }

    #[test]
    fn test_verify_invalid_name() {
        let mut k = Kernel::new("1bad");
        k.add_param("int", "i");
        k.add_line("i = 0;");
        assert!(k.verify().is_err());
    }

    #[test]
    fn test_verify_duplicate_params() {
        let mut k = Kernel::new("dup");
        k.add_param("int", "x");
        k.add_param("float", "x");
        k.add_line("x = 0;");
        assert!(k.verify().is_err());
    }

    #[test]
    fn test_verify_forbidden_token() {
        let mut k = Kernel::new("asm_test");
        k.add_param("int", "i");
        k.add_line("asm volatile (\"nop\");");
        assert!(k.verify().is_err());
    }

    #[test]
    fn test_verify_missing_semicolon() {
        let mut k = Kernel::new("semi");
        k.add_param("int", "i");
        k.add_line("i = 0");
        assert!(k.verify().is_err());
    }

    #[test]
    fn test_cache_insert_and_get() {
        let mut cache = KernelCache::new();
        let mut k = Kernel::new("store");
        k.add_param("int", "i");
        k.add_line("i = 42;");
        assert!(cache.insert(&k).is_ok());
        let src = cache.get("store").expect("kernel should be cached");
        assert!(src.contains("store"));
    }

    #[test]
    fn test_cache_duplicate_insert() {
        let mut cache = KernelCache::new();
        let mut k1 = Kernel::new("dup");
        k1.add_param("int", "i");
        k1.add_line("i = 1;");
        let mut k2 = Kernel::new("dup");
        k2.add_param("int", "j");
        k2.add_line("j = 2;");
        assert!(cache.insert(&k1).is_ok());
        assert!(cache.insert(&k2).is_err());
    }
}