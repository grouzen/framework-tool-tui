use ratatui::{
    crossterm::event::{Event, KeyCode, KeyEventKind},
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, BorderType, Borders, Padding},
    Frame,
};

use crate::{
    app::AppEvent,
    framework::info::FrameworkInfo,
    tui::{
        component::{
            thermal_graph_panel::ThermalGraphPanelComponent, thermal_panel::ThermalPanelComponent,
            AdjustableComponent, AdjustablePanel, Component,
        },
        graph_style::GraphStyle,
        theme::Theme,
    },
};

// The previous horizontal split gave the graph 60% of the width and capped Thermal at 30 columns.
const PANEL_WIDTH_PERCENT: u32 = 40;
const PANEL_MAX_COLUMNS: u32 = 30;

pub struct ThermalPanelsComponent {
    graph_panel: ThermalGraphPanelComponent,
    thermal_panel: ThermalPanelComponent,
}

impl Default for ThermalPanelsComponent {
    fn default() -> Self {
        Self::new()
    }
}

impl ThermalPanelsComponent {
    pub fn new() -> Self {
        Self::with_preferred_sensor(None)
    }

    pub(super) fn with_preferred_sensor(sensor: Option<String>) -> Self {
        Self {
            graph_panel: ThermalGraphPanelComponent::with_preferred_sensor(sensor),
            thermal_panel: ThermalPanelComponent::default(),
        }
    }
}

impl AdjustableComponent for ThermalPanelsComponent {
    fn panel(&mut self) -> &mut AdjustablePanel {
        &mut self.thermal_panel.0
    }
}

impl Component for ThermalPanelsComponent {
    fn set_graph_style(&mut self, style: GraphStyle) {
        self.graph_panel.set_graph_style(style);
    }

    fn handle_input(&mut self, event: Event) -> Option<AppEvent> {
        let Event::Key(key) = event else { return None };
        if !self.thermal_panel.0.is_selected() || key.kind != KeyEventKind::Press {
            return None;
        }

        match key.code {
            KeyCode::Left | KeyCode::Right => {
                self.graph_panel.cycle_fan(key.code == KeyCode::Right);
                None
            }
            KeyCode::Up | KeyCode::Down => self
                .graph_panel
                .cycle_temperature(key.code == KeyCode::Down)
                .map(|name| AppEvent::SelectThermalSensor(name.to_owned())),
            _ => None,
        }
    }

    fn record_sample(&mut self, info: &FrameworkInfo) {
        self.graph_panel.record_sample(info);
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, _info: &FrameworkInfo) {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .padding(Padding::right(1))
            .border_style(Style::default().fg(theme.border))
            .style(Style::default().bg(theme.background));

        let inner_area = block.inner(area);
        frame.render_widget(block, area);

        let panel_width = ((u32::from(inner_area.width) * PANEL_WIDTH_PERCENT) / 100)
            .min(PANEL_MAX_COLUMNS) as u16;
        let [graph_area, thermal_panel_area] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Length(panel_width)])
                .areas(inner_area);

        self.graph_panel.render(frame, graph_area, theme);

        self.thermal_panel
            .render(frame, thermal_panel_area, theme, &self.graph_panel);
    }
}
