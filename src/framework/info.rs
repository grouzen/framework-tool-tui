use std::collections::VecDeque;
use std::time::Duration;

use dmidecode::Structure;
use framework_lib::chromium_ec::commands::FpLedBrightnessLevel;
use framework_lib::power::UsbChargingType;
use framework_lib::power::UsbPdPowerInfo;
use framework_lib::power::UsbPowerRoles;
use framework_lib::power::{FanInfo, FanSpeed, PowerInfo, ThermalInfo};
use framework_lib::smbios::Platform;
use framework_lib::smbios::SmbiosStore;

const CURRENT_WINDOW: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct FrameworkInfo {
    pub charge_percentage: Option<u32>,
    pub charger_voltage: Option<u32>,
    pub charger_current: Option<u32>,
    pub battery_power_watts: Option<f64>,
    pub battery_eta: Option<Duration>,
    pub design_capacity: Option<u32>,
    pub last_full_charge_capacity: Option<u32>,
    pub cycle_count: Option<u32>,
    pub capacity_loss_percentage: Option<f32>,
    pub capacity_loss_per_cycle: Option<f32>,
    pub is_charging: bool,
    pub is_ac_connected: bool,
    pub charging_status: &'static str,
    pub max_charge_limit: Option<u8>,
    pub is_microphone_enabled: bool,
    pub is_camera_enabled: bool,
    pub fp_brightness_percentage: Option<u8>,
    // pub fp_brightness_level: Option<FpLedBrightnessLevel>,
    pub kb_brightness_percentage: Option<u8>,
    pub smbios_version: Option<String>,
    pub smbios_release_date: Option<String>,
    pub smbios_vendor: Option<String>,
    pub pd_ports: PdPortsInfo,
    pub platform: Option<Platform>,
    pub thermal: Option<ThermalInfo>,
}

impl FrameworkInfo {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        power: &Option<PowerInfo>,
        charge_limit: &Option<(u8, u8)>,
        privacy: &Option<(bool, bool)>,
        fp_brightness: &Option<(u8, Option<FpLedBrightnessLevel>)>,
        kb_brightness: Option<u8>,
        smbios: &Option<SmbiosStore>,
        pd_ports: Vec<Option<UsbPdPowerInfo>>,
        platform: Option<Platform>,
        thermal: Option<ThermalInfo>,
        battery_currents: &VecDeque<(u32, Duration)>,
    ) -> Self {
        Self {
            charge_percentage: charge_percentage(power),
            charger_voltage: charger_voltage(power),
            charger_current: charger_current(power),
            battery_power_watts: battery_power_watts(power),
            battery_eta: battery_eta(battery_currents, power, charge_limit),
            design_capacity: design_capacity(power),
            last_full_charge_capacity: last_full_charge_capacity(power),
            cycle_count: cycle_count(power),
            capacity_loss_percentage: capacity_loss_percentage(power),
            capacity_loss_per_cycle: capacity_loss_per_cycle(power),
            is_charging: is_charging(power),
            is_ac_connected: is_ac_connected(power),
            charging_status: charging_status(power),
            max_charge_limit: max_charge_limit(charge_limit),
            is_microphone_enabled: is_microphone_enabled(privacy),
            is_camera_enabled: is_camera_enabled(privacy),
            fp_brightness_percentage: fp_brightness_percentage(fp_brightness),
            // fp_brightness_level: fp_brightness_level(fp_brightness),
            kb_brightness_percentage: kb_brightness_percentage(kb_brightness),
            smbios_version: smbios_version(smbios),
            smbios_release_date: smbios_release_date(smbios),
            smbios_vendor: smbios_vendor(smbios),
            pd_ports: pd_ports_info(pd_ports, platform),
            platform,
            thermal,
        }
    }

    pub fn present_fans(&self) -> impl Iterator<Item = &FanInfo> {
        self.thermal
            .iter()
            .flat_map(|thermal| &thermal.fans)
            .filter(|fan| fan.speed != FanSpeed::NotPresent)
    }
}

