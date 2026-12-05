use std::sync::Arc;

use ratatui::{
    crossterm::event::{Event, KeyCode, KeyEventKind},
    layout::{Constraint, Flex, Layout, Rect},
    Frame,
};

use crate::{
    framework::{fingerprint::Fingerprint, info::FrameworkInfo},
    tui::{
        component::{
            brightness_panel::BrightnessPanelComponent, charge_panels::ChargePanelsComponent,
            pd_ports_panel::PdPortsPanelComponent, privacy_panel::PrivacyPanelComponent,
            smbios_panel::SmbiosPanelComponent, thermal_panels::ThermalPanelsComponent,
            AdjustableComponent, Component,
        },
        graph_style::GraphStyle,
        theme::Theme,
    },
};

#[derive(Clone, Copy)]
enum PanelId {
    Charge,
    Brightness,
    Thermal,
}

pub struct MainComponent {
    privacy_panel: PrivacyPanelComponent,
    smbios_panel: SmbiosPanelComponent,
    pd_ports_panel: PdPortsPanelComponent,
    charge_panel: ChargePanelsComponent,
    brightness_panel: Option<BrightnessPanelComponent>,
    thermal_panel: ThermalPanelsComponent,
    selected_panel: Option<PanelId>,
}

impl MainComponent {
    pub fn new(
        fingerprint: Arc<Fingerprint>,
        info: &FrameworkInfo,
        thermal_sensor: Option<String>,
    ) -> Self {
        Self {
            privacy_panel: PrivacyPanelComponent,
            smbios_panel: SmbiosPanelComponent,
            pd_ports_panel: PdPortsPanelComponent::new(),
            charge_panel: ChargePanelsComponent::new(),
            brightness_panel: Self::is_brightness_supported(info)
                .then(|| BrightnessPanelComponent::new(fingerprint)),
            thermal_panel: ThermalPanelsComponent::new(thermal_sensor),
            selected_panel: None,
        }
    }

    pub fn panel_focus(&self) -> super::footer::PanelFocus {
        use super::footer::PanelFocus;

        match self.selected_panel {
            None => PanelFocus::None,
            Some(PanelId::Thermal) => PanelFocus::Thermal,
            Some(_) => PanelFocus::Adjustable,
        }
    }

    fn panel_mut(&mut self, id: PanelId) -> Option<&mut dyn AdjustableComponent> {
        match id {
            PanelId::Charge => Some(&mut self.charge_panel),
            PanelId::Brightness => self
                .brightness_panel
                .as_mut()
                .map(|panel| panel as &mut dyn AdjustableComponent),
            PanelId::Thermal => Some(&mut self.thermal_panel),
        }
    }

    fn switch_panels(&mut self) {
        let next = match self.selected_panel {
            None => Some(PanelId::Charge),
            Some(PanelId::Charge) if self.brightness_panel.is_some() => Some(PanelId::Brightness),
            Some(PanelId::Charge | PanelId::Brightness) => Some(PanelId::Thermal),
            Some(PanelId::Thermal) => None,
        };

        self.toggle_panel(self.selected_panel);
        self.selected_panel = next;
        self.toggle_panel(next);
    }

    fn toggle_panel(&mut self, id: Option<PanelId>) {
        if let Some(panel) = id.and_then(|id| self.panel_mut(id)) {
            panel.panel().toggle();
        }
    }

    fn render_privacy_and_smbios_panels(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        theme: &Theme,
        info: &FrameworkInfo,
    ) {
        let [privacy_panel_area, smbios_panel_area] =
            Layout::horizontal([Constraint::Min(0), Constraint::Min(0)]).areas(area);

        // Privacy panel
        self.privacy_panel
            .render(frame, privacy_panel_area, theme, info);

        // SMBIOS panel
        self.smbios_panel
            .render(frame, smbios_panel_area, theme, info);
    }

    fn is_brightness_supported(info: &FrameworkInfo) -> bool {
        // NOTE: modifiying FP and KB brightness is not supported on FW 12
        info.platform != Some(framework_lib::smbios::Platform::Framework12IntelGen13)
    }
}

impl Component for MainComponent {
    fn set_graph_style(&mut self, style: GraphStyle) {
        self.charge_panel.set_graph_style(style);
        self.thermal_panel.set_graph_style(style);
    }

    fn record_sample(&mut self, info: &FrameworkInfo) {
        self.charge_panel.record_sample(info);
        self.thermal_panel.record_sample(info);
    }

    fn handle_input(&mut self, event: Event) -> Option<crate::app::AppEvent> {
        if let Event::Key(key) = &event {
            if key.kind == KeyEventKind::Press && key.code == KeyCode::Tab {
                self.switch_panels();
            }
        }

        self.selected_panel
            .and_then(|id| self.panel_mut(id))
            .and_then(|panel| panel.handle_input(event))
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme, info: &FrameworkInfo) {
        let [top_area, bottom_area] =
            Layout::vertical([Constraint::Min(17), Constraint::Min(0)]).areas(area);

        let [charge_panels_area, top_right_area] =
            Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)])
                .areas(top_area);
        let [top_right_area] = Layout::vertical([Constraint::Max(15)])
            .flex(Flex::Center)
            .areas(top_right_area);

        // Split bottom area: thermal panels (40%) | PD ports (60%)
        let [thermal_panels_area, pd_ports_panel_area] =
            Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
                .areas(bottom_area);

        // Render charge panels (graph + charge panel) in the top left area
        self.charge_panel
            .render(frame, charge_panels_area, theme, info);

        // Thermal panels (bottom left area)
        self.thermal_panel
            .render(frame, thermal_panels_area, theme, info);

        // PD Ports panel (bottom right area)
        self.pd_ports_panel
            .render(frame, pd_ports_panel_area, theme, info);

        // Split right panels area vertically
        // Show brightness panel only on supported platforms
        if let Some(brightness_panel) = &mut self.brightness_panel {
            let [brightness_panel_area, privacy_and_smbios_panels_area] =
                Layout::vertical([Constraint::Max(7), Constraint::Max(8)]).areas(top_right_area);

            // Brightness panel (top of right_area)
            brightness_panel.render(frame, brightness_panel_area, theme, info);

            // Privacy and SMBIOS panels
            self.render_privacy_and_smbios_panels(
                frame,
                privacy_and_smbios_panels_area,
                theme,
                info,
            );
        } else {
            // Privacy and SMBIOS panels
            self.render_privacy_and_smbios_panels(frame, top_right_area, theme, info);
        }
    }
}
