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

fn format_scale(milliunits: u32, unit: &str) -> String {
    let value = format!("{:.3}", f64::from(milliunits) / 1000.0);
    format!(
        "{} {unit}",
        value.trim_end_matches('0').trim_end_matches('.')
    )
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

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, _info: &FrameworkInfo) {
        let [voltage_area, current_area] =
            Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
        let label_style = Style::new().fg(theme.text).bg(theme.background);

        frame.render_widget(
            self.voltage_series
                .bars(theme.charge_voltage_graph.color_at(50))
                .with_style(self.style)
                .with_scale_label(
                    format_scale(self.voltage_series.upper_bound(), "V"),
                    label_style,
                ),
            voltage_area,
        );
        frame.render_widget(
            self.current_series
                .bars(theme.charge_current_graph.color_at(50))
                .with_style(self.style)
                .mirrored()
                .with_scale_label(
                    format_scale(self.current_series.upper_bound(), "A"),
                    label_style,
                ),
            current_area,
        );
    }
}
