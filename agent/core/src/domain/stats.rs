use serde::{Deserialize, Serialize};

/// One CPU reading: overall usage and usage per logical core, in percent (0 to 100).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CpuSnapshot {
    pub name: String,
    pub usage: f32,
    pub cores: Vec<f32>,
}

impl CpuSnapshot {
    /// Clamps values to 0..=100 and keeps one decimal, so the payload stays small and stable.
    pub fn normalized(mut self) -> Self {
        self.usage = tidy_percent(self.usage);
        self.cores = self.cores.into_iter().map(tidy_percent).collect();
        self
    }
}

fn tidy_percent(value: f32) -> f32 {
    (value.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_values() {
        let s = CpuSnapshot {
            name: "CPU".into(),
            usage: 41.2678,
            cores: vec![-3.0, 104.0, 12.34],
        }
        .normalized();
        assert_eq!(s.usage, 41.3);
        assert_eq!(s.cores, vec![0.0, 100.0, 12.3]);
    }
}
