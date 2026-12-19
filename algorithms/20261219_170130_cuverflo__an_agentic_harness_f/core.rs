pub mod core {
    use std::collections::HashMap;

    #[derive(Debug, Clone, PartialEq)]
    pub struct Kernel {
        pub name: String,
        pub params: Vec<(String, String)>, // (type, name)
        pub body: Vec<String>,

    }

    impl Kernel {
        pub fn new(name: &str) -> Self {
            Self {
                name: name.to_string(),
                params: Vec::new(),
                body: Vec::new(),
            }
        }

        pub fn add_param(&mut self, ty: &str, name: &str) {
            self.params.push((ty.to_string(), name.to_string()));
        }

        pub fn add_line(&mut self, line: &str) {
            self.body.push(line.to_string());
        }

        /// Generate a CUDA‑C like source string.
        pub fn source(&self) -> String {
            let mut src = String::new();
            src.push_str("__global__ void ");
            src.push_str(&self.name);
            src.push('(');
            for (i, (ty, name)) in self.params.iter().enumerate() {
                if i > 0 {
                    src.push_str(", ");
                }
                src.push_str(ty);
                src.push(' ');
                src.push_str(name);
            }
            src.push_str(") {\n");
            for line in &self.body {
                src.push_str("    ");
                src.push_str(line);
                src.push('\n');
            }
            src.push_str("}\n");
            src
        }

        /// Verify kernel according to simple static rules.
        pub fn verify(&self) -> Result<(), String> {
            // Rule 1: name must be a valid identifier (non‑empty, starts with alphabetic or _)
            if self.name.is_empty()
                || !(self.name
                    .chars()
                    .next()
                    .unwrap()
                    .is_ascii_alphabetic()
                    || self.name.chars().next().unwrap() == '_')
            {
                return Err("Kernel name must start with a letter or '_'".into());
            }

            // Rule 2: parameter names must be unique and valid identifiers
            let mut seen = std::collections::HashSet::new();
            for (_, pname) in &self.params {
                if pname.is_empty()
                    || !(pname
                        .chars()
                        .next()
                        .unwrap()
                        .is_ascii_alphabetic()
                        || pname.chars().next().unwrap() == '_')
                {
                    return Err(format!("Invalid parameter name '{}'", pname));
                }
                if !seen.insert(pname) {
                    return Err(format!("Duplicate parameter name '{}'", pname));
                }
            }

            // Rule 3: body must contain at least one statement
            if self.body.is_empty() {
                return Err("Kernel body cannot be empty".into());
            }

            // Rule 4: forbid certain tokens (e.g., goto, asm)
            let forbidden = ["goto", "asm", "inline_asm"];
            for (idx, line) in self.body.iter().enumerate() {
                for token in &forbidden {
                    if line.contains(token) {
                        return Err(format!(
                            "Forbidden token '{}' in line {}",
                            token,
                            idx + 1
                        ));
                    }
                }
                // Simple syntax check: lines ending with ';' unless they are block delimiters
                let trimmed = line.trim();
                if !(trimmed.ends_with('{')
                    || trimmed.ends_with('}')
                    || trimmed.ends_with(';'))
                {
                    return Err(format!(
                        "Line {} does not end with ';' or a brace: '{}'",
                        idx + 1,
                        line
                    ));
                }
            }

            Ok(())
        }
    }

    #[derive(Debug, Default)]
    pub struct KernelCache {
        pub map: HashMap<String, String>, // name -> source

    }

    impl KernelCache {
        pub fn new() -> Self {
            Self {
                map: HashMap::new(),
            }
        }

        /// Insert a verified kernel. Returns false if a kernel with the same name already exists.
        pub fn insert(&mut self, kernel: &Kernel) -> Result<(), String> {
            kernel.verify()?;
            let src = kernel.source();
            if self.map.contains_key(&kernel.name) {
                return Err(format!("Kernel '{}' already cached", kernel.name));
            }
            self.map.insert(kernel.name.clone(), src);
            Ok(())
        }

        pub fn get(&self, name: &str) -> Option<&String> {
            self.map.get(name)
        }

        /// Clear the cache.
        pub fn clear(&mut self) {
            self.map.clear();
        }
    }

    /// Convenience function: build, verify and cache a kernel.
    pub fn generate_and_cache(
        cache: &mut KernelCache,
        name: &str,
        params: &[(String, String)],
        body: &[String],
    ) -> Result<Kernel, String> {
        let mut kernel = Kernel::new(name);
        for (ty, pname) in params {
            kernel.add_param(ty, pname);
        }
        for line in body {
            kernel.add_line(line);
        }
        cache.insert(&kernel)?;
        Ok(kernel)
    }
}

// Re-export for external use
pub use core::*;