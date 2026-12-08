use std::collections::BTreeMap;

use framework_lib::power::{FanSpeed, TempSensor};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::Style,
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

#[derive(Default)]
struct SessionAverage {
    sum: u64,
    count: u64,
}

impl SessionAverage {
    fn record(&mut self, value: u64) {
        self.sum += value;
        self.count += 1;
    }

    fn rounded(&self) -> Option<u64> {
        (self.sum + self.count / 2).checked_div(self.count)
    }
}

pub struct FanSeries {
    pub name: String,
    pub speed: Option<FanSpeed>,
    present: bool,
    avg: SessionAverage,
    history: HistoryGraph,
}

pub struct TemperatureSeries {
    index: u8,
    pub name: String,
    pub reading: Option<u8>,
    present: bool,
    avg: SessionAverage,
    history: HistoryGraph,
}

pub struct ThermalGraphPanelComponent {
    style: GraphStyle,
    fans: BTreeMap<usize, FanSeries>,
    selected_fan: Option<usize>,
    temperatures: Vec<TemperatureSeries>,
    selected_sensor: Option<usize>,
    // Saved name to restore once the firmware reports that sensor.
    preferred_sensor: Option<String>,
}

impl Default for ThermalGraphPanelComponent {
    fn default() -> Self {
        Self::new(None)
    }
}

impl ThermalGraphPanelComponent {
    pub fn new(preferred_sensor: Option<String>) -> Self {
        Self {
            style: GraphStyle::default(),
            fans: BTreeMap::new(),
            selected_fan: None,
            temperatures: Vec::new(),
            selected_sensor: None,
            preferred_sensor,
        }
    }

    pub fn set_graph_style(&mut self, style: GraphStyle) {
        self.style = style;
    }

    pub fn temperatures(&self) -> impl DoubleEndedIterator<Item = (usize, &TemperatureSeries)> {
        self.temperatures
            .iter()
            .enumerate()
            .filter(|(_, sensor)| sensor.present)
    }

    pub fn selected_sensor(&self) -> Option<usize> {
        self.selected_sensor
    }

    pub fn cycle_temperature_down(&mut self) -> Option<&str> {
        let next = self
            .temperatures()
            .find(|(index, _)| {
                self.selected_sensor
                    .is_none_or(|selected| *index > selected)
            })
            .or_else(|| self.temperatures().next())
            .map(|(index, _)| index);
        self.select_temperature(next)
    }

    pub fn cycle_temperature_up(&mut self) -> Option<&str> {
        let next = self
            .temperatures()
            .rfind(|(index, _)| {
                self.selected_sensor
                    .is_none_or(|selected| *index < selected)
            })
            .or_else(|| self.temperatures().next_back())
            .map(|(index, _)| index);
        self.select_temperature(next)
    }

    fn select_temperature(&mut self, next: Option<usize>) -> Option<&str> {
        if self.selected_sensor == next {
            return None;
        }

        self.selected_sensor = next;
        let index = next?;
        self.preferred_sensor = None;
        Some(&self.temperatures[index].name)
    }

    pub fn fans(&self) -> impl DoubleEndedIterator<Item = (usize, &FanSeries)> {
        self.fans
            .iter()
            .filter(|(_, fan)| fan.present)
            .map(|(&index, fan)| (index, fan))
    }

    pub fn selected_fan(&self) -> Option<usize> {
        self.selected_fan
    }

    pub fn cycle_fan_right(&mut self) {
        let next = self
            .fans()
            .find(|(index, _)| self.selected_fan.is_none_or(|selected| *index > selected))
            .or_else(|| self.fans().next())
            .map(|(index, _)| index);
        self.selected_fan = next;
    }

    pub fn cycle_fan_left(&mut self) {
        let next = self
            .fans()
            .rfind(|(index, _)| self.selected_fan.is_none_or(|selected| *index < selected))
            .or_else(|| self.fans().next_back())
            .map(|(index, _)| index);
        self.selected_fan = next;
    }

    pub fn record_sample(&mut self, info: &FrameworkInfo) {
        self.record_fans(info);
        self.record_temperatures(info);
    }

