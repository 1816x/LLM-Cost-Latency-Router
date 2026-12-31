use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub cheap: Model,
    pub premium: Model,
    pub cache_entries: usize,
    pub cache_ttl_ms: u64,
    pub classifier: bool,
    pub uncertainty: f64,
    pub threshold: f64,
    pub safe: Tier,
    pub retries: u8,
    pub concurrency: usize,
    pub deadline_ms: u64,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Cheap,
    Premium,
}

impl Tier {
    pub fn other(self) -> Self {
        match self {
            Self::Cheap => Self::Premium,
            Self::Premium => Self::Cheap,
        }
    }
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub id: String,
    pub usd_per_million: u32,
    pub latency_ms: u64,
    pub timeout_ms: u64,
    pub fault: Fault,
}
#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    None,
    Fail,
    Timeout,
    MidStream,
    FailOnce,
}

impl Config {
    pub fn version(&self) -> &'static str {
        if self.classifier {
            "logistic-v1"
        } else {
            "rules-v1"
        }
    }
    pub fn model(&self, t: Tier) -> &Model {
        match t {
            Tier::Cheap => &self.cheap,
            Tier::Premium => &self.premium,
        }
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.cheap.id == self.premium.id
            || self.cheap.usd_per_million >= self.premium.usd_per_million
            || !(0.0..=1.0).contains(&self.threshold)
            || !(0.0..=0.5).contains(&self.uncertainty)
            || self.cache_entries > 100000
            || !(1..=86400000).contains(&self.cache_ttl_ms)
            || self.retries > 3
            || !(1..=512).contains(&self.concurrency)
            || !(1..=120000).contains(&self.deadline_ms)
        {
            return Err("invalid limits, threshold, model ids or prices");
        }
        for m in [&self.cheap, &self.premium] {
            if matches!(m.id.as_str(), "auto" | "cheap" | "premium" | "")
                || m.id.len() > 64
                || !m
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
                || m.latency_ms > 60000
                || !(1..=60000).contains(&m.timeout_ms)
            {
                return Err("invalid model id or timing");
            }
        }
        Ok(())
    }
}
