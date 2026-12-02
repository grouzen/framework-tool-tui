use ratatui::{
    layout::{Constraint, Layout, Rect},
    Frame,
};

use crate::{
    framework::info::FrameworkInfo,
    tui::{graph_style::GraphStyle, theme::Theme},
};

use super::history_graph::HistoryGraph;

const FAN_SCALE_FLOOR_RPM: u32 = 120;
const FAN_SCALE_STEP_RPM: u32 = 100;
const TEMP_SCALE_FLOOR_CELSIUS: u32 = 2;
const TEMP_SCALE_STEP_CELSIUS: u32 = 5;
const FAN_STALLED: u16 = 0xfffe;
const TEMP_NOT_PRESENT: u8 = 0xff;

pub(super) struct TemperatureSeries {
    pub(super) name: String,
    pub(super) reading: Option<i16>,
    present: bool,
    history: HistoryGraph,
}

pub struct ThermalGraphPanelComponent {
    style: GraphStyle,
    fan_rpm_series: HistoryGraph,
    temperatures: Vec<TemperatureSeries>,
    selected: Option<usize>,
    preferred_sensor: Option<String>,
}

impl Default for ThermalGraphPanelComponent {
    fn default() -> Self {
        Self::new()
    }
}

impl ThermalGraphPanelComponent {
    pub fn new() -> Self {
        Self::with_preferred_sensor(None)
    }

    pub(super) fn with_preferred_sensor(preferred_sensor: Option<String>) -> Self {
        Self {
            style: GraphStyle::default(),
            fan_rpm_series: HistoryGraph::new(FAN_SCALE_FLOOR_RPM, FAN_SCALE_STEP_RPM),
            temperatures: Vec::new(),
            selected: None,
            preferred_sensor,
        }
    }

    pub(super) fn set_graph_style(&mut self, style: GraphStyle) {
        self.style = style;
    }

    pub(super) fn temperatures(&self) -> &[TemperatureSeries] {
        &self.temperatures
    }

    pub(super) fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub(super) fn cycle_temperature(&mut self, forward: bool) -> Option<&str> {
        let previous = self.selected;
        let mut available = self
            .temperatures
            .iter()
            .enumerate()
            .filter_map(|(index, series)| series.present.then_some(index));
        self.selected = if forward {
            available
                .clone()
                .find(|&index| self.selected.is_none_or(|selected| index > selected))
                .or_else(|| available.next())
        } else {
            available
                .clone()
                .rev()
                .find(|&index| self.selected.is_none_or(|selected| index < selected))
                .or_else(|| available.next_back())
        };
        if self.selected == previous {
            return None;
        }

        let index = self.selected?;
        self.preferred_sensor = None;
        Some(&self.temperatures[index].name)
    }

    pub(super) fn record_sample(&mut self, info: &FrameworkInfo) {
        let rpm = info
            .fan_rpm
            .as_ref()
            .and_then(|rpms| rpms.first())
            .copied()
            .filter(|&rpm| rpm != FAN_STALLED);
        self.fan_rpm_series.push(rpm.map(u32::from));

        for series in &mut self.temperatures {
            series.reading = None;
        }
        for sensor in &info.temp_sensors {
            let series = match self
                .temperatures
                .iter()
                .position(|series| series.name == sensor.name)
            {
                Some(index) => &mut self.temperatures[index],
                None => {
                    self.temperatures.push(TemperatureSeries {
                        name: sensor.name.clone(),
                        reading: None,
                        present: false,
                        history: HistoryGraph::new(
                            TEMP_SCALE_FLOOR_CELSIUS,
                            TEMP_SCALE_STEP_CELSIUS,
                        ),
                    });
                    self.temperatures.last_mut().expect("sensor was just added")
                }
            };
            series.present = sensor.raw_value != TEMP_NOT_PRESENT;
            series.reading = sensor.temp_celsius;
        }

        for series in &mut self.temperatures {
            series
                .history
                .push(series.reading.map(|temp| temp.max(0) as u32));
        }

        if let Some(name) = &self.preferred_sensor {
            if let Some(index) = self
                .temperatures
                .iter()
                .position(|series| series.present && &series.name == name)
            {
                self.selected = Some(index);
                self.preferred_sensor = None;
            }
        }

        if self
            .selected
            .is_none_or(|index| !self.temperatures[index].present)
        {
            self.selected = self
                .temperatures
                .iter()
                .position(|series| series.present && series.reading.is_some());
        }
    }

    pub(super) fn render(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let fan = self
            .fan_rpm_series
            .bars(theme.thermal_graph_dark)
            .style(self.style);
        if let Some(selected) = self.selected {
            let [fan_area, temp_area] =
                Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .areas(area);
            frame.render_widget(fan, fan_area);
            frame.render_widget(
                self.temperatures[selected]
                    .history
                    .bars(theme.thermal_graph_light)
                    .style(self.style)
                    .mirrored(),
                temp_area,
            );
        } else {
            frame.render_widget(fan, area);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::framework::info::TempSensorInfo;

    use super::*;

    #[test]
    fn cycles_present_sensors_and_keeps_selection_during_a_failed_read() {
        let mut graph = ThermalGraphPanelComponent::new();
        let info = FrameworkInfo {
            temp_sensors: [
                ("Absent", 0xff, None),
                ("CPU", 123, Some(50)),
                ("Battery", 113, Some(40)),
            ]
            .into_iter()
            .map(|(name, raw_value, temp_celsius)| TempSensorInfo {
                name: name.into(),
                temp_celsius,
                raw_value,
            })
            .collect(),
            ..FrameworkInfo::default()
        };

        graph.record_sample(&info);
        assert_eq!(graph.selected(), Some(1));

        graph.cycle_temperature(false);
        assert_eq!(graph.selected(), Some(2));

        graph.record_sample(&FrameworkInfo::default());
        assert_eq!(graph.selected(), Some(2));
        assert_eq!(graph.temperatures()[2].reading, None);

        graph.cycle_temperature(true);
        assert_eq!(graph.selected(), Some(1));
    }

    #[test]
    fn restores_saved_sensor_by_name_when_it_becomes_available() {
        let config: crate::config::Config =
            toml::from_str("theme = \"default\"\nthermal_sensor = \"Battery\"").unwrap();
        let mut graph = ThermalGraphPanelComponent::with_preferred_sensor(config.thermal_sensor);
        let mut info = FrameworkInfo {
            temp_sensors: vec![
                TempSensorInfo {
                    name: "CPU".into(),
                    temp_celsius: Some(50),
                    raw_value: 123,
                },
                TempSensorInfo {
                    name: "Battery".into(),
                    temp_celsius: None,
                    raw_value: TEMP_NOT_PRESENT,
                },
            ],
            ..FrameworkInfo::default()
        };

        graph.record_sample(&info);
        assert_eq!(graph.selected(), Some(0));

        info.temp_sensors[1].raw_value = 113;
        info.temp_sensors[1].temp_celsius = Some(40);
        info.temp_sensors.reverse();
        graph.record_sample(&info);

        assert_eq!(graph.selected(), Some(1));
        assert_eq!(graph.cycle_temperature(true), Some("CPU"));
    }
}
