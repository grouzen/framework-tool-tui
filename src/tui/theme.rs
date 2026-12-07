use std::str::FromStr;

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeVariant {
    Default,
    Framework,
    Alucard,
    CatppuccinFrappe,
    CatppuccinLatte,
    CatppuccinMacchiato,
    CatppuccinMocha,
    Dracula,
    GameBoy,
    GithubDark,
    GithubLight,
    GruvboxDark,
    GruvboxLight,
    MonochromeDark,
    MonochromeLight,
    MonokaiPro,
}

impl FromStr for ThemeVariant {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "default" => Ok(ThemeVariant::Default),
            "framework" => Ok(ThemeVariant::Framework),
            "alucard" => Ok(ThemeVariant::Alucard),
            "catppuccin_frappe" => Ok(ThemeVariant::CatppuccinFrappe),
            "catppuccin_latte" => Ok(ThemeVariant::CatppuccinLatte),
            "catppuccin_macchiato" => Ok(ThemeVariant::CatppuccinMacchiato),
            "catppuccin_mocha" => Ok(ThemeVariant::CatppuccinMocha),
            "dracula" => Ok(ThemeVariant::Dracula),
            "gameboy" => Ok(ThemeVariant::GameBoy),
            "github_dark" => Ok(ThemeVariant::GithubDark),
            "github_light" => Ok(ThemeVariant::GithubLight),
            "gruvbox_dark" => Ok(ThemeVariant::GruvboxDark),
            "gruvbox_light" => Ok(ThemeVariant::GruvboxLight),
            "monochrome_dark" => Ok(ThemeVariant::MonochromeDark),
            "monochrome_light" => Ok(ThemeVariant::MonochromeLight),
            "monokai_pro" => Ok(ThemeVariant::MonokaiPro),
            _ => Err(format!("Unknown theme: {}", s)),
        }
    }
}

impl ThemeVariant {
    pub fn name(&self) -> &'static str {
        match self {
            ThemeVariant::Default => "Default",
            ThemeVariant::Framework => "Framework",
            ThemeVariant::Alucard => "Alucard",
            ThemeVariant::CatppuccinFrappe => "Catppuccin Frappe",
            ThemeVariant::CatppuccinLatte => "Catppuccin Latte",
            ThemeVariant::CatppuccinMacchiato => "Catppuccin Macchiato",
            ThemeVariant::CatppuccinMocha => "Catppuccin Mocha",
            ThemeVariant::Dracula => "Dracula",
            ThemeVariant::GameBoy => "Game Boy",
            ThemeVariant::GithubDark => "GitHub Dark",
            ThemeVariant::GithubLight => "GitHub Light",
            ThemeVariant::GruvboxDark => "Gruvbox Dark",
            ThemeVariant::GruvboxLight => "Gruvbox Light",
            ThemeVariant::MonochromeDark => "Monochrome Dark",
            ThemeVariant::MonochromeLight => "Monochrome Light",
            ThemeVariant::MonokaiPro => "Monokai Pro",
        }
    }

    pub const ALL: [ThemeVariant; 16] = [
        ThemeVariant::Default,
        ThemeVariant::Framework,
        ThemeVariant::Alucard,
        ThemeVariant::CatppuccinFrappe,
        ThemeVariant::CatppuccinLatte,
        ThemeVariant::CatppuccinMacchiato,
        ThemeVariant::CatppuccinMocha,
        ThemeVariant::Dracula,
        ThemeVariant::GameBoy,
        ThemeVariant::GithubDark,
        ThemeVariant::GithubLight,
        ThemeVariant::GruvboxDark,
        ThemeVariant::GruvboxLight,
        ThemeVariant::MonochromeDark,
        ThemeVariant::MonochromeLight,
        ThemeVariant::MonokaiPro,
    ];

    pub fn next(&self) -> Self {
        let current_idx = Self::ALL.iter().position(|t| t == self).unwrap();
        Self::ALL[(current_idx + 1) % Self::ALL.len()]
    }

    pub fn previous(&self) -> Self {
        let current_idx = Self::ALL.iter().position(|t| t == self).unwrap();
        let prev_idx = if current_idx == 0 {
            Self::ALL.len() - 1
        } else {
            current_idx - 1
        };
        Self::ALL[prev_idx]
    }
}

