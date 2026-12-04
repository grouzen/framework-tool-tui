use framework_lib::power::FanSpeed;
use ratatui::{
    layout::{Constraint, Flex, Layout, Rect},
    prelude::*,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::{framework::info::FrameworkInfo, tui::theme::Theme};

use super::thermal_graph_panel::{TemperatureSeries, ThermalGraphPanelComponent};
use super::AdjustablePanel;

#[derive(Default)]
pub struct ThermalPanelComponent(pub(super) AdjustablePanel);

impl ThermalPanelComponent {
    fn render_fan_speed(
        &self,
        frame: &mut Frame,
        key_area: Rect,
        value_area: Rect,
        theme: &Theme,
        info: &FrameworkInfo,
    ) {
        let fan_rpm_text = match info.present_fans().next().map(|fan| fan.speed) {
            Some(FanSpeed::Rpm(rpm)) => format!("{rpm} RPM"),
            Some(FanSpeed::Stalled) => "Stalled".to_string(),
            _ => "N/A".to_string(),
        };

        frame.render_widget(Paragraph::new("▼ Fan Speed"), key_area);
        frame.render_widget(
            Paragraph::new(fan_rpm_text).style(Style::default().fg(theme.informative_text)),
            value_area,
        );
    }

    fn render_temp_sensor(
        &self,
        frame: &mut Frame,
        key_area: Rect,
        value_area: Rect,
        theme: &Theme,
        sensor: &TemperatureSeries,
        selected: bool,
    ) {
        let temp_text = match sensor.reading {
            Some(temp) => format!("{} °C", temp),
            None => "N/A".to_string(),
        };

        frame.render_widget(
            Paragraph::new(format!(
                "{} {}",
                if selected { "▲" } else { " " },
                sensor.name
            )),
            key_area,
        );
        frame.render_widget(
            Paragraph::new(temp_text).style(Style::default().fg(theme.informative_text)),
            value_area,
        );
    }

    pub(super) fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: &Theme,
        info: &FrameworkInfo,
        graph: &ThermalGraphPanelComponent,
    ) {
        let sensors: Vec<_> = graph
            .temperatures()
            .iter()
            .enumerate()
            .filter(|(_, sensor)| sensor.present)
            .collect();
        let sensor_count = sensors.len();
        let separator_height = u16::from(sensor_count > 0);
        // Fan row, separator, temperature rows, borders, and optional padding.
        let panel_height = 1 + separator_height + sensor_count as u16 + 4;

        let [area] = Layout::vertical([Constraint::Max(panel_height)])
            .flex(Flex::Center)
            .areas(area);

        let block = Block::default()
            .title(" Thermal ")
            .borders(Borders::ALL)
            .border_type(self.0.border_type())
            .border_style(self.0.borders_style(theme));

        let inner = block.inner(area);
        let padding = u16::from(
            usize::from(inner.height) >= sensor_count + usize::from(separator_height) + 3,
        );
        let [keys_area, values_area] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
                .vertical_margin(padding)
                .areas(inner);

        // Keep both readings visible when there are only two content rows.
        let rows_before_sensors = 1 + if keys_area.height >= 3 {
            separator_height
        } else {
            0
        };
        let visible_sensors =
            usize::from(keys_area.height.saturating_sub(rows_before_sensors)).min(sensor_count);
        let rows_before_sensors = usize::from(rows_before_sensors);
        let first_sensor = sensors
            .iter()
            .position(|(index, _)| Some(*index) == graph.selected())
            .map_or(0, |selected| (selected + 1).saturating_sub(visible_sensors))
            .min(sensor_count - visible_sensors);
        let vertical_constraints =
            vec![Constraint::Length(1); visible_sensors + rows_before_sensors];

        let key_areas = Layout::vertical(&vertical_constraints)
            .horizontal_margin(1)
            .split(keys_area);
        let value_areas = Layout::vertical(&vertical_constraints)
            .horizontal_margin(1)
            .split(values_area);

        // Render fan speed in the first row
        if let (Some(&key_area), Some(&value_area)) = (key_areas.first(), value_areas.first()) {
            self.render_fan_speed(frame, key_area, value_area, theme, info);
        }

        // Render each temp sensor in subsequent rows
        for (i, &(index, sensor)) in sensors[first_sensor..first_sensor + visible_sensors]
            .iter()
            .enumerate()
        {
            if let (Some(&key_area), Some(&value_area)) = (
                key_areas.get(i + rows_before_sensors),
                value_areas.get(i + rows_before_sensors),
            ) {
                self.render_temp_sensor(
                    frame,
                    key_area,
                    value_area,
                    theme,
                    sensor,
                    graph.selected() == Some(index),
                );
            }
        }

        frame.render_widget(block, area);
    }
}
