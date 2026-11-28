//! Unprivileged hardware identity for About, separate from renderer selection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HardwareInfo {
    pub cpu: Option<String>,
    pub cpu_speed: Option<String>,
    pub gpu: Option<String>,
}

impl HardwareInfo {
    pub fn probe() -> Self {
        #[cfg(target_os = "linux")]
        {
            let cpu = read("/sys/firmware/devicetree/base/cpus/cpu@0/compatible")
                .as_deref()
                .and_then(cpu_compatible)
                .or_else(|| read("/proc/cpuinfo").as_deref().and_then(cpu_model));
            let frequency = "/sys/devices/system/cpu/cpu0/cpufreq/";
            let speed = [("cpuinfo_max_freq", "max"), ("scaling_cur_freq", "current")]
                .into_iter()
                .find_map(|(name, kind)| {
                    read(&format!("{frequency}{name}"))
                        .as_deref()
                        .and_then(|value| speed_label(value, 1000, kind))
                });
            let gpu = read("/sys/firmware/devicetree/base/soc/gpu@1c40000/compatible")
                .as_deref()
                .and_then(gpu_compatible);
            Self {
                cpu,
                cpu_speed: speed,
                gpu,
            }
        }
        #[cfg(target_os = "macos")]
        {
            let sysctl = |key| super::command::run("/usr/sbin/sysctl", &["-n", key]).ok();
            let cpu = sysctl("machdep.cpu.brand_string")
                .as_deref()
                .and_then(identity);
            let speed = sysctl("hw.cpufrequency_max")
                .as_deref()
                .and_then(|value| speed_label(value, 1_000_000, "max"))
                .or_else(|| {
                    sysctl("hw.cpufrequency")
                        .as_deref()
                        .and_then(|value| speed_label(value, 1_000_000, "nominal"))
                });
            let gpu = super::command::run_bounded(
                "/usr/sbin/system_profiler",
                &["-detailLevel", "mini", "-json", "SPDisplaysDataType"],
                65_536,
            )
            .ok()
            .as_deref()
            .and_then(mac_gpu);
            Self {
                cpu,
                cpu_speed: speed,
                gpu,
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Self::default()
    }
}

#[cfg(target_os = "linux")]
fn read(path: &str) -> Option<String> {
    use std::io::Read;
    let file = std::fs::File::open(path).ok()?;
    let mut value = Vec::new();
    let _read = file.take(65_536).read_to_end(&mut value).ok()?;
    String::from_utf8(value).ok()
}

#[cfg(any(target_os = "linux", test))]
fn cpu_model(value: &str) -> Option<String> {
    value
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find_map(|(key, model)| {
            matches!(key.trim(), "model name" | "Processor" | "cpu")
                .then(|| identity(model))
                .flatten()
        })
}

#[cfg(any(target_os = "linux", test))]
fn cpu_compatible(value: &str) -> Option<String> {
    match value.split('\0').next()? {
        "arm,cortex-a8" => Some("ARM Cortex-A8".into()),
        _ => None,
    }
}

#[cfg(any(target_os = "linux", test))]
fn gpu_compatible(value: &str) -> Option<String> {
    value
        .split('\0')
        .any(|name| name == "arm,mali-400")
        .then(|| "Arm Mali-400".into())
}

#[cfg(any(target_os = "macos", test))]
fn mac_gpu(output: &str) -> Option<String> {
    let obj: serde_json::Value = serde_json::from_str(output).ok()?;
    obj.get("SPDisplaysDataType")?
        .as_array()?
        .iter()
        .filter(|gpu| {
            gpu.get("sppci_device_type")
                .and_then(serde_json::Value::as_str)
                == Some("spdisplays_gpu")
        })
        .find_map(|gpu| identity(gpu.get("sppci_model")?.as_str()?))
}

pub fn identity(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty() && !trimmed.chars().any(char::is_control))
        .then(|| trimmed.chars().take(120).collect())
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
fn speed_label(value: &str, units_per_mhz: u64, kind: &str) -> Option<String> {
    let mhz = value
        .trim()
        .parse::<u64>()
        .ok()?
        .checked_div(units_per_mhz)?;
    (mhz > 0).then(|| format!("{mhz} MHz ({kind})"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identities_and_speed_require_matching_hardware_data() {
        assert_eq!(
            cpu_compatible("arm,cortex-a8\0").as_deref(),
            Some("ARM Cortex-A8")
        );
        assert_eq!(
            cpu_model("processor : 0\nmodel name : Sample CPU").as_deref(),
            Some("Sample CPU")
        );
        assert_eq!(
            cpu_model("processor: 0\nBogoMIPS: 959.23\nHardware: board"),
            None
        );
        assert_eq!(
            gpu_compatible("allwinner,sun7i-a20-mali\0arm,mali-400\0").as_deref(),
            Some("Arm Mali-400")
        );
        assert_eq!(gpu_compatible("allwinner,sun4i-a10-display-engine\0"), None);
        assert_eq!(
            speed_label("1008000\n", 1000, "max").as_deref(),
            Some("1008 MHz (max)")
        );
        assert_eq!(
            speed_label("408000", 1000, "current").as_deref(),
            Some("408 MHz (current)")
        );
        assert_eq!(speed_label("0", 1000, "current"), None);
        assert_eq!(mac_gpu(r#"{"SPDisplaysDataType":[{"sppci_device_type":"spdisplays_gpu","sppci_model":"Example GPU"}]}"#).as_deref(), Some("Example GPU"));
    }
}
