use anyhow::{bail, Result};
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, Ordering};

/// Set when a compatibility layer (Wine or Proton) could not apply a mitigation.
#[cfg(windows)]
static DEGRADED: AtomicBool = AtomicBool::new(false);

/// True when the Agent runs with reduced process hardening under Wine or Proton.
/// Reported to the server as `agent.hardening=degraded`.
pub fn degraded() -> bool {
    #[cfg(windows)]
    {
        DEGRADED.load(Ordering::Relaxed)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Marks hardening as degraded when running under a compatibility layer; fails otherwise.
#[cfg(windows)]
pub(crate) fn tolerate_on_compatibility_layer(reason: &str) -> Result<()> {
    if certael_agent_platform::host_environment().is_compatibility_layer() {
        DEGRADED.store(true, Ordering::Relaxed);
        eprintln!("certael-agent: compatibility layer could not apply {reason}; continuing with reduced hardening");
        return Ok(());
    }
    bail!("failed to enable Agent {reason}")
}

pub fn apply() -> Result<()> {
    #[cfg(unix)]
    unsafe {
        let limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        if libc::setrlimit(libc::RLIMIT_CORE, &limit) != 0 {
            bail!("failed to disable Agent core dumps");
        }
    }
    #[cfg(target_os = "linux")]
    unsafe {
        if libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) != 0 {
            bail!("failed to restrict Agent process-memory access");
        }
    }
    #[cfg(windows)]
    apply_windows()?;
    Ok(())
}

#[cfg(windows)]
fn apply_windows() -> Result<()> {
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetProcessDEPPolicy, ProcessExtensionPointDisablePolicy,
        ProcessImageLoadPolicy, ProcessStrictHandleCheckPolicy, SetProcessDEPPolicy,
        SetProcessMitigationPolicy, PROCESS_DEP_ENABLE,
    };

    let mut dep_flags = 0_u32;
    let mut dep_permanent = 0;
    let dep_is_enabled = unsafe {
        GetProcessDEPPolicy(GetCurrentProcess(), &mut dep_flags, &mut dep_permanent) != 0
            && dep_flags & PROCESS_DEP_ENABLE != 0
    };
    if !dep_is_enabled && unsafe { SetProcessDEPPolicy(PROCESS_DEP_ENABLE) } == 0 {
        tolerate_on_compatibility_layer("DEP policy")?;
    }
    for (policy, flags, reason) in [
        (
            ProcessStrictHandleCheckPolicy,
            3_u32,
            "strict-handle checks",
        ),
        (
            ProcessExtensionPointDisablePolicy,
            1_u32,
            "extension-point disablement",
        ),
        (ProcessImageLoadPolicy, 7_u32, "safe image-loading policy"),
    ] {
        if unsafe {
            SetProcessMitigationPolicy(
                policy,
                (&flags as *const u32).cast(),
                std::mem::size_of::<u32>(),
            )
        } == 0
        {
            tolerate_on_compatibility_layer(reason)?;
        }
    }
    Ok(())
}
