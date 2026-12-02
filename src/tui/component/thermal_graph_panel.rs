use ratatui::{layout::Rect, Frame};

use crate::{
    framework::info::FrameworkInfo,
    tui::{component::Component, theme::Theme},
};

use super::history_graph::HistoryGraph;

const FAN_RPM_MAX: u32 = 6_000;

pub struct ThermalGraphPanelComponent {
    fan_rpm_series: HistoryGraph,
}

impl Default for ThermalGraphPanelComponent {
    fn default() -> Self {
        Self::new()
    }
}

impl ThermalGraphPanelComponent {
    pub fn new() -> Self {
        Self {
            fan_rpm_series: HistoryGraph::new(FAN_RPM_MAX),
        }
    }
}

impl Component for ThermalGraphPanelComponent {
    fn record_sample(&mut self, info: &FrameworkInfo) {
        let rpm = info
            .fan_rpm
            .as_ref()
            .and_then(|rpms| rpms.first())
            .copied()
            .map(u32::from);

        self.fan_rpm_series.push(rpm);
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, _info: &FrameworkInfo) {
        frame.render_widget(self.fan_rpm_series.bars(theme.thermal_graph_light), area);
    }
}
