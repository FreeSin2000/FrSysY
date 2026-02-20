pub struct SourceMap {
    pub line_starts: Vec<usize>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self {
            line_starts: vec![],
        }
    }
}