#[derive(Clone, Copy)]
pub struct GraphGradient {
    light: Color,
    midpoint: Color,
    dark: Color,
}

impl GraphGradient {
    const fn rgb(light: u32, midpoint: u32, dark: u32) -> Self {
        const fn color(rgb: u32) -> Color {
            Color::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
        }

        Self {
            light: color(light),
            midpoint: color(midpoint),
            dark: color(dark),
        }
    }

    const fn indexed(light: u8, midpoint: u8, dark: u8) -> Self {
        Self {
            light: Color::Indexed(light),
            midpoint: Color::Indexed(midpoint),
            dark: Color::Indexed(dark),
        }
    }

    /// Returns the shade for a percentage of the graph's vertical scale.
    pub fn color_at(self, percent: u8) -> Color {
        let percent = percent.min(100);
        let (start, end, offset) = if percent < 50 {
            (self.light, self.midpoint, percent)
        } else {
            (self.midpoint, self.dark, percent - 50)
        };

        match (start, end) {
            (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => {
                let interpolate = |start: u8, end: u8| {
                    let offset = u16::from(offset);
                    ((u16::from(start) * (50 - offset) + u16::from(end) * offset + 25) / 50) as u8
                };

                Color::Rgb(
                    interpolate(r1, r2),
                    interpolate(g1, g2),
                    interpolate(b1, b2),
                )
            }
            _ if offset < 25 => start,
            _ => end,
        }
    }
}

pub struct Theme {
    pub variant: ThemeVariant,
    pub text: Color,
    pub background: Color,
    pub border: Color,
    pub border_active: Color,
    pub indication_ok: Color,
    pub indication_warning: Color,
    pub brightness_bar: Color,
    pub charge_bar: Color,
    pub bar_background: Color,
    pub highlighted_text: Color,
    pub informative_text: Color,
    pub charge_voltage_graph: GraphGradient,
    pub charge_current_graph: GraphGradient,
    pub temperature_graph: GraphGradient,
    pub fan_rpm_graph: GraphGradient,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::from_variant(ThemeVariant::Default)
    }
}

impl Theme {
    pub fn from_variant(variant: ThemeVariant) -> Self {
        match variant {
            ThemeVariant::Default => Self::default0(),
            ThemeVariant::Framework => Self::framework(),
            ThemeVariant::Alucard => Self::alucard(),
            ThemeVariant::CatppuccinFrappe => Self::catppuccin_frappe(),
            ThemeVariant::CatppuccinLatte => Self::catppuccin_latte(),
            ThemeVariant::CatppuccinMacchiato => Self::catppuccin_macchiato(),
            ThemeVariant::CatppuccinMocha => Self::catppuccin_mocha(),
            ThemeVariant::Dracula => Self::dracula(),
            ThemeVariant::GameBoy => Self::gameboy(),
            ThemeVariant::GithubDark => Self::github_dark(),
            ThemeVariant::GithubLight => Self::github_light(),
            ThemeVariant::GruvboxDark => Self::gruvbox_dark(),
            ThemeVariant::GruvboxLight => Self::gruvbox_light(),
            ThemeVariant::MonochromeDark => Self::monochrome_dark(),
            ThemeVariant::MonochromeLight => Self::monochrome_light(),
            ThemeVariant::MonokaiPro => Self::monokai_pro(),
        }
    }

    pub fn default0() -> Self {
        Self {
            variant: ThemeVariant::Default,
            text: Color::Indexed(7),
            background: Color::Indexed(0),
            border: Color::Indexed(15),
            border_active: Color::Indexed(3),
            indication_ok: Color::Indexed(2),
            indication_warning: Color::Indexed(1),
            brightness_bar: Color::Indexed(4),
            charge_bar: Color::Indexed(4),
            bar_background: Color::Indexed(0),
            highlighted_text: Color::Indexed(4),
            informative_text: Color::Indexed(5),
            charge_voltage_graph: GraphGradient::indexed(105, 12, 26),
            charge_current_graph: GraphGradient::indexed(229, 11, 178),
            temperature_graph: GraphGradient::indexed(210, 9, 160),
            fan_rpm_graph: GraphGradient::indexed(167, 1, 52),
        }
    }