#[derive(Default)]
pub struct PdPortsInfo {
    pub left_back: Option<PdPortInfo>,
    pub left_front: Option<PdPortInfo>,
    pub right_back: Option<PdPortInfo>,
    pub right_front: Option<PdPortInfo>,
}

#[derive(Default)]
pub struct PdPortInfo {
    pub role: String,
    pub is_active_input: bool,
    pub dualrole: String,
    pub charging_type: String,
    pub max_power: u32,
    pub voltage_now: f32,
    pub voltage_max: f32,
    pub current_limit: u16,
    pub current_max: u16,
}

/// Physical USB-C slot of an EC PD port.
#[derive(Debug, Clone, Copy)]
enum PdPortSlot {
    RightBack,
    RightFront,
    LeftFront,
    LeftBack,
}

/// Physical slot for each EC PD port, indexed by EC port (0..=3).
/// `framework_lib` labels EC ports 0..=3 right-back, right-front, left-front,
/// left-back (see `get_and_print_pd_info` in its `power.rs`).
const DEFAULT_PD_PORT_ORDER: [PdPortSlot; 4] = [
    PdPortSlot::RightBack,
    PdPortSlot::RightFront,
    PdPortSlot::LeftFront,
    PdPortSlot::LeftBack,
];

/// On the Laptop 13 Pro (Intel Core Ultra Series 3) the front and back slots
/// are physically swapped, see https://github.com/grouzen/framework-tool-tui/issues/138.
const CORE_ULTRA_3_PD_PORT_ORDER: [PdPortSlot; 4] = [
    PdPortSlot::RightFront,
    PdPortSlot::RightBack,
    PdPortSlot::LeftBack,
    PdPortSlot::LeftFront,
];

fn charge_percentage(power: &Option<PowerInfo>) -> Option<u32> {
    power.as_ref().and_then(|power| {
        power
            .battery
            .as_ref()
            .map(|battery| battery.charge_percentage)
    })
}

fn charger_voltage(power: &Option<PowerInfo>) -> Option<u32> {
    power.as_ref().and_then(|power| {
        power
            .battery
            .as_ref()
            .map(|battery| battery.present_voltage)
    })
}

fn charger_current(power: &Option<PowerInfo>) -> Option<u32> {
    power
        .as_ref()
        .and_then(|power| power.battery.as_ref().map(|battery| battery.present_rate))
}

fn battery_power_watts(power: &Option<PowerInfo>) -> Option<f64> {
    let battery = power.as_ref()?.battery.as_ref()?;

    match (battery.charging, battery.discharging, battery.present_rate) {
        (false, false, 0) => Some(0.0),
        (_, _, 0) => None,
        (true, false, _) | (false, true, _) if battery.present_voltage > 0 => {
            let watts =
                f64::from(battery.present_voltage) * f64::from(battery.present_rate) / 1_000_000.0;
            Some(if battery.charging { watts } else { -watts })
        }
        _ => None,
    }
}

fn battery_eta(
    currents: &VecDeque<(u32, Duration)>,
    power: &Option<PowerInfo>,
    charge_limit: &Option<(u8, u8)>,
) -> Option<Duration> {
    let battery = power.as_ref()?.battery.as_ref()?;

    let mut time_left = CURRENT_WINDOW;
    let mut weighted_current = 0.0;
    for &(current, interval) in currents.iter().rev() {
        let sample_time = interval.min(time_left);
        weighted_current += f64::from(current) * sample_time.as_secs_f64();
        time_left -= sample_time;
        if time_left.is_zero() {
            break;
        }
    }
    let average_current = weighted_current / (CURRENT_WINDOW - time_left).as_secs_f64();

    let remaining = f64::from(battery.remaining_capacity);
    let capacity_to_go = if battery.charging {
        let limit = max_charge_limit(charge_limit)
            .filter(|&limit| limit <= 100)
            .unwrap_or(100);
        let target = f64::from(battery.last_full_charge_capacity) * f64::from(limit) / 100.0;
        (target - remaining).max(0.0)
    } else {
        remaining
    };

    Duration::try_from_secs_f64(capacity_to_go / average_current * 3600.0).ok()
}

