use framework_lib::power::FanSpeed;
use ratatui::{
    layout::{Constraint, Flex, Layout, Rect},
    prelude::*,
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::tui::theme::Theme;

use super::thermal_graph_panel::{FanSeries, TemperatureSeries, ThermalGraphPanelComponent};
use super::AdjustablePanel;

#[derive(Default)]
pub struct ThermalPanelComponent(pub AdjustablePanel);

impl ThermalPanelComponent {
    fn render_fan_speed(
        &self,
        frame: &mut Frame,
        key_area: Rect,
        value_area: Rect,
        theme: &Theme,
        fan: Option<&FanSeries>,
        selected: bool,
    ) {
        let fan_rpm_text = match fan.and_then(|fan| fan.speed) {
            Some(FanSpeed::Rpm(rpm)) => format!("{} RPM", rpm),
            Some(FanSpeed::Stalled) => "Stalled".to_string(),
            _ => "N/A".to_string(),
        };

        let name = fan.map_or("Fan Speed", |fan| fan.name.as_str());
        frame.render_widget(
            Paragraph::new(format!("{} {}", if selected { "▼" } else { " " }, name)),
            key_area,
        );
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

    fn render_fans(
        &self,
        frame: &mut Frame,
        theme: &Theme,
        fans: &[Option<(usize, &FanSeries)>],
        selected_fan: Option<usize>,
        areas: impl Iterator<Item = (Rect, Rect)>,
    ) {
        for (&fan, (key_area, value_area)) in fans.iter().zip(areas) {
            let selected = fan.is_some_and(|(index, _)| Some(index) == selected_fan);
            self.render_fan_speed(
                frame,
                key_area,
                value_area,
                theme,
                fan.map(|(_, series)| series),
                selected,
            );
        }
    }

    fn render_temp_sensors(
        &self,
        frame: &mut Frame,
        theme: &Theme,
        sensors: &[(usize, &TemperatureSeries)],
        selected_sensor: Option<usize>,
        areas: impl Iterator<Item = (Rect, Rect)>,
    ) {
        for (&(index, sensor), (key_area, value_area)) in sensors.iter().zip(areas) {
            self.render_temp_sensor(
                frame,
                key_area,
                value_area,
                theme,
                sensor,
                Some(index) == selected_sensor,
            );
        }
    }

    pub fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: &Theme,
        graph: &ThermalGraphPanelComponent,
    ) {
        let sensors: Vec<_> = graph.temperatures().collect();
        let mut fans: Vec<_> = graph.fans().map(Some).collect();
        // Keep a Fan Speed row with N/A when there are no fan readings.
        if fans.is_empty() {
            fans.push(None);
        }
        let separator = usize::from(!sensors.is_empty());
        let content_height = fans.len() + separator + sensors.len();
        let panel_height = (content_height + 4) as u16;

        let [area] = Layout::vertical([Constraint::Max(panel_height)])
            .flex(Flex::Center)
            .areas(area);

        let block = Block::default()
            .title(" Thermal ")
            .borders(Borders::ALL)
            .border_type(self.0.border_type())
            .border_style(self.0.borders_style(theme));

        let inner = block.inner(area);
        let padding = u16::from(usize::from(inner.height) >= content_height + 2);
        let [keys_area, values_area] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
                .vertical_margin(padding)
                .areas(inner);

        let height = usize::from(keys_area.height);
        let sensor_row = usize::from(!sensors.is_empty() && height >= 2);
        let separator = usize::from(separator > 0 && height >= 3);
        let visible_fans = fans.len().min(height - sensor_row - separator);
        let rows_before_sensors = visible_fans + separator;
        let visible_sensors = sensors.len().min(height - rows_before_sensors);
        let fan_start = Self::visible_start(
            fans.iter()
                .position(|fan| fan.is_some_and(|(index, _)| Some(index) == graph.selected_fan())),
            visible_fans,
        );
        let sensor_start = Self::visible_start(
            sensors
                .iter()
                .position(|(index, _)| Some(*index) == graph.selected_sensor()),
            visible_sensors,
        );
        let vertical_constraints =
            vec![Constraint::Length(1); visible_fans + separator + visible_sensors];

        let rows = Layout::vertical(&vertical_constraints).horizontal_margin(1);
        let key_areas = rows.split(keys_area);
        let value_areas = rows.split(values_area);
        let row_areas = key_areas.iter().copied().zip(value_areas.iter().copied());

        self.render_fans(
            frame,
            theme,
            &fans[fan_start..fan_start + visible_fans],
            graph.selected_fan(),
            row_areas.clone(),
        );

        self.render_temp_sensors(
            frame,
            theme,
            &sensors[sensor_start..sensor_start + visible_sensors],
            graph.selected_sensor(),
            row_areas.skip(rows_before_sensors),
        );

        frame.render_widget(block, area);
    }

    // Scroll just enough to fit the selected row in the visible window.
    fn visible_start(selected: Option<usize>, visible_rows: usize) -> usize {
        selected.map_or(0, |row| (row + 1).saturating_sub(visible_rows))
    }
}
