use std::{env, fs, io, path::PathBuf};

#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
use pdf_password_remover_qpdf_linux_arm64::ASSETS;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use pdf_password_remover_qpdf_linux_x86_64::ASSETS;
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
use pdf_password_remover_qpdf_macos_arm64::ASSETS;
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
use pdf_password_remover_qpdf_macos_x86_64::ASSETS;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
use pdf_password_remover_qpdf_windows_x86_64::ASSETS;

pub struct Engine(pub PathBuf, PathBuf);

impl Engine {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    pub fn new() -> io::Result<Self> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = loop {
            let count = NEXT.fetch_add(1, Ordering::Relaxed);
            let candidate = env::temp_dir().join(format!("pdf-remover-{}-{count}", std::process::id()));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        };
        let engine = Self(dir.join("qpdf.exe"), dir);
        for (name, bytes) in ASSETS {
            fs::write(engine.1.join(name), bytes)?;
        }
        Ok(engine)
    }

    #[cfg(all(any(target_os = "linux", target_os = "macos"), any(target_arch = "aarch64", target_arch = "x86_64")))]
    pub fn new() -> io::Result<Self> {
        use std::{os::unix::fs::DirBuilderExt, os::unix::fs::OpenOptionsExt, io::Write};
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = env::temp_dir();
        let dir = loop {
            let count = NEXT.fetch_add(1, Ordering::Relaxed);
            let candidate = root.join(format!("pdf-remover-{}-{count}", std::process::id()));
            match fs::DirBuilder::new().mode(0o700).create(&candidate) {
                Ok(()) => break candidate,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        };
        let executable = if cfg!(target_os = "macos") { dir.join("bin/qpdf") } else { dir.join("qpdf") };
        let engine = Self(executable, dir);
        for (name, bytes) in ASSETS {
            let path = engine.1.join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mode = if path == engine.0 { 0o700 } else { 0o600 };
            fs::OpenOptions::new().write(true).create_new(true).mode(mode)
                .open(path)?.write_all(bytes)?;
        }
        Ok(engine)
    }

    #[cfg(not(any(
        all(any(target_os = "linux", target_os = "macos"), any(target_arch = "aarch64", target_arch = "x86_64")),
        all(target_os = "windows", target_arch = "x86_64"),
    )))]
    pub fn new() -> io::Result<Self> {
        Err(io::Error::other("Unsupported platform for bundled qpdf"))
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.1);
    }
}
