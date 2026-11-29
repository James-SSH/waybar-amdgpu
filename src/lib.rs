use crate::amd_ffi::OwnedAmdSmiProcessorHandle;
use crate::gpu_stats::AmdGPUStats;
use amdsmi::AmdsmiResult;
use std::ops::Deref;
use std::time::Duration;
use waybar_cffi::gtk::prelude::{ContainerExt, LabelExt};
use waybar_cffi::{InitInfo, waybar_module};
use waybar_cffi::{Module, gtk};

mod amd_ffi;
mod gpu_stats;

#[allow(non_upper_case_globals)]
const KiB: usize = 0x400;
#[allow(non_upper_case_globals)]
const MiB: usize = KiB * 0x400;
#[allow(non_upper_case_globals)]
const GiB: usize = MiB * 0x400;
#[allow(non_upper_case_globals)]
const TiB: usize = GiB * 0x400;

pub struct WaybarGpuModule;

struct AmdGpu {
    handle: OwnedAmdSmiProcessorHandle,
    pub stats: AmdGPUStats,
}

impl AmdGpu {
    pub fn update_sensors(&mut self) -> AmdsmiResult<()> {
        self.stats.update_all_sensors(*self.handle)
    }
}

impl Module for WaybarGpuModule {
    type Config = Config;

    fn init(info: &InitInfo, config: Self::Config) -> Self {
        #[cfg(debug_assertions)]
        eprintln!("\n\n\n{:?}\n\n\n\n", config);

        let gpu_idx = config.gpu_idx.unwrap_or(0);

        let gpu_handle = match unsafe { OwnedAmdSmiProcessorHandle::new(gpu_idx) } {
            Ok(Some(handle)) => handle,
            Ok(None) => {
                eprintln!("[ERR]: GPU at index '{}' not found", gpu_idx);
                return Self;
            }
            Err(err) => {
                eprintln!("[ERR]: Error initialising AMDSMI: {err}");
                return Self;
            }
        };

        let gpu_stats = match AmdGPUStats::try_from(gpu_handle.deref()) {
            Ok(stat) => stat,
            Err(err) => {
                eprintln!("[ERR]: Error initialising GPU Sensors: {err}");
                drop(gpu_handle);
                return Self;
            }
        };

        let mut amdgpu = AmdGpu {
            handle: gpu_handle,
            stats: gpu_stats,
        };

        let cont = info.get_root_widget();
        let label = gtk::Label::builder()
            .name("gpu")
            .label(
                amdgpu.stats.build_label_string(
                    &config
                        .format
                        .clone()
                        .unwrap_or("{gpu_usage_percent}%".to_string()),
                ),
            )
            .build();
        cont.add(&label);

        let label_clone = label.clone();
        let format_string = config.format.unwrap_or("{gpu_usage_percent}%".to_string());

        gtk::glib::timeout_add_local(
            Duration::from_millis((config.interval.unwrap_or(1f32) * 1000f32) as u64),
            move || {
                match amdgpu.update_sensors() {
                    Ok(_) => {}
                    Err(err) => {
                        eprintln!("[ERR]: Error updating GPU sensors: {err}");
                    }
                }
                let output = amdgpu.stats.build_label_string(&format_string);
                label_clone.set_label(&output);
                gtk::glib::ControlFlow::Continue
            },
        );

        Self
    }
}

waybar_module!(WaybarGpuModule);

/// Format Args:
///     <br>&emsp;{gpu_usage_percent}
///     <br>&emsp;{gpu_mem_total}
///     <br>&emsp;{gpu_mem_used}
///     <br>&emsp;{gpu_mem_used_percent}
///     <br>&emsp;{gpu_mem_free}
///     <br>&emsp;{gpu_usage}
///     <br>&emsp;{gpu_temp}
#[derive(serde::Deserialize, Debug)]
pub struct Config {
    format: Option<String>,
    gpu_idx: Option<usize>,
    interval: Option<f32>,
}
