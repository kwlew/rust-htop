use nvml_wrapper::{Nvml, enum_wrappers::device::TemperatureSensor, error::NvmlError};

#[derive(Debug)]
pub struct GpuInfo {
    nvml: Nvml,
    index: u32,

    name: String,
    usage: Option<u32>,
    temperature: Option<u32>,
    power_usage: Option<f64>,

    total_memory: Option<u64>,
    used_memory: Option<u64>,
}

impl GpuInfo {
    pub fn new(index: u32) -> Result<Self, NvmlError> {
        let nvml = Nvml::init()?;
        let name = nvml.device_by_index(index)?.name()?;

        let mut gpu = Self {
            nvml,
            index,
            name,
            usage: None,
            temperature: None,
            power_usage: None,
            total_memory: None,
            used_memory: None,
        };

        gpu.update()?;

        Ok(gpu)
    }

    pub fn update(&mut self) -> Result<(), NvmlError> {
        let gpu = self.nvml.device_by_index(self.index)?;

        self.usage = gpu.utilization_rates().ok().map(|usage| usage.gpu);

        self.temperature = gpu.temperature(TemperatureSensor::Gpu).ok();

        self.power_usage = gpu.power_usage().ok().map(|power| power as f64 / 1000.0);

        let memory = gpu.memory_info().ok();

        self.total_memory = memory.as_ref().map(|m| m.total);
        self.used_memory = memory.as_ref().map(|m| m.used);

        Ok(())
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn usage(&self) -> Option<u32> {
        self.usage
    }

    pub fn temperature(&self) -> Option<u32> {
        self.temperature
    }

    pub fn power_usage(&self) -> Option<f64> {
        self.power_usage
    }
}
