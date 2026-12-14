//! CPU-side planning for a single D3D12 direct queue running tile_max.hlsl.
//! No adapter or driver calls. Inputs must come from the selected device.
#![forbid(unsafe_code)]

pub const THREADS: u32 = 128;
pub const MAX_SAMPLES: u32 = 65535 * THREADS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Shared,
    Wave,
}

#[derive(Clone, Copy, Debug)]
pub struct Caps {
    /// Confirmed shader model 6.0 or newer.
    pub sm6: bool,
    /// D3D12_OPTIONS1.WaveOps. Missing data disables this path.
    pub wave_ops: Option<bool>,
    /// Verify through OPTIONS1, never infer from the RTX model.
    pub wave_lane_range: Option<(u32, u32)>,
}
impl Caps {
    fn choose(self, request_wave: bool) -> Result<Variant, Error> {
        if !self.sm6 {
            return Err(Error::ShaderModel);
        }
        let known = self.wave_lane_range.is_some_and(|(lo, hi)| {
            lo >= 4 && hi <= 128 && lo <= hi && lo.is_power_of_two() && hi.is_power_of_two()
        });
        Ok(if request_wave && self.wave_ops == Some(true) && known {
            Variant::Wave
        } else {
            Variant::Shared
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    ShaderModel,
    DispatchSize,
    Budget,
    Busy,
    DeviceLost,
    Timeline,
    Depth,
    Allocation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buffer {
    Input,
    Output,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    CopyDest,
    NonPixelShaderResource,
    UnorderedAccess,
    CopySource,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Op {
    Upload {
        bytes: u64,
    },
    Transition(Buffer, State, State),
    /// Root constant b0, root SRV t0, root UAV u0. Y and Z are one.
    Dispatch {
        variant: Variant,
        samples: u32,
        groups_x: u32,
    },
    Readback {
        bytes: u64,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    /// Unique slot for allocator, source, destination and readback ownership.
    pub slot: usize,
    /// Signal on the same queue after executing the entire list.
    pub signal: u64,
    pub commands: [Op; 5],
}

/// Free headroom after external usage, safety reserve and existing residency.
/// The caller must not deduct an already accounted allocation twice.
#[derive(Clone, Copy, Debug)]
pub struct Admission {
    pub headroom: u64,
    /// Actual allocation sizes of new local buffers including device alignment.
    pub input: u64,
    pub output: u64,
}

/// A single device generation. One independent buffer set per slot.
/// The owner must discard this timeline after a failed submit or device removal.
pub struct Timeline {
    caps: Caps,
    slots: Vec<Option<(u64, u64)>>,
    last: u64,
    completed: u64,
    reserved: u64,
    lost: bool,
}

impl Timeline {
    pub fn new(caps: Caps, depth: usize) -> Result<Self, Error> {
        if !(1..=4).contains(&depth) {
            return Err(Error::Depth);
        }
        caps.choose(false)?;
        Ok(Self {
            caps,
            slots: vec![None; depth],
            last: 0,
            completed: 0,
            reserved: 0,
            lost: false,
        })
    }

    pub fn reserved_bytes(&self) -> u64 {
        self.reserved
    }

    /// Buffer-only workload in one ExecuteCommandLists submission. From COMMON,
    /// buffers implicitly promote to COPY_DEST and UAV on first use, then decay
    /// after execution. Upload/readback heaps stay in their required states.
    pub fn reserve(
        &mut self,
        samples: u32,
        request_wave: bool,
        alloc: Admission,
    ) -> Result<Plan, Error> {
        if self.lost {
            return Err(Error::DeviceLost);
        }
        if !(1..=MAX_SAMPLES).contains(&samples) {
            return Err(Error::DispatchSize);
        }
        let slot = self
            .slots
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Busy)?;
        let signal = self
            .last
            .checked_add(1)
            .filter(|v| *v != u64::MAX)
            .ok_or(Error::Timeline)?;
        let groups_x = samples.div_ceil(THREADS);
        let upload = u64::from(samples) * 4;
        let download = u64::from(groups_x) * 4;
        if alloc.input < upload || alloc.output < download {
            return Err(Error::Allocation);
        }
        let bytes = alloc.input.checked_add(alloc.output).ok_or(Error::Budget)?;
        let reserved = self
            .reserved
            .checked_add(bytes)
            .filter(|n| *n <= alloc.headroom)
            .ok_or(Error::Budget)?;
        let variant = self.caps.choose(request_wave)?;
        self.slots[slot] = Some((signal, bytes));
        self.reserved = reserved;
        self.last = signal;
        Ok(Plan {
            slot,
            signal,
            commands: [
                Op::Upload { bytes: upload },
                Op::Transition(
                    Buffer::Input,
                    State::CopyDest,
                    State::NonPixelShaderResource,
                ),
                Op::Dispatch {
                    variant,
                    samples,
                    groups_x,
                },
                Op::Transition(Buffer::Output, State::UnorderedAccess, State::CopySource),
                Op::Readback { bytes: download },
            ],
        })
    }

    /// Retire in queue order after GPU completion AND CPU readback consumption.
    /// UINT64_MAX is the device-removed sentinel, never a successful drain.
    pub fn retire(&mut self, completed: u64) -> Result<usize, Error> {
        if completed == u64::MAX {
            self.lost = true;
        }
        if self.lost {
            return Err(Error::DeviceLost);
        }
        if completed < self.completed || completed > self.last {
            return Err(Error::Timeline);
        }
        self.completed = completed;
        let mut count = 0;
        for slot in &mut self.slots {
            if let Some((_, bytes)) = slot.take_if(|(fence, _)| *fence <= completed) {
                self.reserved -= bytes;
                count += 1;
            }
        }
        Ok(count)
    }
}

/// CPU oracle for both shader permutations, including partial tail groups.
pub fn reference(samples: &[u32]) -> Result<Vec<u32>, Error> {
    if samples.is_empty() || samples.len() > MAX_SAMPLES as usize {
        return Err(Error::DispatchSize);
    }
    Ok(samples
        .chunks(THREADS as usize)
        .map(|s| s.iter().copied().max().unwrap_or_default())
        .collect())
}
