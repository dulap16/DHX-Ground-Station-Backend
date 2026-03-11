/// Marker trait for values that require frequent updates
pub trait UpdateFrequency {
    fn update_interval_ms() -> u64;
}

/// Updates every 1000ms (1 second)
pub trait EverySecond: UpdateFrequency {
    fn update_interval_ms() -> u64 {
        1000
    }
}

/// Updates every 500ms
pub trait Every500Ms: UpdateFrequency {
    fn update_interval_ms() -> u64 {
        500
    }
}

/// Updates every 100ms
pub trait Every100Ms: UpdateFrequency {
    fn update_interval_ms() -> u64 {
        100
    }
}

/// Mark trait for critical values that must not fail
pub trait Critical {
    fn is_critical() -> bool {
        true
    }
}

/// Mark trait for non-critical values
pub trait NonCritical {
    fn is_critical() -> bool {
        false
    }
}

/// Trait for values that can be validated
pub trait Validatable {
    type Error;
    fn validate(&self) -> Result<(), Self::Error>;
}

/// Trait for values that can be cached
pub trait Cacheable {
    fn cache_ttl_ms() -> u64 {
        1000
    }
}

/// Trait for values that require fallback behavior
pub trait Fallbackable {
    fn has_fallback() -> bool {
        true
    }
}

