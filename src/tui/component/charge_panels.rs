use ratatui::{
    crossterm::event::Event,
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
            charge_graph_panel::ChargeGraphPanelComponent, charge_panel::ChargePanelComponent,
            AdjustableComponent, AdjustablePanel, Component,
        },
        graph_style::GraphStyle,
        theme::Theme,
    },
};

// The previous horizontal split gave the graph half the width and capped Charge at 55 columns.
const PANEL_WIDTH_PERCENT: u32 = 50;
const PANEL_MAX_COLUMNS: u32 = 55;

pub struct ChargePanelsComponent {
    graph_panel: ChargeGraphPanelComponent,
    charge_panel: ChargePanelComponent,
}

impl Default for ChargePanelsComponent {
    fn default() -> Self {
        Self::new()
    }
}

impl ChargePanelsComponent {
    pub fn new() -> Self {
        Self {
            graph_panel: ChargeGraphPanelComponent::new(),
            charge_panel: ChargePanelComponent::new(),
        }
    }
}

impl Component for ChargePanelsComponent {
    fn set_graph_style(&mut self, style: GraphStyle) {
        self.graph_panel.set_graph_style(style);
    }

    fn record_sample(&mut self, info: &FrameworkInfo) {
        self.graph_panel.record_sample(info);
    }

    fn handle_input(&mut self, event: Event) -> Option<AppEvent> {
        // Forward input to the charge panel
        self.charge_panel.handle_input(event)
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, info: &FrameworkInfo) {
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
        let [graph_area, charge_panel_area] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Length(panel_width)])
                .areas(inner_area);

        // Render graph panel on the left
        self.graph_panel.render(frame, graph_area, theme, info);

        // Render charge panel on the right
        self.charge_panel
            .render(frame, charge_panel_area, theme, info);
    }
}

impl AdjustableComponent for ChargePanelsComponent {
    fn panel(&mut self) -> &mut AdjustablePanel {
        // Forward to the charge panel's adjustable panel
        self.charge_panel.panel()
    }
}