    pub fn framework() -> Self {
        Self {
            variant: ThemeVariant::Framework,
            text: Color::from_str("#F5F5F5").unwrap(),
            background: Color::from_str("#1F1F1F").unwrap(),
            border: Color::from_str("#F45A27").unwrap(),
            border_active: Color::from_str("#FFD600").unwrap(),
            indication_ok: Color::from_str("#00B16A").unwrap(),
            indication_warning: Color::from_str("#E53935").unwrap(),
            brightness_bar: Color::from_str("#FDBE54").unwrap(),
            charge_bar: Color::from_str("#9481D8").unwrap(),
            bar_background: Color::from_str("#363636").unwrap(),
            highlighted_text: Color::from_str("#AEC2C9").unwrap(),
            informative_text: Color::from_str("#9481D8").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0xAE9FE1, 0x9481D8, 0x796AB1),
            charge_current_graph: GraphGradient::rgb(0xFDCE7D, 0xFDBE54, 0xCF9C45),
            temperature_graph: GraphGradient::rgb(0xFF9270, 0xFF7043, 0xD15C37),
            fan_rpm_graph: GraphGradient::rgb(0xCE6646, 0xBF360C, 0xAE310B),
        }
    }

    pub fn alucard() -> Self {
        Self {
            variant: ThemeVariant::Alucard,
            text: Color::from_str("#1F1F1F").unwrap(),
            background: Color::from_str("#FFFBEB").unwrap(),
            border: Color::from_str("#A34D14").unwrap(),
            border_active: Color::from_str("#846E15").unwrap(),
            indication_ok: Color::from_str("#14710A").unwrap(),
            indication_warning: Color::from_str("#CB3A2A").unwrap(),
            brightness_bar: Color::from_str("#846E15").unwrap(),
            charge_bar: Color::from_str("#644AC9").unwrap(),
            bar_background: Color::from_str("#CFCFDE").unwrap(),
            highlighted_text: Color::from_str("#036A96").unwrap(),
            informative_text: Color::from_str("#644AC9").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0x806BD3, 0x644AC9, 0x4C3899),
            charge_current_graph: GraphGradient::rgb(0x9A883F, 0x846E15, 0x645410),
            temperature_graph: GraphGradient::rgb(0xD45D50, 0xCB3A2A, 0x9A2C20),
            fan_rpm_graph: GraphGradient::rgb(0xB1544A, 0xA02E22, 0x7A231A),
        }
    }

    pub fn catppuccin_frappe() -> Self {
        Self {
            variant: ThemeVariant::CatppuccinFrappe,
            text: Color::from_str("#C6D0F5").unwrap(),
            background: Color::from_str("#232634").unwrap(),
            border: Color::from_str("#EF9F76").unwrap(),
            border_active: Color::from_str("#E5C890").unwrap(),
            indication_ok: Color::from_str("#A6D189").unwrap(),
            indication_warning: Color::from_str("#E78284").unwrap(),
            brightness_bar: Color::from_str("#E5C890").unwrap(),
            charge_bar: Color::from_str("#8CAAEE").unwrap(),
            bar_background: Color::from_str("#303446").unwrap(),
            highlighted_text: Color::from_str("#8CAAEE").unwrap(),
            informative_text: Color::from_str("#CA9EE6").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0xA8BEF2, 0x8CAAEE, 0x738BC3),
            charge_current_graph: GraphGradient::rgb(0xEBD5AB, 0xE5C890, 0xBCA476),
            temperature_graph: GraphGradient::rgb(0xF3B697, 0xEF9F76, 0xC48261),
            fan_rpm_graph: GraphGradient::rgb(0xCE9E85, 0xBF7F5E, 0x9D684D),
        }
    }

    pub fn catppuccin_latte() -> Self {
        Self {
            variant: ThemeVariant::CatppuccinLatte,
            text: Color::from_str("#4C4F69").unwrap(),
            background: Color::from_str("#DCE0E8").unwrap(),
            border: Color::from_str("#D20F39").unwrap(),
            border_active: Color::from_str("#DF8E1D").unwrap(),
            indication_ok: Color::from_str("#40A02B").unwrap(),
            indication_warning: Color::from_str("#D20F39").unwrap(),
            brightness_bar: Color::from_str("#DF8E1D").unwrap(),
            charge_bar: Color::from_str("#1E66F5").unwrap(),
            bar_background: Color::from_str("#EFF1F5").unwrap(),
            highlighted_text: Color::from_str("#1e66f5").unwrap(),
            informative_text: Color::from_str("#8839EF").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0x3978F6, 0x1E66F5, 0x174EBA),
            charge_current_graph: GraphGradient::rgb(0xE29831, 0xDF8E1D, 0xA96C16),
            temperature_graph: GraphGradient::rgb(0xDA3A5D, 0xD20F39, 0xA00B2B),
            fan_rpm_graph: GraphGradient::rgb(0xB83854, 0xA80C2E, 0x800923),
        }
    }

    pub fn catppuccin_macchiato() -> Self {
        Self {
            variant: ThemeVariant::CatppuccinMacchiato,
            text: Color::from_str("#CAD3F5").unwrap(),
            background: Color::from_str("#181926").unwrap(),
            border: Color::from_str("#F5A97F").unwrap(),
            border_active: Color::from_str("#EED49F").unwrap(),
            indication_ok: Color::from_str("#A6DA95").unwrap(),
            indication_warning: Color::from_str("#ED8796").unwrap(),
            brightness_bar: Color::from_str("#EED49F").unwrap(),
            charge_bar: Color::from_str("#8AADF4").unwrap(),
            bar_background: Color::from_str("#24273A").unwrap(),
            highlighted_text: Color::from_str("#8AADF4").unwrap(),
            informative_text: Color::from_str("#C6A0F6").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0xA6C1F7, 0x8AADF4, 0x718EC8),
            charge_current_graph: GraphGradient::rgb(0xF2DEB6, 0xEED49F, 0xC3AE82),
            temperature_graph: GraphGradient::rgb(0xF7BE9E, 0xF5A97F, 0xC98B68),
            fan_rpm_graph: GraphGradient::rgb(0xD2A48B, 0xC48766, 0xA16F54),
        }
    }

    pub fn catppuccin_mocha() -> Self {
        Self {
            variant: ThemeVariant::CatppuccinMocha,
            text: Color::from_str("#CDD6F4").unwrap(),
            background: Color::from_str("#11111B").unwrap(),
            border: Color::from_str("#FAB387").unwrap(),
            border_active: Color::from_str("#F9E2AF").unwrap(),
            indication_ok: Color::from_str("#A6E3A1").unwrap(),
            indication_warning: Color::from_str("#F38BA8").unwrap(),
            brightness_bar: Color::from_str("#F9E2AF").unwrap(),
            charge_bar: Color::from_str("#89B4FA").unwrap(),
            bar_background: Color::from_str("#1E1E2E").unwrap(),
            highlighted_text: Color::from_str("#89B4FA").unwrap(),
            informative_text: Color::from_str("#CBA6F7").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0xA5C6FB, 0x89B4FA, 0x7094CD),
            charge_current_graph: GraphGradient::rgb(0xFAE9C2, 0xF9E2AF, 0xCCB990),
            temperature_graph: GraphGradient::rgb(0xFBC5A4, 0xFAB387, 0xCD936F),
            fan_rpm_graph: GraphGradient::rgb(0xD5AA8F, 0xC88F6C, 0xA47559),
        }
    }

    pub fn dracula() -> Self {
        Self {
            variant: ThemeVariant::Dracula,
            text: Color::from_str("#F8F8F2").unwrap(),
            background: Color::from_str("#282A36").unwrap(),
            border: Color::from_str("#FFB86C").unwrap(),
            border_active: Color::from_str("#FFB86C").unwrap(),
            indication_ok: Color::from_str("#50FA7B").unwrap(),
            indication_warning: Color::from_str("#FF5555").unwrap(),
            brightness_bar: Color::from_str("#F1FA8C").unwrap(),
            charge_bar: Color::from_str("#8BE9FD").unwrap(),
            bar_background: Color::from_str("#44475A").unwrap(),
            highlighted_text: Color::from_str("#8BE9FD").unwrap(),
            informative_text: Color::from_str("#BD93F9").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0xA7EEFD, 0x8BE9FD, 0x72BFCF),
            charge_current_graph: GraphGradient::rgb(0xF4FBA8, 0xF1FA8C, 0xC6CD73),
            temperature_graph: GraphGradient::rgb(0xFF7E7E, 0xFF5555, 0xD14646),
            fan_rpm_graph: GraphGradient::rgb(0xD87171, 0xCC4444, 0xBA3E3E),
        }
    }

    pub fn gameboy() -> Self {
        Self {
            variant: ThemeVariant::GameBoy,
            text: Color::from_str("#9A9E3F").unwrap(),
            background: Color::from_str("#1B2A09").unwrap(),
            border: Color::from_str("#496B22").unwrap(),
            border_active: Color::from_str("#9A9E3F").unwrap(),
            indication_ok: Color::from_str("#9A9E3F").unwrap(),
            indication_warning: Color::from_str("#9A9E3F").unwrap(),
            brightness_bar: Color::from_str("#9A9E3F").unwrap(),
            charge_bar: Color::from_str("#9A9E3F").unwrap(),
            bar_background: Color::from_str("#0E450B").unwrap(),
            highlighted_text: Color::from_str("#9A9E3F").unwrap(),
            informative_text: Color::from_str("#9A9E3F").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0xB2B56D, 0x9A9E3F, 0x7E8234),
            charge_current_graph: GraphGradient::rgb(0xB2B56D, 0x9A9E3F, 0x7E8234),
            temperature_graph: GraphGradient::rgb(0xB2B56D, 0x9A9E3F, 0x7E8234),
            fan_rpm_graph: GraphGradient::rgb(0x9B9D63, 0x7B7E32, 0x70732E),
        }
    }

    pub fn github_dark() -> Self {
        Self {
            variant: ThemeVariant::GithubDark,
            text: Color::from_str("#D1D7E0").unwrap(),
            background: Color::from_str("#212830").unwrap(),
            border: Color::from_str("#FF8E40").unwrap(),
            border_active: Color::from_str("#D3FA37").unwrap(),
            indication_ok: Color::from_str("#5fED83").unwrap(),
            indication_warning: Color::from_str("#FF8E40").unwrap(),
            brightness_bar: Color::from_str("#D3FA37").unwrap(),
            charge_bar: Color::from_str("#1F6FEB").unwrap(),
            bar_background: Color::from_str("#262C36").unwrap(),
            highlighted_text: Color::from_str("#9EECFF").unwrap(),
            informative_text: Color::from_str("#FF80D2").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0x5592F0, 0x1F6FEB, 0x1C65D6),
            charge_current_graph: GraphGradient::rgb(0xDEFB67, 0xD3FA37, 0xADCD2D),
            temperature_graph: GraphGradient::rgb(0xFFA96E, 0xFF8E40, 0xD17434),
            fan_rpm_graph: GraphGradient::rgb(0xD89364, 0xCC7133, 0xA75D2A),
        }
    }

    pub fn github_light() -> Self {
        Self {
            variant: ThemeVariant::GithubLight,
            text: Color::from_str("#000000").unwrap(),
            background: Color::from_str("#FFFFFF").unwrap(),
            border: Color::from_str("#703100").unwrap(),
            border_active: Color::from_str("#DB9D00").unwrap(),
            indication_ok: Color::from_str("#1f883D").unwrap(),
            indication_warning: Color::from_str("#703100").unwrap(),
            brightness_bar: Color::from_str("#DB9D00").unwrap(),
            charge_bar: Color::from_str("#0969DA").unwrap(),
            bar_background: Color::from_str("#F6F8FA").unwrap(),
            highlighted_text: Color::from_str("#212183").unwrap(),
            informative_text: Color::from_str("#8342FA").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0x3584E1, 0x0969DA, 0x0750A6),
            charge_current_graph: GraphGradient::rgb(0xDEA60F, 0xDB9D00, 0xA67700),
            temperature_graph: GraphGradient::rgb(0x8A562E, 0x703100, 0x552500),
            fan_rpm_graph: GraphGradient::rgb(0x784E2E, 0x5A2700, 0x441E00),
        }
    }

    pub fn gruvbox_dark() -> Self {
        Self {
            variant: ThemeVariant::GruvboxDark,
            text: Color::from_str("#EBDBB2").unwrap(),
            background: Color::from_str("#282828").unwrap(),
            border: Color::from_str("#FE8019").unwrap(),
            border_active: Color::from_str("#FABd2F").unwrap(),
            indication_ok: Color::from_str("#B8BB26").unwrap(),
            indication_warning: Color::from_str("#FE8019").unwrap(),
            brightness_bar: Color::from_str("#FABD2F").unwrap(),
            charge_bar: Color::from_str("#458588").unwrap(),
            bar_background: Color::from_str("#504945").unwrap(),
            highlighted_text: Color::from_str("#83A598").unwrap(),
            informative_text: Color::from_str("#D3869B").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0x72A2A5, 0x458588, 0x3F7A7D),
            charge_current_graph: GraphGradient::rgb(0xFBCD61, 0xFABD2F, 0xCD9B27),
            temperature_graph: GraphGradient::rgb(0xFE9E50, 0xFE8019, 0xD06914),
            fan_rpm_graph: GraphGradient::rgb(0xD78B4C, 0xCB6614, 0xB15911),
        }
    }

    pub fn gruvbox_light() -> Self {
        Self {
            variant: ThemeVariant::GruvboxLight,
            text: Color::from_str("#3C3836").unwrap(),
            background: Color::from_str("#FFFFFF").unwrap(),
            border: Color::from_str("#AF3A03").unwrap(),
            border_active: Color::from_str("#D79921").unwrap(),
            indication_ok: Color::from_str("#79740E").unwrap(),
            indication_warning: Color::from_str("#AF3A03").unwrap(),
            brightness_bar: Color::from_str("#B57614").unwrap(),
            charge_bar: Color::from_str("#458588").unwrap(),
            bar_background: Color::from_str("#D5C4A1").unwrap(),
            highlighted_text: Color::from_str("#076678").unwrap(),
            informative_text: Color::from_str("#8F3F71").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0x669B9D, 0x458588, 0x346567),
            charge_current_graph: GraphGradient::rgb(0xC08B37, 0xB57614, 0x8A5A0F),
            temperature_graph: GraphGradient::rgb(0xBD5D30, 0xAF3A03, 0x852C02),
            fan_rpm_graph: GraphGradient::rgb(0xA15430, 0x8C2E02, 0x6A2302),
        }
    }

    pub fn monochrome_dark() -> Self {
        Self {
            variant: ThemeVariant::MonochromeDark,
            text: Color::from_str("#FFFFFF").unwrap(),
            background: Color::from_str("#000000").unwrap(),
            border: Color::from_str("#FFFFFF").unwrap(),
            border_active: Color::from_str("#FFFFFF").unwrap(),
            indication_ok: Color::from_str("#FFFFFF").unwrap(),
            indication_warning: Color::from_str("#FFFFFF").unwrap(),
            brightness_bar: Color::from_str("#FFFFFF").unwrap(),
            charge_bar: Color::from_str("#FFFFFF").unwrap(),
            bar_background: Color::from_str("#000000").unwrap(),
            highlighted_text: Color::from_str("#FFFFFF").unwrap(),
            informative_text: Color::from_str("#FFFFFF").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0xFFFFFF, 0xFFFFFF, 0xD1D1D1),
            charge_current_graph: GraphGradient::rgb(0xFFFFFF, 0xFFFFFF, 0xD1D1D1),
            temperature_graph: GraphGradient::rgb(0xFFFFFF, 0xFFFFFF, 0xD1D1D1),
            fan_rpm_graph: GraphGradient::rgb(0xD8D8D8, 0xCCCCCC, 0xA7A7A7),
        }
    }

    pub fn monochrome_light() -> Self {
        Self {
            variant: ThemeVariant::MonochromeLight,
            text: Color::from_str("#000000").unwrap(),
            background: Color::from_str("#FFFFFF").unwrap(),
            border: Color::from_str("#000000").unwrap(),
            border_active: Color::from_str("#000000").unwrap(),
            indication_ok: Color::from_str("#000000").unwrap(),
            indication_warning: Color::from_str("#000000").unwrap(),
            brightness_bar: Color::from_str("#000000").unwrap(),
            charge_bar: Color::from_str("#000000").unwrap(),
            bar_background: Color::from_str("#FFFFFF").unwrap(),
            highlighted_text: Color::from_str("#000000").unwrap(),
            informative_text: Color::from_str("#000000").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0x2E2E2E, 0x000000, 0x000000),
            charge_current_graph: GraphGradient::rgb(0x2E2E2E, 0x000000, 0x000000),
            temperature_graph: GraphGradient::rgb(0x2E2E2E, 0x000000, 0x000000),
            fan_rpm_graph: GraphGradient::rgb(0x585858, 0x333333, 0x272727),
        }
    }

    pub fn monokai_pro() -> Self {
        Self {
            variant: ThemeVariant::MonokaiPro,
            text: Color::from_str("#FFFFFF").unwrap(),
            background: Color::from_str("#161517").unwrap(),
            border: Color::from_str("#FC9867").unwrap(),
            border_active: Color::from_str("#FFD866").unwrap(),
            indication_ok: Color::from_str("#A9DC76").unwrap(),
            indication_warning: Color::from_str("#FF6188").unwrap(),
            brightness_bar: Color::from_str("#FFD866").unwrap(),
            charge_bar: Color::from_str("#AB9DF2").unwrap(),
            bar_background: Color::from_str("#373138").unwrap(),
            highlighted_text: Color::from_str("#77DCE8").unwrap(),
            informative_text: Color::from_str("#AB9DF2").unwrap(),
            charge_voltage_graph: GraphGradient::rgb(0xBFB5F5, 0xAB9DF2, 0x8C81C6),
            charge_current_graph: GraphGradient::rgb(0xFFE18B, 0xFFD866, 0xD1B154),
            temperature_graph: GraphGradient::rgb(0xFF87A5, 0xFF6188, 0xD15070),
            fan_rpm_graph: GraphGradient::rgb(0xD87890, 0xCC4E6D, 0xA74059),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_graph_gradient_interpolates_on_either_side_of_the_midpoint() {
        let gradient = GraphGradient::rgb(0xE0A080, 0xC08040, 0x804020);

        assert_eq!(gradient.color_at(0), Color::Rgb(224, 160, 128));
        assert_eq!(gradient.color_at(25), Color::Rgb(208, 144, 96));
        assert_eq!(gradient.color_at(50), Color::Rgb(192, 128, 64));
        assert_eq!(gradient.color_at(75), Color::Rgb(160, 96, 48));
        assert_eq!(gradient.color_at(100), Color::Rgb(128, 64, 32));
        assert_eq!(gradient.color_at(255), gradient.color_at(100));
    }

    #[test]
    fn default_graph_gradient_uses_indexed_color_bands() {
        let gradient = Theme::default().charge_voltage_graph;

        assert_eq!(gradient.color_at(24), Color::Indexed(105));
        assert_eq!(gradient.color_at(25), Color::Indexed(12));
        assert_eq!(gradient.color_at(74), Color::Indexed(12));
        assert_eq!(gradient.color_at(75), Color::Indexed(26));
    }
}
