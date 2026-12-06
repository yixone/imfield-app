use std::{
    sync::Mutex,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::FlakeId;

/// The starting epoch for generating timestamps (`Jan 1, 2026`)
pub const DEFAULT_EPOCH: u64 = 1767225600000;

/// Bit shift for the `timestamp` part of the ID
const TIMESTAMP_SHIFT: usize = 22;

/// Sequence bit mask
const SEQUENCE_MASK: u32 = u32::MAX >> 10;

/// Generator for [`FlakeId`]
pub struct FlakeGenerator {
    /// The base epoch from which the generator begins generation
    base_epoch: SystemTime,

    /// State of the generator
    state: Mutex<Generator>,
}

/// Internal state of the ID generator
struct Generator {
    /// Generator sequence value
    ///
    /// Resets every millisecond
    seq: u32,

    /// Time of last ID generation
    last_time: i64,
}

impl FlakeGenerator {
    /// Creates a new [`FlakeGenerator`] with the [`DEFAULT_EPOCH`]
    pub fn new() -> Self {
        FlakeGenerator::new_with_epoch(UNIX_EPOCH + Duration::from_millis(DEFAULT_EPOCH))
    }

    /// Creates a new [`FlakeGenerator`] with the specified base epoch
    pub fn new_with_epoch(epoch: SystemTime) -> Self {
        let last_time = get_time_ms(epoch);
        FlakeGenerator {
            base_epoch: epoch,
            state: Mutex::new(Generator { seq: 0, last_time }),
        }
    }

    /// Generates the next [`FlakeId`] using this generator and the time the method was called
    pub fn get_id(&self) -> FlakeId {
        // Acquires a lock on the generator state
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());

        // Gets the current time (minus base_epoch)
        let mut now = get_time_ms(self.base_epoch);

        // If the last generation occurred within the same millisecond, continues the sequence counter
        if now == state.last_time {
            // Increments the sequence and applies a mask
            state.seq = (state.seq + 1) & SEQUENCE_MASK;

            // If the sequence hits the limit for a given millisecond, waits for the next millisecond
            if state.seq == 0 {
                now = til_next_ms(self.base_epoch, state.last_time);
                state.last_time = now;
            }
        } else {
            // If the last generation did not occur in the current millisecond, resets the sequence counter
            state.last_time = now;
            state.seq = 0;
        }

        // Casts all ID segments to i64
        let time = state.last_time;
        let sequence = state.seq as i64;

        // Assembles the ID from segments and excludes the sign bit using the `i64::MAX` mask
        let int_id = (time << TIMESTAMP_SHIFT) | sequence;
        FlakeId(int_id & i64::MAX)
    }

    /// Generates the next [`FlakeId`] and returns it as the generic type
    pub fn get_id_as<T>(&self) -> T
    where
        T: From<FlakeId>,
    {
        self.get_id().into()
    }
}

impl Default for FlakeGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// Get the time elapsed since `base_epoch` in milliseconds
fn get_time_ms(epoch: SystemTime) -> i64 {
    SystemTime::now()
        .duration_since(epoch)
        .expect("System clock before generator base_epoch")
        .as_millis() as i64
}

/// Waiting for the next millisecond
fn til_next_ms(epoch: SystemTime, last_time: i64) -> i64 {
    loop {
        let ts = get_time_ms(epoch);
        if ts > last_time {
            return ts;
        }
        std::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn generate_different_snowflake_id() {
        let generator = FlakeGenerator::default();

        let id = generator.get_id();
        let id2 = generator.get_id();

        assert_ne!(id, id2);
    }
}
