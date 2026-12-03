use std::{env, fs, io, path::PathBuf};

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
        let assets: &[(&str, &[u8])] = &[
            ("qpdf.exe", include_bytes!("../engine/windows-x86_64/qpdf.exe")),
            ("qpdf30.dll", include_bytes!("../engine/windows-x86_64/qpdf30.dll")),
            ("libgcc_s_seh-1.dll", include_bytes!("../engine/windows-x86_64/libgcc_s_seh-1.dll")),
            ("libstdc++-6.dll", include_bytes!("../engine/windows-x86_64/libstdc++-6.dll")),
            ("libwinpthread-1.dll", include_bytes!("../engine/windows-x86_64/libwinpthread-1.dll")),
        ];
        for (name, bytes) in assets {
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
        #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
        let binary = include_bytes!("../engine/qpdf");
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        let binary = include_bytes!("../engine/qpdf-x86_64");
        #[cfg(target_os = "macos")]
        let binary = {
            #[cfg(target_arch = "aarch64")]
            let (executable, dylib) = (
                include_bytes!("../engine/macos-arm64/bin/qpdf"),
                include_bytes!("../engine/macos-arm64/lib/libqpdf.30.dylib"),
            );
            #[cfg(target_arch = "x86_64")]
            let (executable, dylib) = (
                include_bytes!("../engine/macos-x86_64/bin/qpdf"),
                include_bytes!("../engine/macos-x86_64/lib/libqpdf.30.dylib"),
            );
            fs::create_dir(engine.1.join("bin"))?;
            fs::create_dir(engine.1.join("lib"))?;
            fs::write(engine.1.join("lib/libqpdf.30.dylib"), dylib)?;
            executable
        };
        fs::OpenOptions::new().write(true).create_new(true).mode(0o700)
            .open(&engine.0)?.write_all(binary)?;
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
