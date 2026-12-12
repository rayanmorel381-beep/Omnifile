use std::path::Path;

macro_rules! formats {
    ($($name:ident => ($canonical:literal, [$($alias:literal),*], $binary:literal, $ready:literal)),+ $(,)?) => {
        /// File formats recognized by Omnifile, including codecs still in development.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Format { $($name),+ }

        impl Format {
            /// Lists known formats; recognition does not guarantee codec support.
            pub const ALL: [Self; 45] = [$(Self::$name),+];

            /// Returns the canonical lowercase identifier.
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$name => $canonical),+ }
            }

            /// Returns the accepted filename extensions.
            pub const fn extensions(self) -> &'static [&'static str] {
                match self { $(Self::$name => &[$canonical $(, $alias)*]),+ }
            }

            /// Returns whether the format needs a byte-oriented representation.
            pub const fn is_binary(self) -> bool {
                match self { $(Self::$name => $binary),+ }
            }

            /// Returns whether the format is treated as UTF-8 rather than arbitrary bytes.
            pub const fn is_text(self) -> bool {
                !self.is_binary()
            }

            /// Returns whether the format has a strict validation entry point.
            pub const fn supports_strict_validation(self) -> bool {
                match self { $(Self::$name => $ready && cfg!(feature = $canonical)),+ }
            }

            /// Recognizes an extension independently of the active features.
            pub fn from_extension(ext: &str) -> Option<Self> {
                match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
                    $($canonical $(| $alias)* => Some(Self::$name),)+
                    _ => None,
                }
            }

            /// Recognizes the format from a path extension.
            pub fn from_path(path: &Path) -> Option<Self> {
                path.extension().and_then(|s| s.to_str()).and_then(Self::from_extension)
            }

            pub(super) const fn enabled(self) -> bool {
                match self { $(Self::$name => cfg!(feature = $canonical)),+ }
            }
        }
    };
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
    Tiff => ("tiff", ["tif"], true, false),
    Svg => ("svg", [], false, false),
    Aiff => ("aiff", ["aif", "aifc"], true, true),
    Ogg => ("ogg", ["oga"], true, false),
    Opus => ("opus", [], true, false),
    M4a => ("m4a", [], true, false),
    Aac => ("aac", [], true, false),
    Webm => ("webm", [], true, false),
    Mkv => ("mkv", [], true, true),
    Mov => ("mov", [], true, false),
    Gltf => ("gltf", [], false, false),
    Stl => ("stl", [], true, true),
    ThreeMf => ("three_mf", ["3mf"], true, false),
    Dxf => ("dxf", [], true, true),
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
