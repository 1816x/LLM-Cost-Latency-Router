use super::{Config, Decision, Tier};
use tract_onnx::prelude::*;

pub(super) struct Classifier(TypedRunnableModel<TypedModel>);
impl Classifier {
    pub fn load(mut bytes: &[u8]) -> Option<Self> {
        let model = tract_onnx::onnx()
            .model_for_read(&mut bytes)
            .ok()?
            .into_optimized()
            .ok()?
            .into_runnable()
            .ok()?;
        Some(Self(model))
    }
    pub fn predict(&self, text: &str) -> Option<f64> {
        let input = Tensor::from_shape(&[1, 16], &features(text)).ok()?;
        let output = self.0.run(tvec!(input.into())).ok()?;
        let score = *output.first()?.to_scalar::<f32>().ok()? as f64;
        (0.0..=1.0).contains(&score).then_some(score)
    }
}
fn features(text: &str) -> Vec<f32> {
    let s = text.to_ascii_lowercase();
    let mut v = vec![
        s.len().min(2000) as f32 / 200.,
        s.matches('?').count().min(5) as f32,
        s.matches('\n').count().min(10) as f32,
        s.bytes().filter(u8::is_ascii_digit).count().min(20) as f32 / 5.,
    ];
    for word in [
        "write",
        "explain",
        "why",
        "how",
        "code",
        "list",
        "summar",
        "compare",
        "what",
        "please",
        "story",
        "translate",
    ] {
        v.push(if s.contains(word) { 1. } else { 0. });
    }
    v
}
pub(super) fn decide(c: &Config, prediction: Option<f64>) -> Decision {
    let (tier, reason) = match prediction {
        None => (c.safe, "classifier-unavailable"),
        Some(p) if (p - c.threshold).abs() <= c.uncertainty => (c.safe, "uncertain"),
        Some(p) if p > c.threshold => (Tier::Premium, "classifier"),
        _ => (Tier::Cheap, "classifier"),
    };
    Decision {
        tier,
        reason,
        score: prediction.unwrap_or(0.),
        forced: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn python_parity() {
        let model = Classifier::load(include_bytes!("../models/candidate.onnx")).unwrap();
        let cases: Vec<(String, f64)> =
            serde_json::from_str(include_str!("../models/parity.json")).unwrap();
        for (prompt, expected) in cases {
            assert!((model.predict(&prompt).unwrap() - expected).abs() < 1e-6);
        }
    }
    #[test]
    fn safe_default() {
        let cfg: Config = serde_json::from_str(include_str!("../config.json")).unwrap();
        assert!(Classifier::load(b"invalid").is_none());
        assert_eq!(decide(&cfg, None).tier, cfg.safe);
        assert_eq!(decide(&cfg, Some(cfg.threshold)).tier, cfg.safe);
    }
}
