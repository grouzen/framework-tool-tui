use ratatui::{
    layout::{Constraint, Rect},
    style::Style,
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::{
    app::{FOOTER_HELP, VERSION},
    framework::info::FrameworkInfo,
    tui::{component::Component, theme::Theme},
};

const THERMAL_HELP: &str = "[Tab] Switch panels [↑/↓] Select sensor [←/→] Select fan [Enter] Edit/Apply [Esc] Cancel [g] Graph style [q] Quit";

#[derive(Default)]
pub struct FooterComponent {
    pub(in crate::tui) thermal_focused: bool,
}

impl Component for FooterComponent {
    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, _info: &FrameworkInfo) {
        let block = Block::default()
            .title(" Help ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border))
            .border_type(BorderType::Rounded);

        let [help_area, version_area] =
            ratatui::layout::Layout::horizontal([Constraint::Min(1), Constraint::Max(12)])
                .horizontal_margin(1)
                .areas(block.inner(area));

        let help = if self.thermal_focused {
            THERMAL_HELP
        } else {
            FOOTER_HELP
        };
        frame.render_widget(
            Paragraph::new(help).style(Style::default().fg(theme.indication_ok)),
            help_area,
        );
        frame.render_widget(
            Paragraph::new(format!("v{}", VERSION))
                .style(Style::default().fg(theme.highlighted_text))
                .alignment(ratatui::prelude::Alignment::Right),
            version_area,
        );

        frame.render_widget(block, area);
    }
}
