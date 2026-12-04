//! Bundled QPDF files for macos-arm64.
pub const ASSETS: &[(&str, &[u8])] = &[
    ("bin/qpdf", include_bytes!("../assets/bin/qpdf")),
    ("lib/libqpdf.30.dylib", include_bytes!("../assets/lib/libqpdf.30.dylib")),
];
