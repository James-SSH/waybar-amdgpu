use crate::{GiB, KiB, MiB, TiB};
use amdsmi::AmdsmiTemperatureMetricT::AmdsmiTempCurrent;
use amdsmi::AmdsmiTemperatureTypeT::AmdsmiTemperatureTypeHotspot;
use amdsmi::{
    AmdsmiBoardInfoT, AmdsmiMemoryTypeT, AmdsmiProcessorHandle, AmdsmiResult, AmdsmiStatusT,
    amdsmi_get_gpu_activity, amdsmi_get_gpu_board_info, amdsmi_get_gpu_memory_total,
    amdsmi_get_gpu_memory_usage, amdsmi_get_temp_metric,
};

pub struct AmdGPUStats {
    pub gpu_usage: u32,
    pub mem_used: usize,
    pub mem_used_percent: f32,
    pub mem_total: usize,
    pub mem_free: usize,
    pub gpu_temp: i64,
}

pub enum Stat {
    Usage,
    MemUsed,
    MemTotal,
    MemFree,
    Temp,
}

impl AmdGPUStats {
    pub fn update_gpu_usage(&mut self, gpu_handle: AmdsmiProcessorHandle) -> AmdsmiResult<()> {
        self.gpu_usage = amdsmi_get_gpu_activity(gpu_handle)?.gfx_activity;

        Ok(())
    }

    pub fn get_gpu_info(
        &self,
        gpu_handle: AmdsmiProcessorHandle,
    ) -> AmdsmiResult<AmdsmiBoardInfoT> {
        amdsmi_get_gpu_board_info(gpu_handle)
    }

    pub fn update_gpu_mem_info(&mut self, gpu_handle: AmdsmiProcessorHandle) -> AmdsmiResult<()> {
        let (mem_total, mem_used) = (
            amdsmi_get_gpu_memory_total(gpu_handle, AmdsmiMemoryTypeT::AmdsmiMemTypeVram)?,
            amdsmi_get_gpu_memory_usage(gpu_handle, AmdsmiMemoryTypeT::AmdsmiMemTypeVram)?,
        );

        self.mem_used = mem_used as usize;
        self.mem_total = mem_total as usize;

        self.mem_used_percent = ((mem_used as f32 / mem_total as f32) * 100f32).round() / 100f32;
        self.mem_free = (mem_total - mem_used) as usize;

        Ok(())
    }

    pub fn update_gpu_temp_info(&mut self, gpu_handle: AmdsmiProcessorHandle) -> AmdsmiResult<()> {
        self.gpu_temp =
            amdsmi_get_temp_metric(gpu_handle, AmdsmiTemperatureTypeHotspot, AmdsmiTempCurrent)?;

        Ok(())
    }

    pub fn update_all_sensors(&mut self, gpu_handle: AmdsmiProcessorHandle) -> AmdsmiResult<()> {
        self.update_gpu_mem_info(gpu_handle)?;
        self.update_gpu_usage(gpu_handle)?;
        self.update_gpu_temp_info(gpu_handle)
    }

    // TODO: Reduce reallocations
    pub fn build_label_string(&self, format_string: &str) -> String {
        format_string
            .replace("{gpu_usage_percent}", self.gpu_usage.to_string().as_ref())
            .replace(
                "{gpu_mem_total}",
                format_iec(self.mem_total as f64).as_str(),
            )
            .replace("{gpu_mem_used}", format_iec(self.mem_used as f64).as_str())
            .replace(
                "{gpu_mem_used_percent}",
                self.mem_used_percent.to_string().as_str(),
            )
            .replace("{gpu_mem_free}", format_iec(self.mem_free as f64).as_str())
            .replace("{gpu_usage}", self.gpu_usage.to_string().as_str())
            .replace("{gpu_temp}", self.gpu_temp.to_string().as_str())
    }
}

impl Default for AmdGPUStats {
    fn default() -> Self {
        Self {
            gpu_usage: 0,
            mem_used: 0,
            mem_used_percent: 0.0,
            mem_total: 0,
            mem_free: 0,
            gpu_temp: 0,
        }
    }
}

impl TryFrom<&AmdsmiProcessorHandle> for AmdGPUStats {
    type Error = AmdsmiStatusT;

    fn try_from(value: &AmdsmiProcessorHandle) -> Result<Self, Self::Error> {
        let mut stat = Self::default();

        stat.update_all_sensors(*value)?;

        Ok(stat)
    }
}

fn format_iec(value: f64) -> String {
    if value < KiB as f64 {
        format!("{value}B")
    } else if value < MiB as f64 {
        format!("{:.2}KiB", value / KiB as f64)
    } else if value < GiB as f64 {
        format!("{:.2}MiB", value / MiB as f64)
    } else if value < TiB as f64 {
        format!("{:.2}GiB", value / GiB as f64)
    } else {
        format!("{:.2}TiB", value / TiB as f64)
    }
}
