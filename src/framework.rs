use std::sync::Arc;

use color_eyre::eyre::Report;
use framework_lib::chromium_ec::CrosEc;
use framework_lib::chromium_ec::EcError;
use framework_lib::smbios;

use crate::framework::fingerprint::led_brightness_percentage_to_level;
use crate::framework::fingerprint::Fingerprint;
use crate::framework::fingerprint::FpLedBrightnessCapability;
use crate::framework::info::FrameworkInfo;

pub mod fingerprint;
pub mod info;

pub struct Framework {
    ec: CrosEc,
    fingerprint: Arc<Fingerprint>,
}

#[derive(Debug)]
pub struct EcErrorWrapper(pub EcError);

impl std::fmt::Display for EcErrorWrapper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl std::error::Error for EcErrorWrapper {}

impl Framework {
    pub fn new(ec: CrosEc, fingerprint: Arc<Fingerprint>) -> Self {
        Framework { ec, fingerprint }
    }

    pub fn set_max_charge_limit(&self, value: u8) -> color_eyre::Result<()> {
        self.ec
            .set_charge_limit(0, value)
            .map_err(|error| Report::from(EcErrorWrapper(error)))
    }

    pub fn set_fp_brightness(&self, percentage: u8) -> color_eyre::Result<()> {
        let result = match self.fingerprint.led_brightness_capability {
            FpLedBrightnessCapability::Level => {
                let level = led_brightness_percentage_to_level(percentage);

                self.ec.set_fp_led_level(level)
            }
            FpLedBrightnessCapability::Percentage => self.ec.set_fp_led_percentage(percentage),
        };

        result.map_err(|error| Report::from(EcErrorWrapper(error)))
    }

    // NOTE: the underlying ec API is weird
    pub fn set_kb_brightness(&self, percentage: u8) {
        self.ec.set_keyboard_backlight(percentage);
    }

    pub fn get_info(&mut self) -> FrameworkInfo {
        let power = framework_lib::power::power_info(&self.ec);
        let charge_limit = self.ec.get_charge_limit().ok();
        let privacy = self.ec.get_privacy_info().ok();
        let fp_brightness = self.ec.get_fp_led_level().ok();
        let kb_brightness = self.ec.get_keyboard_backlight().ok();
        let smbios = smbios::get_smbios();
        let pd_ports = framework_lib::power::get_pd_info(&self.ec, 4)
            .into_iter()
            .map(Result::ok)
            .collect();
        let thermal = framework_lib::power::get_thermal(&self.ec).ok();
        let platform = smbios::get_platform();

        FrameworkInfo::new(
            &power,
            &charge_limit,
            &privacy,
            &fp_brightness,
            kb_brightness,
            &smbios,
            pd_ports,
            platform,
            thermal,
        )
    }
}
