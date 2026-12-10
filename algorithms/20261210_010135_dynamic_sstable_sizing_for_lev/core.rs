pub mod core {
    #[derive(Debug, Clone, PartialEq)]
    pub struct SSTable {
        pub size: usize,

    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct Level {
        pub index: usize,
        pub sstables: Vec<SSTable>,
        pub target_total: usize,

    }

    impl Level {
        /// Create a new level.
        /// `base_size` is the target size for level 0.
        /// `size_ratio` is the multiplicative factor between consecutive levels.
        pub fn new(index: usize, base_size: usize, size_ratio: usize) -> Self {
            let target_total = base_size.saturating_mul(size_ratio.pow(index as u32));
            Level {
                index,
                sstables: Vec::new(),
                target_total,
            }
        }

        /// Current total size of all SSTables in this level.
        pub fn current_total(&self) -> usize {
            self.sstables.iter().map(|s| s.size).sum()
        }

        /// Add an SSTable of the given size.
        pub fn add_sstable(&mut self, size: usize) {
            self.sstables.push(SSTable { size });
        }

        /// Given a desired new SSTable size, compute the size that will keep the level
        /// within its target total size. If the desired size would exceed the target,
        /// the size is reduced to the maximum allowed; otherwise the desired size is kept.
        pub fn adjusted_size(&self, desired: usize) -> usize {
            let current = self.current_total();
            if current >= self.target_total {
                // No room left; the new table must be size 0.
                0
            } else {
                let remaining = self.target_total - current;
                if desired > remaining {
                    remaining
                } else {
                    desired
                }
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct LSMTree {
        pub base_size: usize,
        pub size_ratio: usize,
        pub levels: Vec<Level>,

    }

    impl LSMTree {
        /// Construct an LSM tree with `num_levels` levels.
        /// `base_size` is the target total size for level 0.
        /// `size_ratio` is the factor by which each deeper level's target grows.
        pub fn new(num_levels: usize, base_size: usize, size_ratio: usize) -> Self {
            assert!(num_levels > 0, "LSMTree must have at least one level");
            assert!(size_ratio > 0, "size_ratio must be positive");
            let mut levels = Vec::with_capacity(num_levels);
            for i in 0..num_levels {
                levels.push(Level::new(i, base_size, size_ratio));
            }
            LSMTree {
                base_size,
                size_ratio,
                levels,
            }
        }

        /// Return the target total size for a given level index.
        pub fn level_target(&self, level_idx: usize) -> usize {
            self.base_size.saturating_mul(self.size_ratio.pow(level_idx as u32))
        }

        /// Add a new SSTable to `level_idx` with a desired size.
        /// The function returns the actual size that was inserted after
        /// applying level‑aware dynamic sizing.
        pub fn add_sstable(&mut self, level_idx: usize, desired_size: usize) -> usize {
            assert!(
                level_idx < self.levels.len(),
                "level index out of bounds"
            );
            let level = &mut self.levels[level_idx];
            let actual = level.adjusted_size(desired_size);
            if actual > 0 {
                level.add_sstable(actual);
            }
            actual
        }

        /// Total size of all SSTables across all levels.
        pub fn total_size(&self) -> usize {
            self.levels.iter().map(|lvl| lvl.current_total()).sum()
        }

        /// Retrieve the number of SSTables stored in a specific level.
        pub fn sstable_count(&self, level_idx: usize) -> usize {
            assert!(
                level_idx < self.levels.len(),
                "level index out of bounds"
            );
            self.levels[level_idx].sstables.len()
        }
    }
}