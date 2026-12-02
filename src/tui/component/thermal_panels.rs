use ratatui::{
    crossterm::event::{Event, KeyCode, KeyEventKind},
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{Block, BorderType, Borders},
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
        Self {
            graph_panel: ThermalGraphPanelComponent::new(),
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
        if let Event::Key(key) = event {
            if self.thermal_panel.0.is_selected() && key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Up => self.graph_panel.cycle_temperature(false),
                    KeyCode::Down => self.graph_panel.cycle_temperature(true),
                    _ => {}
                }
            }
        }
        None
    }

    fn record_sample(&mut self, info: &FrameworkInfo) {
        self.graph_panel.record_sample(info);
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, info: &FrameworkInfo) {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme.border))
            .style(Style::default().bg(theme.background));

        let inner_area = block.inner(area);
        frame.render_widget(block, area);

        // Place the graph to the left of the thermal readings.
        let [graph_area, thermal_panel_area] =
            Layout::horizontal([Constraint::Percentage(60), Constraint::Max(30)]).areas(inner_area);

        self.graph_panel.render(frame, graph_area, theme);

        self.thermal_panel
            .render(frame, thermal_panel_area, theme, info, &self.graph_panel);
    }
}
