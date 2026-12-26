//! Host CPU, RAM, GPU, and network sampling. Headless state uses [`Sampler::Mock`].

use std::time::Instant;

use sysinfo::{CpuRefreshKind, Gpus, MemoryRefreshKind, Networks, RefreshKind, System};

pub const HISTORY_LEN: usize = 16;
pub const SAMPLE_SECS: f64 = 1.0;

#[derive(Clone, Debug)]
pub struct MetricsSample {
    pub cpu: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    pub gpu: Option<f32>,
    pub gpu_name: String,
    pub net_down_bps: f64,
    pub net_up_bps: f64,
    pub cpu_history: [f32; HISTORY_LEN],
    pub ram_history: [f32; HISTORY_LEN],
    pub gpu_history: [f32; HISTORY_LEN],
    pub net_history: [f32; HISTORY_LEN],
}

impl Default for MetricsSample {
    fn default() -> Self {
        Self::mock()
    }
}

impl MetricsSample {
    pub fn mock() -> Self {
        let mut sample = Self {
            cpu: 23.0,
            ram_used: 8_400_000_000,
            ram_total: 16_000_000_000,
            gpu: Some(41.0),
            gpu_name: "Mock GPU".into(),
            net_down_bps: 1_250_000.0,
            net_up_bps: 180_000.0,
            cpu_history: [0.0; HISTORY_LEN],
            ram_history: [0.0; HISTORY_LEN],
            gpu_history: [0.0; HISTORY_LEN],
            net_history: [0.0; HISTORY_LEN],
        };
        for i in 0..HISTORY_LEN {
            let t = i as f32 / HISTORY_LEN as f32;
            sample.cpu_history[i] = 18.0 + (t * 12.0);
            sample.ram_history[i] = 50.0 + t * 4.0;
            sample.gpu_history[i] = 30.0 + t * 16.0;
            sample.net_history[i] = 800_000.0 + t * 400_000.0;
        }
        sample
    }

    pub fn ram_ratio(&self) -> f32 {
        if self.ram_total == 0 {
            0.0
        } else {
            (self.ram_used as f32 / self.ram_total as f32) * 100.0
        }
    }
}

pub enum Sampler {
    Mock { tick: u32 },
    Live(Box<LiveSampler>),
}

impl Sampler {
    pub fn mock() -> Self {
        Self::Mock { tick: 0 }
    }

    pub fn live() -> Self {
        match LiveSampler::try_new() {
            Ok(live) => Self::Live(Box::new(live)),
            Err(_) => Self::Mock { tick: 0 },
        }
    }

    pub fn sample(&mut self, out: &mut MetricsSample, dt_secs: f32) -> bool {
        match self {
            Self::Mock { tick } => {
                *tick = tick.wrapping_add(1);
                let wobble = ((*tick % 7) as f32) - 3.0;
                out.cpu = (23.0 + wobble).clamp(0.0, 100.0);
                out.gpu = Some((41.0 + wobble * 0.5).clamp(0.0, 100.0));
                out.net_down_bps = 1_250_000.0 + f64::from(*tick % 5) * 40_000.0;
                push_histories(out);
                true
            }
            Self::Live(live) => live.sample(out, dt_secs),
        }
    }
}

pub struct LiveSampler {
    system: System,
    networks: Networks,
    gpus: Option<Gpus>,
    last: Instant,
}

impl LiveSampler {
    fn try_new() -> Result<Self, String> {
        let refresh = RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything());
        let mut system = System::new_with_specifics(refresh).map_err(|e| e.to_string())?;
        system.refresh_cpu_all();
        system.refresh_memory();
        let mut networks = Networks::new_with_refreshed_list().map_err(|e| e.to_string())?;
        networks.refresh(true);
        let gpus = Gpus::new_with_refreshed_list().ok();
        Ok(Self {
            system,
            networks,
            gpus,
            last: Instant::now(),
        })
    }

    fn sample(&mut self, out: &mut MetricsSample, dt_secs: f32) -> bool {
        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.networks.refresh(true);
        if let Some(gpus) = self.gpus.as_mut() {
            gpus.refresh(true);
        }

        let elapsed = self.last.elapsed().as_secs_f32().max(dt_secs.max(0.05));
        self.last = Instant::now();

        out.cpu = self.system.global_cpu_usage().clamp(0.0, 100.0);
        out.ram_used = self.system.used_memory();
        out.ram_total = self.system.total_memory().max(1);

        if let Some(gpu) = self.gpus.as_ref().and_then(|gpus| gpus.iter().next()) {
            out.gpu_name = gpu
                .model()
                .or_else(|| gpu.vendor())
                .unwrap_or("GPU")
                .to_string();
            out.gpu = gpu.usage().map(|v| v.clamp(0.0, 100.0));
        } else {
            out.gpu = None;
            out.gpu_name = "No GPU".into();
        }

        let mut down = 0u64;
        let mut up = 0u64;
        for (_name, data) in &self.networks {
            down = down.saturating_add(data.received());
            up = up.saturating_add(data.transmitted());
        }
        out.net_down_bps = down as f64 / f64::from(elapsed);
        out.net_up_bps = up as f64 / f64::from(elapsed);

        push_histories(out);
        true
    }
}

fn push_histories(sample: &mut MetricsSample) {
    let cpu = sample.cpu;
    let ram = sample.ram_ratio();
    let gpu = sample.gpu.unwrap_or(0.0);
    let net = sample.net_down_bps as f32;
    shift_push(&mut sample.cpu_history, cpu);
    shift_push(&mut sample.ram_history, ram);
    shift_push(&mut sample.gpu_history, gpu);
    shift_push(&mut sample.net_history, net);
}

fn shift_push(history: &mut [f32; HISTORY_LEN], value: f32) {
    history.rotate_left(1);
    history[HISTORY_LEN - 1] = value;
}

pub fn format_pct(value: f32) -> String {
    format!("{:.0}%", value.clamp(0.0, 100.0))
}

pub fn format_ram(used: u64, total: u64) -> String {
    format!("{}/{}", format_gb(used), format_gb(total))
}

fn format_gb(bytes: u64) -> String {
    let gb = bytes as f64 / 1_000_000_000.0;
    if gb >= 10.0 {
        format!("{gb:.0}G")
    } else {
        format!("{gb:.1}G")
    }
}

pub fn format_rate(bps: f64) -> String {
    let bits = bps.max(0.0);
    if bits >= 1_000_000.0 {
        format!("{:.1}M", bits / 1_000_000.0)
    } else if bits >= 1_000.0 {
        format!("{:.0}K", bits / 1_000.0)
    } else {
        format!("{:.0}B", bits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_sampler_keeps_seeded_metrics() {
        let mut sampler = Sampler::mock();
        let mut sample = MetricsSample::mock();
        assert!(sampler.sample(&mut sample, 1.0));
        assert!(sample.cpu > 0.0);
        assert!(sample.ram_total > 0);
        assert!(sample.gpu.is_some());
        assert!(sample.net_down_bps > 0.0);
    }
}
