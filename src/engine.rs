use std::{env, fs, io, path::PathBuf};

pub struct Engine(pub PathBuf);

impl Engine {
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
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
        let engine = Self(dir.join("qpdf"));
        fs::OpenOptions::new().write(true).create_new(true).mode(0o700)
            .open(&engine.0)?.write_all(include_bytes!("../engine/qpdf"))?;
        Ok(engine)
    }

    #[cfg(not(all(target_os = "linux", target_arch = "aarch64")))]
    pub fn new() -> io::Result<Self> {
        Err(io::Error::other("Bundled qpdf requires Linux ARM64"))
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        if let Some(dir) = self.0.parent() {
            let _ = fs::remove_dir(dir);
        }
    }
}
