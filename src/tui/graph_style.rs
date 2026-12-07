use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphStyle {
    #[default]
    Braille,
    Dots,
    Blocks,
    BrailleFlat,
    DotsFlat,
    BlocksFlat,
}

impl GraphStyle {
    pub fn next(self) -> Self {
        match self {
            Self::Braille => Self::Dots,
            Self::Dots => Self::Blocks,
            Self::Blocks => Self::BrailleFlat,
            Self::BrailleFlat => Self::DotsFlat,
            Self::DotsFlat => Self::BlocksFlat,
            Self::BlocksFlat => Self::Braille,
        }
    }

    pub(super) fn uses_gradient(self) -> bool {
        matches!(self, Self::Braille | Self::Dots | Self::Blocks)
    }

    pub(super) fn is_dots(self) -> bool {
        matches!(self, Self::Dots | Self::DotsFlat)
    }

    pub(super) fn is_blocks(self) -> bool {
        matches!(self, Self::Blocks | Self::BlocksFlat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn cycles_through_gradient_then_flat_styles_and_saves_each_selection() {
        let mut style = GraphStyle::default();
        for name in [
            "braille",
            "dots",
            "blocks",
            "braille_flat",
            "dots_flat",
            "blocks_flat",
        ] {
            let config = Config {
                graph_style: style,
                ..Config::default()
            };
            let saved = toml::to_string(&config).unwrap();
            assert!(saved.contains(&format!("graph_style = \"{name}\"")));
            assert_eq!(toml::from_str::<Config>(&saved).unwrap().graph_style, style);
            style = style.next();
        }
        assert_eq!(style, GraphStyle::default());
    }
}
