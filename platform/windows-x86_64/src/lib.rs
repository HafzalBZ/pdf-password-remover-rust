//! Bundled QPDF files for windows-x86_64.
pub const ASSETS: &[(&str, &[u8])] = &[
    ("qpdf.exe", include_bytes!("../assets/qpdf.exe")),
    ("qpdf30.dll", include_bytes!("../assets/qpdf30.dll")),
    ("libgcc_s_seh-1.dll", include_bytes!("../assets/libgcc_s_seh-1.dll")),
    ("libstdc++-6.dll", include_bytes!("../assets/libstdc++-6.dll")),
    ("libwinpthread-1.dll", include_bytes!("../assets/libwinpthread-1.dll")),
];