fn design_capacity(power: &Option<PowerInfo>) -> Option<u32> {
    power.as_ref().and_then(|power| {
        power
            .battery
            .as_ref()
            .map(|battery| battery.design_capacity)
    })
}

fn last_full_charge_capacity(power: &Option<PowerInfo>) -> Option<u32> {
    power.as_ref().and_then(|power| {
        power
            .battery
            .as_ref()
            .map(|battery| battery.last_full_charge_capacity)
    })
}

fn cycle_count(power: &Option<PowerInfo>) -> Option<u32> {
    power
        .as_ref()
        .and_then(|power| power.battery.as_ref().map(|battery| battery.cycle_count))
}

fn is_charging(power: &Option<PowerInfo>) -> bool {
    power
        .as_ref()
        .and_then(|power| power.battery.as_ref().map(|battery| battery.charging))
        .unwrap_or(false)
}

fn is_ac_connected(power: &Option<PowerInfo>) -> bool {
    power
        .as_ref()
        .map(|power| power.ac_present)
        .unwrap_or(false)
}

fn capacity_loss_percentage(power: &Option<PowerInfo>) -> Option<f32> {
    match (design_capacity(power), last_full_charge_capacity(power)) {
        (Some(design), Some(last)) => Some(((design as f32 - last as f32) / design as f32) * 100.0),
        _ => None,
    }
}

fn capacity_loss_per_cycle(power: &Option<PowerInfo>) -> Option<f32> {
    match (capacity_loss_percentage(power), cycle_count(power)) {
        (Some(loss_percentage), Some(cycle_count)) => Some(loss_percentage / (cycle_count as f32)),
        _ => None,
    }
}

fn charging_status(power: &Option<PowerInfo>) -> &'static str {
    match (is_charging(power), is_ac_connected(power)) {
        (true, true) => "Charging",
        (false, true) => "Fully charged",
        (false, false) => "Discharging",
        (true, false) => "Unknown",
    }
}

fn max_charge_limit(charge_limit: &Option<(u8, u8)>) -> Option<u8> {
    charge_limit.as_ref().map(|charge_limit| charge_limit.1)
}

fn is_microphone_enabled(privacy: &Option<(bool, bool)>) -> bool {
    privacy.as_ref().map(|privacy| privacy.0).unwrap_or(false)
}

fn is_camera_enabled(privacy: &Option<(bool, bool)>) -> bool {
    privacy.as_ref().map(|privacy| privacy.1).unwrap_or(false)
}

fn fp_brightness_percentage(
    fp_brightness: &Option<(u8, Option<FpLedBrightnessLevel>)>,
) -> Option<u8> {
    fp_brightness.as_ref().map(|fp_brightness| fp_brightness.0)
}

// fn fp_brightness_level(
//     fp_brightness: &Option<(u8, Option<FpLedBrightnessLevel>)>,
// ) -> Option<FpLedBrightnessLevel> {
//     fp_brightness
//         .as_ref()
//         .and_then(|fp_brightness| fp_brightness.1 )
// }

fn kb_brightness_percentage(kb_brightness: Option<u8>) -> Option<u8> {
    kb_brightness
}

fn smbios_version(smbios: &Option<SmbiosStore>) -> Option<String> {
    smbios.as_ref().and_then(|smbios| {
        smbios.structures().find_map(|result| match result {
            Ok(Structure::Bios(data)) if !data.bios_version.is_empty() => {
                Some(data.bios_version.to_string())
            }
            _ => None,
        })
    })
}

fn smbios_release_date(smbios: &Option<SmbiosStore>) -> Option<String> {
    smbios.as_ref().and_then(|smbios| {
        smbios.structures().find_map(|result| match result {
            Ok(Structure::Bios(data)) if !data.bios_release_date.is_empty() => {
                Some(data.bios_release_date.to_string())
            }
            _ => None,
        })
    })
}

fn smbios_vendor(smbios: &Option<SmbiosStore>) -> Option<String> {
    smbios.as_ref().and_then(|smbios| {
        smbios.structures().find_map(|result| match result {
            Ok(Structure::Bios(data)) if !data.vendor.is_empty() => Some(data.vendor.to_string()),
            _ => None,
        })
    })
}

