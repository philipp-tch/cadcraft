//! The prompts of IMAGEATTACH, `-IMAGE` and ATTACH on the command line and in a script: the
//! image file, the insertion point, the scale (or the width) and the rotation, one value a line.
//! The JSON form of the command (`image.rs`) does the work once they are answered.

use serde_json::{Value, json};

use super::machines::number;
use crate::{Accept, EngineError, Input, Interactive, Prompt, Result, Session, Step};

#[derive(Clone, Copy, PartialEq)]
enum Ask {
    Path,
    At,
    Scale,
    Width,
    Rotation,
}

pub(super) struct ImageAttachM {
    ask: Ask,
    path: String,
    at: [f64; 2],
    scale: Option<f64>,
    width: Option<f64>,
}

impl ImageAttachM {
    pub(super) fn new() -> Self {
        ImageAttachM { ask: Ask::Path, path: String::new(), at: [0.0, 0.0], scale: None, width: None }
    }

    fn positive(t: &str) -> Result<f64> {
        number(t).filter(|v| v.is_finite() && *v > 0.0).ok_or_else(|| EngineError::Other("Requires a positive value.".into()))
    }

    fn finish(&self, s: &mut Session, rotation: f64) -> Result<Step> {
        let mut p = json!({ "path": self.path, "at": self.at, "rotation": rotation });
        match (self.width, self.scale) {
            (Some(w), _) => p["width"] = json!(w),
            (None, Some(k)) => p["scale"] = json!(k),
            _ => {}
        }
        let r: Value = super::image::run_imageattach(s, &p)?;
        if let (Some(n), Some(sz)) = (r.get("name").and_then(Value::as_str), r.get("size")) {
            s.echo(format!("Image {n} attached, size {sz}."));
        }
        Ok(Step::Done)
    }
}

impl Interactive for ImageAttachM {
    fn name(&self) -> &'static str {
        "IMAGEATTACH"
    }
    fn prompt(&self, _s: &Session) -> Prompt {
        match self.ask {
            Ask::Path => Prompt::new("Enter image file name (PNG, JPEG, BMP or TIFF)", Accept::TEXT),
            Ask::At => Prompt::new("Specify insertion point", Accept::POINT).default("0,0"),
            Ask::Scale => Prompt::new("Specify scale factor (image width in drawing units) or [Width]", Accept::NUMBER).kw(&["Width"]).default("1"),
            Ask::Width => Prompt::new("Specify image width in drawing units", Accept::NUMBER).default("1"),
            Ask::Rotation => Prompt::new("Specify rotation angle", Accept::NUMBER).default("0"),
        }
    }
    fn input(&mut self, s: &mut Session, i: Input) -> Result<Step> {
        match (self.ask, i) {
            (Ask::Path, Input::Text(t)) if !t.trim().is_empty() => {
                self.path = t.trim().trim_matches('"').to_string();
                self.ask = Ask::At;
            }
            (Ask::Path, Input::Enter) => return Ok(Step::Cancel),
            (Ask::At, Input::Point(p)) => {
                self.at = [p.x, p.y];
                self.ask = Ask::Scale;
            }
            (Ask::At, Input::Enter) => self.ask = Ask::Scale,
            (Ask::Scale, Input::Keyword(_)) => self.ask = Ask::Width,
            (Ask::Scale, Input::Text(t)) => {
                self.scale = Some(Self::positive(&t)?);
                self.ask = Ask::Rotation;
            }
            (Ask::Width, Input::Text(t)) => {
                self.width = Some(Self::positive(&t)?);
                self.ask = Ask::Rotation;
            }
            (Ask::Scale | Ask::Width, Input::Enter) => self.ask = Ask::Rotation,
            (Ask::Rotation, Input::Text(t)) => {
                let a = number(&t).filter(|v| v.is_finite()).ok_or_else(|| EngineError::Other("Requires a number (degrees).".into()))?;
                return self.finish(s, a);
            }
            (Ask::Rotation, Input::Enter) => return self.finish(s, 0.0),
            _ => {}
        }
        Ok(Step::Continue)
    }
}
