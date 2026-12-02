use framework_lib::power::{FanSpeed, TempSensor};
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

pub(super) struct TemperatureSeries {
    index: u8,
    pub(super) name: String,
    pub(super) reading: Option<u8>,
    pub(super) present: bool,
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
        let rpm = match info.present_fans().next().map(|fan| fan.speed) {
            Some(FanSpeed::Rpm(rpm)) => Some(u32::from(rpm)),
            _ => None,
        };
        self.fan_rpm_series.push(rpm);

        for series in &mut self.temperatures {
            series.reading = None;
        }
        if let Some(thermal) = &info.thermal {
            for series in &mut self.temperatures {
                series.present = false;
            }
            for sensor in &thermal.sensors {
                let series = match self
                    .temperatures
                    .iter()
                    .position(|series| series.index == sensor.index)
                {
                    Some(index) => &mut self.temperatures[index],
                    None => {
                        self.temperatures.push(TemperatureSeries {
                            index: sensor.index,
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
                series.name.clone_from(&sensor.name);
                series.present = true;
                if let TempSensor::Ok(temp) = sensor.temp {
                    series.reading = Some(temp);
                }
            }
        }

        for series in &mut self.temperatures {
            series.history.push(series.reading.map(u32::from));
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
    use framework_lib::power::{TempSensorInfo, ThermalInfo};

    use super::*;

    fn snapshot(sensors: &[(u8, &str, u8)]) -> FrameworkInfo {
        FrameworkInfo {
            thermal: Some(ThermalInfo {
                sensors: sensors
                    .iter()
                    .map(|&(index, name, temp)| TempSensorInfo {
                        index,
                        name: name.into(),
                        temp: TempSensor::Ok(temp),
                    })
                    .collect(),
                fans: Vec::new(),
                throttle: None,
            }),
            ..FrameworkInfo::default()
        }
    }

    #[test]
    fn cycles_present_sensors_and_keeps_selection_during_a_failed_read() {
        let mut graph = ThermalGraphPanelComponent::new();
        graph.record_sample(&snapshot(&[(1, "CPU", 50), (2, "Battery", 40)]));
        assert_eq!(graph.selected(), Some(0));

        assert_eq!(graph.cycle_temperature(false), Some("Battery"));

        graph.record_sample(&FrameworkInfo::default());
        assert_eq!(graph.selected(), Some(1));
        assert_eq!(graph.temperatures()[1].reading, None);

        graph.record_sample(&snapshot(&[(1, "CPU", 50)]));
        assert_eq!(graph.selected(), Some(0));
        assert_eq!(graph.cycle_temperature(true), None);
    }

    #[test]
    fn restores_saved_sensor_by_name_when_it_becomes_available() {
        let config: crate::config::Config =
            toml::from_str("theme = \"default\"\nthermal_sensor = \"Battery\"").unwrap();
        let mut graph = ThermalGraphPanelComponent::with_preferred_sensor(config.thermal_sensor);

        graph.record_sample(&snapshot(&[(1, "CPU", 50)]));
        assert_eq!(graph.selected(), Some(0));

        graph.record_sample(&snapshot(&[(0, "Battery", 40), (1, "CPU", 50)]));
        assert_eq!(graph.selected(), Some(1));
        assert_eq!(graph.cycle_temperature(true), Some("CPU"));
    }
}
