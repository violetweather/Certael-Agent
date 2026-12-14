//! Recheck only the signed inventory, off the heartbeat thread.
use super::{safe_relative_path, ProtectedBuildFile, ProtectedBuildManifest};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ContentState {
    pub result: &'static str,
    pub verity: &'static str,
}

const UNKNOWN: ContentState = ContentState {
    result: "unavailable",
    verity: "unknown",
};

pub struct Monitor {
    stop: Arc<AtomicBool>,
    state: Arc<Mutex<ContentState>>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Monitor {
    pub fn start(root: PathBuf, manifest: ProtectedBuildManifest) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let state = Arc::new(Mutex::new(ContentState {
            result: "pending",
            verity: "unknown",
        }));
        let cancel = stop.clone();
        let status = state.clone();
        let worker = thread::Builder::new()
            .name("certael-content".into())
            .spawn(move || {
                while !cancel.load(Ordering::Relaxed) {
                    let result = scan(&root, &manifest.files, &cancel, Duration::from_millis(25));
                    if let Ok(mut current) = status.lock() {
                        *current = result;
                    }
                    if result.result == "changed" {
                        break;
                    }
                    thread::park_timeout(Duration::from_secs(60));
                }
            })
            .ok();
        Self {
            stop,
            state,
            worker,
        }
    }

    pub fn state(&self) -> ContentState {
        let Some(worker) = &self.worker else {
            return UNKNOWN;
        };
        let state = self.state.lock().map(|s| *s).unwrap_or(UNKNOWN);
        if worker.is_finished() && state.result != "changed" {
            UNKNOWN
        } else {
            state
        }
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
        }
    }
}

fn scan(
    root: &Path,
    files: &[ProtectedBuildFile],
    cancel: &AtomicBool,
    pause: Duration,
) -> ContentState {
    let Ok(root) = root.canonicalize() else {
        return UNKNOWN;
    };
    if files.is_empty() {
        return UNKNOWN;
    }
    let mut buf = vec![0; 256 * 1024];
    let mut verity_count = 0;
    let mut unavailable = false;
    for spec in files {
        if cancel.load(Ordering::Relaxed) || !safe_relative_path(&spec.path) {
            return UNKNOWN;
        }
        let path = root.join(&spec.path);
        let checked = (|| -> std::io::Result<_> {
            let meta = path.symlink_metadata()?;
            let resolved = path.canonicalize()?;
            if !meta.is_file() || !resolved.starts_with(&root) {
                return Ok(None);
            }
            let mut options = File::options();
            options.read(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
            }
            let mut file = options.open(resolved)?;
            let before = file.metadata()?;
            if !before.is_file() {
                return Ok(None);
            }
            if before.len() != spec.size {
                return Ok(Some(false));
            }
            if measured_verity(&file) {
                verity_count += 1;
            }
            let mut hash = Sha256::new();
            let mut remaining = spec.size;
            while remaining > 0 {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(None);
                }
                let part = remaining.min(buf.len() as u64) as usize;
                file.read_exact(&mut buf[..part])?;
                hash.update(&buf[..part]);
                remaining -= part as u64;
                thread::park_timeout(pause);
            }
            let after = file.metadata()?;
            if after.len() != spec.size || before.modified()? != after.modified()? {
                return Ok(None);
            }
            Ok(Some(
                hex::encode(hash.finalize()).eq_ignore_ascii_case(&spec.sha256),
            ))
        })();
        match checked {
            Ok(Some(false)) => {
                return ContentState {
                    result: "changed",
                    verity: "unknown",
                }
            }
            Ok(Some(true)) => (),
            _ => unavailable = true,
        }
    }
    if unavailable {
        return UNKNOWN;
    }
    ContentState {
        result: "matched",
        verity: if verity_count == files.len() {
            "all"
        } else if verity_count > 0 {
            "partial"
        } else {
            "unconfirmed"
        },
    }
}

// Read-only FS_IOC_MEASURE_VERITY, Linux generic ioctl ABI. This reports
// kernel coverage only. Always compare the streamed SHA-256 with the manifest.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn measured_verity(file: &File) -> bool {
    use std::os::fd::AsRawFd;
    #[repr(C)]
    struct Measurement {
        algorithm: u16,
        size: u16,
        digest: [u8; 64],
    }
    let mut data = Measurement {
        algorithm: 0,
        size: 64,
        digest: [0; 64],
    };
    // SAFETY: fd remains open and the kernel receives the advertised writable buffer.
    let rc = unsafe { libc::ioctl(file.as_raw_fd(), 0xc0046686u32 as _, &mut data) };
    rc == 0 && matches!((data.algorithm, data.size), (1, 32) | (2, 64))
}

#[cfg(not(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
fn measured_verity(_: &File) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn content_scan_distinguishes_modification_from_missing_and_cancelled() {
        let root = std::env::temp_dir().join(format!("certael-scan-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let file = root.join("map.pck");
        let specs = [ProtectedBuildFile {
            path: "map.pck".into(),
            size: 4,
            sha256: hex::encode(Sha256::digest(b"pack")),
        }];
        let cancel = AtomicBool::new(false);
        let check = || scan(&root, &specs, &cancel, Duration::ZERO).result;
        assert_eq!(check(), "unavailable");
        std::fs::write(&file, b"pack").unwrap();
        assert_eq!(check(), "matched");
        std::fs::write(&file, b"edit").unwrap();
        assert_eq!(check(), "changed");
        cancel.store(true, Ordering::Relaxed);
        assert_eq!(check(), "unavailable");
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
