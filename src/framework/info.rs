use dmidecode::Structure;
use framework_lib::chromium_ec::commands::FpLedBrightnessLevel;
use framework_lib::power::PowerInfo;
use framework_lib::power::UsbChargingType;
use framework_lib::power::UsbPdPowerInfo;
use framework_lib::power::UsbPowerRoles;
use framework_lib::smbios::Platform;
use framework_lib::smbios::SmbiosStore;

#[derive(Debug, Clone)]
pub struct TempSensorInfo {
    pub name: String,
    /// Temperature in Celsius, None if sensor is not present/error/not powered/not calibrated
    pub temp_celsius: Option<i16>,
    /// Raw value from EC memory
    pub raw_value: u8,
}

impl TempSensorInfo {
    fn new(name: &str, raw_value: u8) -> Self {
        let temp_celsius = match raw_value {
            0xFF => None, // Not present
            0xFE => None, // Error
            0xFD => None, // Not powered
            0xFC => None, // Not calibrated
            t => Some(t as i16 - 73),
        };
        Self {
            name: name.to_string(),
            temp_celsius,
            raw_value,
        }
    }
}

#[derive(Default)]
pub struct FrameworkInfo {
    pub charge_percentage: Option<u32>,
    pub charger_voltage: Option<u32>,
    pub charger_current: Option<u32>,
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
    pub fan_rpm: Option<Vec<u16>>,
    pub platform: Option<Platform>,
    pub temp_sensors: Vec<TempSensorInfo>,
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
        fan_rpm: Option<Vec<u16>>,
        platform: Option<Platform>,
        temps: Option<Vec<u8>>,
    ) -> Self {
        Self {
            charge_percentage: charge_percentage(power),
            charger_voltage: charger_voltage(power),
            charger_current: charger_current(power),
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
            fan_rpm,
            platform,
            temp_sensors: temp_sensors_info(temps.as_deref(), platform),
        }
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

pub fn temp_sensors_info(
    temps: Option<&[u8]>,
    platform: Option<Platform>,
) -> Vec<TempSensorInfo> {
    let Some(temps) = temps else {
        return Vec::new();
    };

    let mut sensors = Vec::new();

    match platform {
        Some(Platform::IntelGen11) | Some(Platform::IntelGen12) | Some(Platform::IntelGen13) => {
            if let Some(&t) = temps.first() {
                sensors.push(TempSensorInfo::new("F75303_Local", t));
            }
            if let Some(&t) = temps.get(1) {
                sensors.push(TempSensorInfo::new("F75303_CPU", t));
            }
            if let Some(&t) = temps.get(2) {
                sensors.push(TempSensorInfo::new("F75303_DDR", t));
            }
            if let Some(&t) = temps.get(3) {
                sensors.push(TempSensorInfo::new("Battery", t));
            }
            if let Some(&t) = temps.get(4) {
                sensors.push(TempSensorInfo::new("PECI", t));
            }
            if matches!(
                platform,
                Some(Platform::IntelGen12) | Some(Platform::IntelGen13)
            ) {
                if let Some(&t) = temps.get(5) {
                    sensors.push(TempSensorInfo::new("F57397_VCCGT", t));
                }
            }
        }

        Some(Platform::IntelCoreUltra1) => {
            if let Some(&t) = temps.first() {
                sensors.push(TempSensorInfo::new("F75303_Local", t));
            }
            if let Some(&t) = temps.get(1) {
                sensors.push(TempSensorInfo::new("F75303_CPU", t));
            }
            if let Some(&t) = temps.get(2) {
                sensors.push(TempSensorInfo::new("Battery", t));
            }
            if let Some(&t) = temps.get(3) {
                sensors.push(TempSensorInfo::new("F75303_DDR", t));
            }
            if let Some(&t) = temps.get(4) {
                sensors.push(TempSensorInfo::new("PECI", t));
            }
        }

        Some(Platform::Framework12IntelGen13) => {
            if let Some(&t) = temps.first() {
                sensors.push(TempSensorInfo::new("F75303_CPU", t));
            }
            if let Some(&t) = temps.get(1) {
                sensors.push(TempSensorInfo::new("F75303_Skin", t));
            }
            if let Some(&t) = temps.get(2) {
                sensors.push(TempSensorInfo::new("F75303_Local", t));
            }
            if let Some(&t) = temps.get(3) {
                sensors.push(TempSensorInfo::new("Battery", t));
            }
            if let Some(&t) = temps.get(4) {
                sensors.push(TempSensorInfo::new("PECI", t));
            }
            if let Some(&t) = temps.get(5) {
                sensors.push(TempSensorInfo::new("Charger IC", t));
            }
        }

        Some(
            Platform::Framework13Amd7080
            | Platform::Framework13AmdAi300
            | Platform::Framework16Amd7080,
        ) => {
            if let Some(&t) = temps.first() {
                sensors.push(TempSensorInfo::new("F75303_Local", t));
            }
            if let Some(&t) = temps.get(1) {
                sensors.push(TempSensorInfo::new("F75303_CPU", t));
            }
            if let Some(&t) = temps.get(2) {
                sensors.push(TempSensorInfo::new("F75303_DDR", t));
            }
            if let Some(&t) = temps.get(3) {
                sensors.push(TempSensorInfo::new("APU", t));
            }
            if matches!(platform, Some(Platform::Framework16Amd7080)) {
                if let Some(&t) = temps.get(4) {
                    sensors.push(TempSensorInfo::new("dGPU VR", t));
                }
                if let Some(&t) = temps.get(5) {
                    sensors.push(TempSensorInfo::new("dGPU VRAM", t));
                }
                if let Some(&t) = temps.get(6) {
                    sensors.push(TempSensorInfo::new("dGPU AMB", t));
                }
                if let Some(&t) = temps.get(7) {
                    sensors.push(TempSensorInfo::new("dGPU temp", t));
                }
            }
        }

        Some(Platform::FrameworkDesktopAmdAiMax300) => {
            if let Some(&t) = temps.first() {
                sensors.push(TempSensorInfo::new("F75303_APU", t));
            }
            if let Some(&t) = temps.get(1) {
                sensors.push(TempSensorInfo::new("F75303_DDR", t));
            }
            if let Some(&t) = temps.get(2) {
                sensors.push(TempSensorInfo::new("F75303_AMB", t));
            }
            if let Some(&t) = temps.get(3) {
                sensors.push(TempSensorInfo::new("APU", t));
            }
        }

        _ => {
            for (i, &t) in temps.iter().enumerate().take(8) {
                sensors.push(TempSensorInfo::new(&format!("Temp {}", i), t));
            }
        }
    }

    sensors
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
    use framework_lib::power::UsbChargeMeasures;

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
    fn pd_ports_info_swaps_front_and_back_on_core_ultra_3() {
        let info = pd_ports_info(pd_ports(), Some(Platform::IntelCoreUltra3));

        assert_eq!(slot_power(&info.right_front), 0);
        assert_eq!(slot_power(&info.right_back), 1);
        assert_eq!(slot_power(&info.left_back), 2);
        assert_eq!(slot_power(&info.left_front), 3);
    }
}