    fn record_fans(&mut self, info: &FrameworkInfo) {
        // A failed poll clears readings while preserving the last known fan slots.
        for fan in self.fans.values_mut() {
            fan.speed = None;
            if info.thermal.is_some() {
                fan.present = false;
            }
        }

        // Update each slot in place to keep its existing graph history.
        for fan in info.present_fans() {
            let series = self.fans.entry(fan.index).or_insert_with(|| FanSeries {
                name: fan.name.clone(),
                speed: None,
                present: true,
                avg: SessionAverage::default(),
                history: HistoryGraph::new(FAN_SCALE_FLOOR_RPM, FAN_SCALE_STEP_RPM),
            });
            series.name.clone_from(&fan.name);
            series.speed = Some(fan.speed);
            series.present = true;
        }

        for fan in self.fans.values_mut() {
            let rpm = match fan.speed {
                Some(FanSpeed::Rpm(rpm)) => {
                    fan.avg.record(u64::from(rpm));
                    Some(u32::from(rpm))
                }
                _ => None,
            };
            fan.history.push(rpm);
        }

        if self
            .selected_fan
            .is_none_or(|index| !self.fans[&index].present)
        {
            let first_fan = self.fans().next().map(|(index, _)| index);
            self.selected_fan = first_fan;
        }
    }

