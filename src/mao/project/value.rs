use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaoProject {
    pub format: ProjectFormat,
    pub name: String,
    pub tempo_bpm: u32,
    pub tracks: Vec<MaoTrack>,
    pub metadata: BTreeMap<String, String>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaoTrack {
    pub name: String,
    pub kind: String,
    pub clips: Vec<String>,
    pub metadata: BTreeMap<String, String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjectFormat {
    #[default]
    Generic,
    Ableton,
    FlStudio,
    Cubase,
    Logic,
    Reaper,
    Midi,
    MusicXml,
    Preset,
    Sample,
    Stems,
}
