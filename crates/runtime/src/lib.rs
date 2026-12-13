#![forbid(unsafe_code)]
//! Shared execution policy for CPU stages and the optional research driver.
/// Process-local selectors for the isolated research driver only.
pub fn study() -> &'static str {
    #[cfg(feature = "research")]
    {
        static CASE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        CASE.get_or_init(|| std::env::var("STUDY").unwrap_or_default())
    }
    #[cfg(not(feature = "research"))]
    ""
}

#[cfg(feature = "parallel")]
pub fn parallel(stage: &str) -> bool {
    rayon::current_thread_index().is_some()
        && match study() {
            "trees" => matches!(stage, "leaves" | "parents"),
            "all" | "gpu" | "gpu256" | "m8pool" | "m256pool" | "" => true,
            name => stage == name,
        }
}
