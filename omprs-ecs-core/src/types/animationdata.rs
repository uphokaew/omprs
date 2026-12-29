//! Character animation playback parameters.
//!
//! Defines the C-ABI struct holding animation library/name and playback flags
//! (speed, looping, axis locking, freeze, and duration).
/// Animation playback descriptor passed to and returned by open.mp.
#[derive(Clone, Debug, Default)]
pub struct AnimationData {
    /// Playback speed multiplier (typically `4.0` or `4.1`).
    pub delta: f32,
    /// Whether the animation loops continuously (`true`) or plays once (`false`).
    pub looping: bool,
    /// Locks the entity's X position during playback when `true`.
    pub lock_x: bool,
    /// Locks the entity's Y position during playback when `true`.
    pub lock_y: bool,
    /// Holds the final frame when finished instead of resetting to idle.
    pub freeze: bool,
    /// Playback duration in milliseconds (`0` plays indefinitely or until completion).
    pub time: i32,
    /// San Andreas animation library name (e.g. `"PED"`, `"ON_LOOKERS"`).
    lib: String,
    /// Animation name within the library (e.g. `"WALK_drunk"`, `"wave_loop"`).
    name: String,
}

impl AnimationData {
    #[must_use]
    pub fn new(
        delta: f32,
        looping: bool,
        lock_x: bool,
        lock_y: bool,
        freeze: bool,
        time: i32,
        lib: &str,
        name: &str,
    ) -> Self {
        AnimationData {
            delta,
            looping,
            lock_x,
            lock_y,
            freeze,
            time,
            lib: lib.into(),
            name: name.into(),
        }
    }

    #[must_use]
    pub fn get_name(&self) -> String {
        self.name.clone()
    }

    #[must_use]
    pub fn get_animation_library(&self) -> String {
        self.lib.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::AnimationData;

    #[test]
    fn animation_data_getters_and_default() {
        let anim = AnimationData::new(4.1, true, false, false, true, 500, "PED", "WALK_drunk");
        assert_eq!(anim.get_animation_library(), "PED");
        assert_eq!(anim.get_name(), "WALK_drunk");
        assert!(anim.looping);
        assert!(anim.freeze);
        assert_eq!(anim.time, 500);

        let def = AnimationData::default();
        assert_eq!(def.get_animation_library(), "");
        assert_eq!(def.get_name(), "");
    }
}
