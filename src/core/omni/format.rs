use std::path::Path;

macro_rules! formats {
    ($($name:ident => ($canonical:literal, [$($alias:literal),*], $binary:literal, $ready:literal $(, $feature:literal)?)),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Format { $($name),+ }

        impl Format {
            pub const ALL: [Self; 0 $(+ { let _ = Self::$name; 1 })+] = [$(Self::$name),+];

            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$name => $canonical),+ }
            }

            pub const fn extensions(self) -> &'static [&'static str] {
                match self { $(Self::$name => &[$canonical $(, $alias)*]),+ }
            }

            pub const fn is_binary(self) -> bool {
                match self { $(Self::$name => $binary),+ }
            }

            pub const fn is_text(self) -> bool {
                !self.is_binary()
            }

            pub const fn supports_strict_validation(self) -> bool {
                match self { $(Self::$name => $ready && formats!(@enabled $canonical $($feature)?)),+ }
            }

            pub fn from_extension(ext: &str) -> Option<Self> {
                match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
                    $($canonical $(| $alias)* => Some(Self::$name),)+
                    _ => None,
                }
            }

            pub fn from_path(path: &Path) -> Option<Self> {
                path.extension().and_then(|s| s.to_str()).and_then(Self::from_extension)
            }

            pub(super) const fn enabled(self) -> bool {
                match self { $(Self::$name => formats!(@enabled $canonical $($feature)?)),+ }
            }
        }
    };
    (@enabled $canonical:literal $feature:literal) => { cfg!(feature = $feature) };
    (@enabled $canonical:literal) => { cfg!(feature = $canonical) };
}

formats! {
    Csv => ("csv", [], false, true),
    Html => ("html", ["htm"], false, true),
    Ini => ("ini", ["cfg"], false, true),
    Json => ("json", [], false, true),
    Markdown => ("markdown", ["md"], false, true),
    Pdf => ("pdf", [], true, true),
    Pdml => ("pdml", [], false, true),
    Toml => ("toml", [], false, true),
    Txt => ("txt", [], false, true),
    Xml => ("xml", [], false, true),
    Yaml => ("yaml", ["yml"], false, true),
    Step => ("step", ["stp"], false, false),
    Iges => ("iges", ["igs"], false, false),
    Brep => ("brep", [], true, false),
    Parasolid => ("parasolid", ["x_t", "x_b"], true, false),
    Glb => ("glb", [], true, false),
    Fbx => ("fbx", [], true, false),
    Ply => ("ply", [], true, false),
    Obj => ("obj", [], false, true),
    Png => ("png", [], true, true),
    Mp4 => ("mp4", [], true, true),
    Mp3 => ("mp3", [], true, true),
    Wav => ("wav", ["wave"], true, true),
    Flac => ("flac", [], true, true),
    Tsv => ("tsv", [], false, true),
    Xlsx => ("xlsx", [], true, true),
    Ods => ("ods", [], true, true),
    Docx => ("docx", [], true, true),
    Odt => ("odt", [], true, true),
    Jpeg => ("jpeg", ["jpg", "jpe"], true, true),
    Webp => ("webp", [], true, true),
    Tiff => ("tiff", ["tif"], true, true),
    Svg => ("svg", [], false, true),
    Aiff => ("aiff", ["aif", "aifc"], true, true),
    Ogg => ("ogg", ["oga"], true, true),
    Opus => ("opus", [], true, true),
    M4a => ("m4a", [], true, true),
    Aac => ("aac", [], true, true),
    Webm => ("webm", [], true, true),
    Mkv => ("mkv", [], true, true),
    Mov => ("mov", [], true, true),
    Gltf => ("gltf", [], false, false),
    Stl => ("stl", [], true, true),
    ThreeMf => ("three_mf", ["3mf"], true, false),
    Dxf => ("dxf", [], true, true),
    Http => ("http", [], false, true),
    Har => ("har", [], false, true),
    Pcap => ("pcap", [], true, true),
    Pcapng => ("pcapng", [], true, true),
    Dns => ("dns", [], true, true),
    Websocket => ("websocket", ["ws"], true, true),
    Netflow => ("netflow", ["nfcapd"], true, true),
    Arp => ("arp", [], true, true),
    Ipv4 => ("ipv4", ["ip"], true, true),
    Ipv6 => ("ipv6", [], true, true),
    Icmp => ("icmp", [], true, true),
    Udp => ("udp", [], true, true),
    Tcp => ("tcp", [], true, true),
    C => ("c", [], false, true),
    Cobol => ("cobol", ["cob", "cbl", "cpy"], false, true),
    Cpp => ("cpp", ["cc", "cxx", "hpp", "hh", "hxx", "inl"], false, true),
    Cuda => ("cuda", ["cu", "cuh"], false, true),
    Java => ("java", [], false, true),
    JavaScript => ("javascript", ["js", "jsx", "cjs", "mjs"], false, true),
    OpenCl => ("opencl", ["cl"], false, true),
    Python => ("python", ["py", "pyi", "pyw"], false, true),
    Ruby => ("ruby", ["rb", "rake", "gemspec"], false, true),
    Rust => ("rust", ["rs"], false, true),
    Sql => ("sql", [], false, true),
    Swift => ("swift", [], false, true),
    Tsql => ("tsql", [], false, true),
    TypeScript => ("typescript", ["ts", "mts", "cts"], false, true),
    Tsx => ("tsx", [], false, true, "typescript"),
}

impl Format {
    pub const fn is_code(self) -> bool {
        matches!(
            self,
            Self::C
                | Self::Cobol
                | Self::Cpp
                | Self::Cuda
                | Self::Java
                | Self::JavaScript
                | Self::OpenCl
                | Self::Python
                | Self::Ruby
                | Self::Rust
                | Self::Sql
                | Self::Swift
                | Self::Tsql
                | Self::TypeScript
                | Self::Tsx
        )
    }
}

pub(super) fn unavailable(format: Format, operation: &'static str) -> super::errors::ConvertError {
    let name = format.as_str();
    let message = if format.enabled() {
        format!("{name}: {operation} codec is not implemented")
    } else {
        format!("{name}: feature is disabled in this build")
    };
    super::errors::ConvertError::unsupported_format(message)
}
