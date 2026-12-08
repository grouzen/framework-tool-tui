use std::time::Duration;

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
    Frame,
};

use crate::{
    framework::info::FrameworkInfo,
    tui::{component::Component, graph_style::GraphStyle, theme::Theme},
};

use super::history_graph::HistoryGraph;

const VOLTAGE_SCALE_FLOOR_MV: u32 = 400;
const VOLTAGE_SCALE_STEP_MV: u32 = 500;
const CURRENT_SCALE_FLOOR_MA: u32 = 100;
const CURRENT_SCALE_STEP_MA: u32 = 50;
const UNAVAILABLE: &str = "N/A";

fn format_scale(milliunits: u32, unit: &str) -> String {
    let value = format!("{:.3}", f64::from(milliunits) / 1000.0);
    format!(
        "{} {unit}",
        value.trim_end_matches('0').trim_end_matches('.')
    )
}

fn format_power(watts: Option<f64>) -> String {
    match watts {
        Some(0.0) => "0.0 W".into(),
        Some(watts) if watts < 0.0 => format!("−{:.1} W", watts.abs()),
        Some(watts) => format!("+{watts:.1} W"),
        None => UNAVAILABLE.into(),
    }
}

fn format_eta(eta: Option<Duration>) -> String {
    match eta {
        Some(eta) => match eta.as_secs() / 60 {
            0 if eta.is_zero() => "0m".into(),
            0 => "<1m".into(),
            minutes @ 1..=59 => format!("~{minutes}m"),
            minutes => format!("~{}h {:02}m", minutes / 60, minutes % 60),
        },
        None => UNAVAILABLE.into(),
    }
}

pub struct ChargeGraphPanelComponent {
    style: GraphStyle,
    voltage_series: HistoryGraph,
    current_series: HistoryGraph,
}

impl Default for ChargeGraphPanelComponent {
    fn default() -> Self {
        Self::new()
    }
}

impl ChargeGraphPanelComponent {
    pub fn new() -> Self {
        Self {
            style: GraphStyle::default(),
            voltage_series: HistoryGraph::new(VOLTAGE_SCALE_FLOOR_MV, VOLTAGE_SCALE_STEP_MV),
            current_series: HistoryGraph::new(CURRENT_SCALE_FLOOR_MA, CURRENT_SCALE_STEP_MA),
        }
    }
}

impl Component for ChargeGraphPanelComponent {
    fn set_graph_style(&mut self, style: GraphStyle) {
        self.style = style;
    }

    fn record_sample(&mut self, info: &FrameworkInfo) {
        self.voltage_series.push(info.charger_voltage);
        self.current_series.push(info.charger_current);
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, info: &FrameworkInfo) {
        let label_style = Style::new().fg(theme.text).bg(theme.background);
        let [voltage_area, current_area] =
            Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);

        let voltage = self
            .voltage_series
            .bars(theme.charge_voltage_graph)
            .with_style(self.style)
            .with_scale_label(
                format_scale(self.voltage_series.upper_bound(), "V"),
                label_style,
            )
            .with_custom_label(format_power(info.battery_power_watts), label_style);
        let current = self
            .current_series
            .bars(theme.charge_current_graph)
            .with_style(self.style)
            .mirrored()
            .with_scale_label(
                format_scale(self.current_series.upper_bound(), "A"),
                label_style,
            )
            .with_custom_label(format_eta(info.battery_eta), label_style);

        frame.render_widget(voltage, voltage_area);
        frame.render_widget(current, current_area);
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{backend::TestBackend, style::Modifier, Terminal};

    use super::*;

    #[test]
    fn readouts_overlay_outer_rows_and_preserve_history_across_the_full_width() {
        let info = FrameworkInfo {
            charger_voltage: Some(12_000),
            charger_current: Some(1_000),
            battery_power_watts: Some(-12.1),
            battery_eta: Some(Duration::from_secs(85 * 60)),
            ..FrameworkInfo::default()
        };
        let mut graph = ChargeGraphPanelComponent::new();
        for _ in 0..8 {
            graph.record_sample(&info);
        }

        for width in [28, 27] {
            let mut terminal = Terminal::new(TestBackend::new(width, 4)).unwrap();
            terminal
                .draw(|frame| graph.render(frame, frame.area(), &Theme::default(), &info))
                .unwrap();
            let buffer = terminal.backend().buffer();
            if width == 28 {
                let readout = |y| {
                    (21..28)
                        .map(|x| buffer[(x, y)].symbol())
                        .collect::<String>()
                };
                assert_eq!(readout(0), "−12.1 W");
                assert_eq!(readout(3), "~1h 25m");
                assert!(buffer[(27, 0)].modifier.contains(Modifier::DIM));
                assert!(buffer[(27, 3)].modifier.contains(Modifier::DIM));
                for x in 20..28 {
                    assert_ne!(buffer[(x, 1)].symbol(), " ");
                    assert_ne!(buffer[(x, 2)].symbol(), " ");
                }
            } else {
                assert_ne!(buffer[(width - 1, 1)].symbol(), " ");
                assert_ne!(buffer[(width - 1, 0)].symbol(), "W");
                assert_ne!(buffer[(width - 1, 3)].symbol(), "m");
            }
        }
    }
}
