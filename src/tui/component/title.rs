use framework_lib::power::FanSpeed;
use ratatui::{
    layout::{Constraint, Layout, Rect},
    prelude::*,
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::{
    app::APP_TITLE,
    framework::info::FrameworkInfo,
    tui::{
        component::{hotkey_style, Component},
        theme::{Theme, ThemeVariant},
    },
};

pub struct TitleComponent {
    theme_name: String,
    tick_interval_ms: u64,
}

impl TitleComponent {
    pub fn new(theme: ThemeVariant) -> Self {
        Self {
            theme_name: theme.name().to_string(),
            tick_interval_ms: 1000,
        }
    }

    pub fn set_theme_name(&mut self, name: String) {
        self.theme_name = name;
    }

    pub fn set_tick_interval(&mut self, interval_ms: u64) {
        self.tick_interval_ms = interval_ms;
    }
}

impl Component for TitleComponent {
    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, info: &FrameworkInfo) {
        let block = Block::default()
            .title(APP_TITLE)
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .border_type(BorderType::Rounded);

        let [smbios_version_area, charging_status_area, charge_percentage_area, max_charge_limit_area, fan_speed_area, theme_area, tick_interval_area] =
            Layout::horizontal([
                Constraint::Max(10),
                Constraint::Max(15),
                Constraint::Max(6),
                Constraint::Max(13),
                Constraint::Min(18),
                Constraint::Max(30),
                Constraint::Max(14),
            ])
            .spacing(1)
            .areas(block.inner(area));

        // BIOS version
        if let Some(smbios_version) = &info.smbios_version {
            frame.render_widget(
                Paragraph::new(format!("[ v{} ]", smbios_version))
                    .style(Style::default().fg(theme.informative_text)),
                smbios_version_area,
            );
        }

        let charge_percentage = info.charge_percentage;
        let charge_style = match charge_percentage {
            Some(charge_percentage) if charge_percentage < 15 => {
                Style::default().fg(theme.indication_warning)
            }
            _ => Style::default().fg(theme.indication_ok),
        };

        // Charging status
        frame.render_widget(
            Paragraph::new(format!("[ {}", info.charging_status)).style(charge_style),
            charging_status_area,
        );

        // Charge percentage
        if let Some(charge_percentage) = info.charge_percentage {
            frame.render_widget(
                Paragraph::new(format!("{}% ]", charge_percentage)).style(charge_style),
                charge_percentage_area,
            );
        }

        // Max charge limit
        if let Some(max_charge_limit) = info.max_charge_limit {
            frame.render_widget(
                Paragraph::new(format!("[ Max: {}% ]", max_charge_limit))
                    .style(Style::default().fg(theme.informative_text)),
                max_charge_limit_area,
            );
        }

        // FAN speed
        let fan_speeds = info
            .present_fans()
            .map(|fan| match fan.speed {
                FanSpeed::Rpm(rpm) => format!("FAN{}: {rpm} RPM", fan.index + 1),
                FanSpeed::Stalled => format!("FAN{}: Stalled", fan.index + 1),
                FanSpeed::NotPresent => unreachable!("only present fans are listed"),
            })
            .collect::<Vec<_>>();
        if !fan_speeds.is_empty() {
            let text = fan_speeds.join(", ");
            frame.render_widget(
                Paragraph::new(format!("[ {} ]", text))
                    .style(Style::default().fg(theme.informative_text)),
                fan_speed_area,
            );
        }

        let key_style = hotkey_style(theme);
        let control_style = Style::default().fg(theme.highlighted_text);
        if !self.theme_name.is_empty() {
            let theme_control = Line::from(vec![
                Span::styled(" ←b ", key_style),
                Span::raw(format!(" {} ", self.theme_name)),
                Span::styled(" n→ ", key_style),
            ]);
            frame.render_widget(
                Paragraph::new(theme_control)
                    .style(control_style)
                    .alignment(Alignment::Right),
                theme_area,
            );
        }

        let interval_control = Line::from(vec![
            Span::styled(" - ", key_style),
            Span::raw(format!(" {}ms ", self.tick_interval_ms)),
            Span::styled(" + ", key_style),
        ]);
        frame.render_widget(
            Paragraph::new(interval_control)
                .style(control_style)
                .alignment(Alignment::Right),
            tick_interval_area,
        );

        frame.render_widget(block, area);
    }
}
