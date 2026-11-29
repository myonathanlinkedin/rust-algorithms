pub struct MemoryPool {
    pub block_size: usize,
    pub capacity: usize,
    pub storage: Vec<u8>,
    pub free_list: Vec<usize>,

}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlockHandle {
    pub index: usize,

}