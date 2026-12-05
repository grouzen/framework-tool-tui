use ratatui::{
    layout::{Constraint, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::{
    app::VERSION,
    framework::info::FrameworkInfo,
    tui::{
        component::{hotkey_style, Component},
        theme::Theme,
    },
};

#[derive(Default)]
pub enum PanelFocus {
    #[default]
    None,
    Adjustable,
    Thermal,
}

#[derive(Default)]
pub struct FooterComponent {
    pub focus: PanelFocus,
}

impl FooterComponent {
    fn render_hints(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let panel_shortcuts = match self.focus {
            PanelFocus::None => None,
            PanelFocus::Adjustable => Some(("select", "adjust value")),
            PanelFocus::Thermal => Some(("select sensor", "select fan")),
        };
        let mut shortcuts = vec![("tab", "switch panels")];
        if let Some((vertical_action, horizontal_action)) = panel_shortcuts {
            shortcuts.extend([
                ("↑/↓", vertical_action),
                ("←/→", horizontal_action),
                ("enter", "edit/apply"),
                ("esc", "cancel"),
            ]);
        }
        shortcuts.extend([("g", "graph style"), ("q", "quit")]);

        let key_style = hotkey_style(theme);
        let hints = Line::from_iter(shortcuts.into_iter().flat_map(|(key, label)| {
            [
                Span::styled(format!(" {key} "), key_style),
                Span::raw(format!(" {label} ")),
            ]
        }));

        frame.render_widget(
            Paragraph::new(hints).style(Style::default().fg(theme.indication_ok)),
            area,
        );
    }
}

impl Component for FooterComponent {
    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, _info: &FrameworkInfo) {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .border_type(BorderType::Rounded);

        let [help_area, version_area] =
            ratatui::layout::Layout::horizontal([Constraint::Min(1), Constraint::Max(12)])
                .horizontal_margin(1)
                .areas(block.inner(area));

        self.render_hints(frame, help_area, theme);

        frame.render_widget(
            Paragraph::new(format!("v{}", VERSION))
                .style(Style::default().fg(theme.highlighted_text))
                .alignment(ratatui::prelude::Alignment::Right),
            version_area,
        );

        frame.render_widget(block, area);
    }
}
