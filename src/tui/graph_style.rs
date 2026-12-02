use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GraphStyle {
    #[default]
    Braille,
    Dots,
    Blocks,
}

impl GraphStyle {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Braille => Self::Dots,
            Self::Dots => Self::Blocks,
            Self::Blocks => Self::Braille,
        }
    }
}