fn pd_ports_info(pd_ports: Vec<Option<UsbPdPowerInfo>>, platform: Option<Platform>) -> PdPortsInfo {
    let order = match platform {
        Some(Platform::IntelCoreUltra3) => CORE_ULTRA_3_PD_PORT_ORDER,
        _ => DEFAULT_PD_PORT_ORDER,
    };

    let mut info = PdPortsInfo::default();
    for (ec_index, slot) in order.iter().enumerate() {
        let port = pd_ports
            .get(ec_index)
            .and_then(|port| port.as_ref())
            .map(pd_port_info);

        match slot {
            PdPortSlot::RightBack => info.right_back = port,
            PdPortSlot::RightFront => info.right_front = port,
            PdPortSlot::LeftFront => info.left_front = port,
            PdPortSlot::LeftBack => info.left_back = port,
        }
    }

    info
}

fn pd_port_info(pd_port: &UsbPdPowerInfo) -> PdPortInfo {
    let role = match pd_port.role {
        UsbPowerRoles::Disconnected => "Disconnected".to_string(),
        UsbPowerRoles::Source => "Source".to_string(),
        UsbPowerRoles::Sink => "Sink".to_string(),
        UsbPowerRoles::SinkNotCharging => "Sink (Not Charging)".to_string(),
    };
    let dualrole = if pd_port.dualrole {
        "DRP".to_string()
    } else {
        "Charger".to_string()
    };
    let charging_type = match pd_port.charging_type {
        UsbChargingType::None => "None".to_string(),
        UsbChargingType::PD => "PD".to_string(),
        UsbChargingType::TypeC => "Type-C".to_string(),
        UsbChargingType::Proprietary => "Proprietary".to_string(),
        UsbChargingType::Bc12Dcp => "BC1.2 DCP".to_string(),
        UsbChargingType::Bc12Cdp => "BC1.2 CDP".to_string(),
        UsbChargingType::Bc12Sdp => "BC1.2 SDP".to_string(),
        UsbChargingType::Other => "Other".to_string(),
        UsbChargingType::VBus => "VBUS".to_string(),
        UsbChargingType::Unknown => "Unknown".to_string(),
    };
    let max_power = pd_port.max_power / 1000;
    let voltage_now = pd_port.meas.voltage_now as f32 / 1000.0;
    let voltage_max = pd_port.meas.voltage_max as f32 / 1000.0;

    PdPortInfo {
        role,
        is_active_input: matches!(pd_port.role, UsbPowerRoles::Sink),
        dualrole,
        charging_type,
        max_power,
        voltage_now,
        voltage_max,
        current_limit: pd_port.meas.current_lim,
        current_max: pd_port.meas.current_max,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use framework_lib::power::BatteryInformation;
    use framework_lib::power::UsbChargeMeasures;

    fn charging_power() -> Option<PowerInfo> {
        Some(PowerInfo {
            ac_present: true,
            battery: Some(BatteryInformation {
                present_voltage: 12_000,
                present_rate: 1_000,
                remaining_capacity: 2_000,
                battery_count: 1,
                current_battery_index: 0,
                design_capacity: 5_000,
                design_voltage: 12_000,
                last_full_charge_capacity: 5_000,
                cycle_count: 0,
                charge_percentage: 40,
                manufacturer: String::new(),
                model_number: String::new(),
                serial_number: String::new(),
                battery_type: String::new(),
                discharging: false,
                charging: true,
                level_critical: false,
            }),
        })
    }

    #[test]
    fn battery_eta_weights_mixed_intervals_and_ignores_older_samples() {
        let power = charging_power();
        let charge_limit = Some((0, 80));
        let short = Duration::from_secs(20);
        let long = Duration::from_secs(50);
        let mut currents = VecDeque::from([(1_000, long)]);

        assert_eq!(
            battery_eta(&currents, &power, &charge_limit),
            Some(Duration::from_secs(7200))
        );
        currents.push_back((4_000, short));
        assert_eq!(
            battery_eta(&currents, &power, &charge_limit),
            Some(Duration::from_secs(3600))
        );
        currents.push_back((1_000, long));
        assert_eq!(
            battery_eta(&currents, &power, &charge_limit),
            Some(Duration::from_secs(4800))
        );
        assert_eq!(currents, [(1_000, long), (4_000, short), (1_000, long)]);
    }

    #[test]
    fn battery_eta_uses_latest_direction_and_requires_valid_telemetry() {
        let mut power = charging_power();
        let interval = Duration::from_secs(1);
        let currents = VecDeque::from([(1_000, interval)]);

        assert_eq!(battery_power_watts(&power), Some(12.0));
        assert_eq!(
            battery_eta(&currents, &power, &None),
            Some(Duration::from_secs(10_800))
        );
        let battery = power.as_mut().unwrap().battery.as_mut().unwrap();
        battery.charging = false;
        battery.discharging = true;
        battery.present_rate = 2_000;
        let currents = VecDeque::from([(2_000, interval)]);
        assert_eq!(battery_power_watts(&power), Some(-24.0));
        assert_eq!(
            battery_eta(&currents, &power, &None),
            Some(Duration::from_secs(3600))
        );
        assert_eq!(battery_eta(&VecDeque::new(), &power, &None), None);
        assert_eq!(
            battery_eta(&VecDeque::from([(0, interval)]), &power, &None),
            None
        );
        assert_eq!(battery_eta(&currents, &None, &None), None);

        let battery = power.as_mut().unwrap().battery.as_mut().unwrap();
        battery.discharging = false;
        battery.present_rate = 0;
        assert_eq!(battery_eta(&VecDeque::new(), &power, &None), None);
    }

    /// Builds one `UsbPdPowerInfo` per EC port index, each tagged by its
    /// `max_power` so a slot can be identified in the mapped `PdPortsInfo`.
    fn pd_ports() -> Vec<Option<UsbPdPowerInfo>> {
        (0..4)
            .map(|index| {
                Some(UsbPdPowerInfo {
                    role: UsbPowerRoles::Disconnected,
                    charging_type: UsbChargingType::None,
                    dualrole: false,
                    meas: UsbChargeMeasures {
                        voltage_max: 0,
                        voltage_now: 0,
                        current_max: 0,
                        current_lim: 0,
                    },
                    max_power: index * 1000,
                })
            })
            .collect()
    }

    fn slot_power(pd_port: &Option<PdPortInfo>) -> u32 {
        pd_port.as_ref().expect("port is mapped").max_power
    }

    #[test]
    fn pd_ports_info_maps_ec_index_to_physical_slot() {
        let info = pd_ports_info(pd_ports(), None);

        assert_eq!(slot_power(&info.right_back), 0);
        assert_eq!(slot_power(&info.right_front), 1);
        assert_eq!(slot_power(&info.left_front), 2);
        assert_eq!(slot_power(&info.left_back), 3);
    }

    #[test]
    fn pd_ports_info_marks_only_the_selected_sink_as_active_input() {
        let mut ports = pd_ports();
        ports[0].as_mut().unwrap().role = UsbPowerRoles::Source;
        ports[2].as_mut().unwrap().role = UsbPowerRoles::SinkNotCharging;
        ports[3].as_mut().unwrap().role = UsbPowerRoles::Sink;

        let info = pd_ports_info(ports, None);

        assert!(info.left_back.unwrap().is_active_input);
        assert!(!info.left_front.unwrap().is_active_input);
        assert!(!info.right_back.unwrap().is_active_input);
        assert!(!info.right_front.unwrap().is_active_input);
    }

    #[test]
    fn pd_ports_info_swaps_front_and_back_on_core_ultra_3() {
        let info = pd_ports_info(pd_ports(), Some(Platform::IntelCoreUltra3));

        assert_eq!(slot_power(&info.right_front), 0);
        assert_eq!(slot_power(&info.right_back), 1);
        assert_eq!(slot_power(&info.left_back), 2);
        assert_eq!(slot_power(&info.left_front), 3);
    }
}