    fn record_temperatures(&mut self, info: &FrameworkInfo) {
        // Only a successful snapshot can tell us that a sensor has disappeared.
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
                            avg: SessionAverage::default(),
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
                    series.avg.record(u64::from(temp));
                }
            }
        }

        // Missing readings advance the history by one gap.
        for series in &mut self.temperatures {
            series.history.push(series.reading.map(u32::from));
        }

        if let Some(name) = &self.preferred_sensor {
            if let Some(index) = self
                .temperatures
                .iter()
                .position(|series| series.present && &series.name == name)
            {
                self.selected_sensor = Some(index);
                self.preferred_sensor = None;
            }
        }

        if self
            .selected_sensor
            .is_none_or(|index| !self.temperatures[index].present)
        {
            self.selected_sensor = self
                .temperatures
                .iter()
                .position(|series| series.present && series.reading.is_some());
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let [fan_area, temp_area] =
            Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
        let label_style = Style::new().fg(theme.text).bg(theme.background);

        if let Some(selected) = self.selected_fan {
            let fan = &self.fans[&selected];
            let history = &fan.history;
            let average = fan
                .avg
                .rounded()
                .map_or_else(|| "N/A".into(), |rpm| format!("Avg {rpm} RPM"));
            frame.render_widget(
                history
                    .bars(theme.fan_rpm_graph)
                    .with_style(self.style)
                    .with_scale_label(format!("{} RPM", history.upper_bound()), label_style)
                    .with_custom_label(average, label_style),
                fan_area,
            );
        }

        if let Some(selected) = self.selected_sensor {
            let sensor = &self.temperatures[selected];
            let history = &sensor.history;
            let average = sensor
                .avg
                .rounded()
                .map_or_else(|| "N/A".into(), |temp| format!("Avg {temp} °C"));
            frame.render_widget(
                history
                    .bars(theme.temperature_graph)
                    .with_style(self.style)
                    .mirrored()
                    .with_scale_label(format!("{} °C", history.upper_bound()), label_style)
                    .with_custom_label(average, label_style),
                temp_area,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use framework_lib::power::{TempSensorInfo, ThermalInfo};
    use ratatui::{backend::TestBackend, style::Modifier, Terminal};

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
        let mut graph = ThermalGraphPanelComponent::new(None);
        graph.record_sample(&snapshot(&[(1, "CPU", 50), (2, "Battery", 40)]));
        assert_eq!(graph.selected_sensor(), Some(0));

        assert_eq!(graph.cycle_temperature_up(), Some("Battery"));

        graph.record_sample(&FrameworkInfo::default());
        assert_eq!(graph.selected_sensor(), Some(1));
        assert_eq!(graph.temperatures[1].reading, None);

        graph.record_sample(&snapshot(&[(1, "CPU", 50)]));
        assert_eq!(graph.selected_sensor(), Some(0));
        assert_eq!(graph.cycle_temperature_down(), None);
    }

    #[test]
    fn restores_saved_sensor_by_name_when_it_becomes_available() {
        let config: crate::config::Config =
            toml::from_str("theme = \"default\"\nthermal_sensor = \"Battery\"").unwrap();
        let mut graph = ThermalGraphPanelComponent::new(config.thermal_sensor);

        graph.record_sample(&snapshot(&[(1, "CPU", 50)]));
        assert_eq!(graph.selected_sensor(), Some(0));

        graph.record_sample(&snapshot(&[(0, "Battery", 40), (1, "CPU", 50)]));
        assert_eq!(graph.selected_sensor(), Some(1));
        assert_eq!(graph.cycle_temperature_down(), Some("CPU"));
    }

    #[test]
    fn cycles_fan_slots_independently_of_the_temperature_sensor() {
        use framework_lib::power::FanInfo;

        let mut graph = ThermalGraphPanelComponent::new(None);
        let mut info = snapshot(&[(0, "CPU", 50), (1, "Memory", 40)]);
        info.thermal.as_mut().unwrap().fans = [
            (0, "APU Fan", FanSpeed::Rpm(0)),
            (1, "Front Fan", FanSpeed::NotPresent),
            (2, "Third Fan", FanSpeed::Rpm(1_200)),
        ]
        .into_iter()
        .map(|(index, name, speed)| FanInfo {
            index,
            name: name.into(),
            speed,
        })
        .collect();

        graph.record_sample(&info);
        assert_eq!(graph.selected_fan(), Some(0));
        graph.cycle_fan_right();
        assert_eq!(graph.selected_fan(), Some(2));
        assert_eq!(graph.selected_sensor(), Some(0));

        graph.record_sample(&FrameworkInfo::default());
        assert_eq!(graph.selected_fan(), Some(2));

        graph.cycle_fan_right();
        assert_eq!(graph.selected_fan(), Some(0));
        graph.cycle_fan_left();
        assert_eq!(graph.selected_fan(), Some(2));
    }

    #[test]
    fn tracks_session_averages_for_each_source_through_failed_polls() {
        use framework_lib::power::FanInfo;

        let mut graph = ThermalGraphPanelComponent::default();
        let mut info = snapshot(&[(0, "CPU", 80), (1, "Memory", 40)]);
        let thermal = info.thermal.as_mut().unwrap();
        thermal.fans = vec![
            FanInfo {
                index: 0,
                name: "First Fan".into(),
                speed: FanSpeed::Rpm(0),
            },
            FanInfo {
                index: 1,
                name: "Second Fan".into(),
                speed: FanSpeed::Rpm(2_400),
            },
        ];
        graph.record_sample(&info);
        assert_eq!(graph.fans[&0].avg.rounded(), Some(0));
        graph.record_sample(&FrameworkInfo::default());

        let thermal = info.thermal.as_mut().unwrap();
        thermal.fans[0].speed = FanSpeed::Rpm(1_200);
        thermal.fans[1].speed = FanSpeed::Rpm(1_800);
        thermal.sensors[0].temp = TempSensor::Ok(65);
        thermal.sensors[1].temp = TempSensor::Ok(45);
        graph.record_sample(&info);

        assert_eq!(graph.fans[&0].avg.rounded(), Some(600));
        assert_eq!(graph.fans[&1].avg.rounded(), Some(2_100));
        assert_eq!(graph.temperatures[0].avg.rounded(), Some(73));
        assert_eq!(graph.temperatures[1].avg.rounded(), Some(43));

        let mut new_session = ThermalGraphPanelComponent::default();
        new_session.record_sample(&info);
        assert_eq!(new_session.fans[&1].avg.rounded(), Some(1_800));
        assert_eq!(new_session.temperatures[0].avg.rounded(), Some(65));
    }

    #[test]
    fn renders_selected_session_averages_on_the_right() {
        use framework_lib::power::FanInfo;

        let mut graph = ThermalGraphPanelComponent::default();
        let mut info = snapshot(&[(0, "CPU", 87), (1, "Memory", 40)]);
        let thermal = info.thermal.as_mut().unwrap();
        thermal.sensors[1].temp = TempSensor::Error;
        thermal.fans = vec![
            FanInfo {
                index: 0,
                name: "First Fan".into(),
                speed: FanSpeed::Rpm(4_200),
            },
            FanInfo {
                index: 1,
                name: "Second Fan".into(),
                speed: FanSpeed::Stalled,
            },
        ];
        graph.record_sample(&info);

        let mut terminal = Terminal::new(TestBackend::new(40, 4)).unwrap();
        for (fan_label, temp_label) in [("Avg 4200 RPM", "Avg 87 °C"), ("N/A", "N/A")] {
            terminal
                .draw(|frame| graph.render(frame, frame.area(), &Theme::default()))
                .unwrap();
            let buffer = terminal.backend().buffer();
            for (row, label) in [(0, fan_label), (3, temp_label)] {
                let start = 40 - label.chars().count() as u16;
                let readout = (start..40)
                    .map(|column| buffer[(column, row)].symbol())
                    .collect::<String>();
                assert_eq!(readout, label);
                assert!(buffer[(39, row)].modifier.contains(Modifier::DIM));
            }
            graph.cycle_fan_right();
            graph.cycle_temperature_down();
        }
    }
}
