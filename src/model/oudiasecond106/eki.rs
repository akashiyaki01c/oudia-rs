use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};
use std::str::FromStr;

use crate::{
    model::{
        error::Error,
        oudiasecond106::{eki_track::EkiTrack, outer_terminal::OuterTerminal},
    },
    opt::{directory::Directory, node::Node, property::Property},
};

const KEY_EKI: &str = "Eki";
const KEY_EKIMEI: &str = "Ekimei";
const KEY_EKIMEI_JIKOKU_RYAKU: &str = "EkimeiJikokuRyaku";
const KEY_EKIJIKOKUKEISIKI: &str = "Ekijikokukeisiki";
const KEY_EKIKIBO: &str = "Ekikibo";
const KEY_DIAGRAM_RESSYAJOUHOU_HYOUJI_KUDARI: &str = "DiagramRessyajouhouHyoujiKudari";
const KEY_DIAGRAM_RESSYAJOUHOU_HYOUJI_NOBORI: &str = "DiagramRessyajouhouHyoujiNobori";
const KEY_DOWN_MAIN: &str = "DownMain";
const KEY_UP_MAIN: &str = "UpMain";
const KEY_BRUNCH_CORE_EKI_INDEX: &str = "BrunchCoreEkiIndex";
const KEY_BRUNCH_OPPOSITE: &str = "BrunchOpposite";
const KEY_LOOP_ORIGIN_EKI_INDEX: &str = "LoopOriginEkiIndex";
const KEY_LOOP_OPPOSITE: &str = "LoopOpposite";
const KEY_JIKOKUHYOU_TRACK_DISPLAY_KUDARI: &str = "JikokuhyouTrackDisplayKudari";
const KEY_JIKOKUHYOU_TRACK_DISPLAY_NOBORI: &str = "JikokuhyouTrackDisplayNobori";
const KEY_DIAGRAM_TRACK_DISPLAY: &str = "DiagramTrackDisplay";
const KEY_EKI_TRACK2_CONT: &str = "EkiTrack2Cont";
const KEY_OUTER_TERMINAL: &str = "OuterTerminal";
const KEY_NEXT_EKI_DISTANCE: &str = "NextEkiDistance";
const KEY_JIKOKUHYOU_TRACK_OMIT: &str = "JikokuhyouTrackOmit";
const KEY_JIKOKUHYOU_OPERATION_ORIGIN: &str = "JikokuhyouOperationOrigin";
const KEY_JIKOKUHYOU_OPERATION_TERMINAL: &str = "JikokuhyouOperationTerminal";
const KEY_JIKOKUHYOU_JIKOKU_DISPLAY_KUDARI: &str = "JikokuhyouJikokuDisplayKudari";
const KEY_JIKOKUHYOU_JIKOKU_DISPLAY_NOBORI: &str = "JikokuhyouJikokuDisplayNobori";
const KEY_JIKOKUHYOU_SYUBETSU_CHANGE_DISPLAY_KUDARI: &str = "JikokuhyouSyubetsuChangeDisplayKudari";
const KEY_JIKOKUHYOU_SYUBETSU_CHANGE_DISPLAY_NOBORI: &str = "JikokuhyouSyubetsuChangeDisplayNobori";

/// 一つの駅を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct Station {
    /// 駅名
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    name: String,
    /// 時刻表ビューにおける駅名略称
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ekimei_jikoku_ryaku: String,
    /// 駅時刻形式
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    timetable_display_format: Ekijikokukeisiki,
    /// 駅規模
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    sta_scale: StationScale,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    diagram_ressyajouhou_hyouji_kudari: DiagramRessyajouhouHyouji,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    diagram_ressyajouhou_hyouji_nobori: DiagramRessyajouhouHyouji,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    down_main: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    up_main: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    brunch_core_eki_index: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    brunch_opposite: bool,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    loop_irigin_eki_index: usize,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    loop_opposite: bool,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_track_display_kudari: bool,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_track_display_nobori: bool,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    diagram_track_display: bool,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    eki_track2_cont: Vec<EkiTrack>,
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    outer_terminal: Vec<OuterTerminal>,
    /// 次駅までの駅間距離 (秒相当、0は無効)
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    next_eki_distance: usize,
    /// 時刻表ビューの番線欄表示を省略するか
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_track_omit: bool,
    /// 始発側の前後作業欄数
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_operation_origin: usize,
    /// 終着側の前後作業欄数
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_operation_terminal: usize,
    /// カスタマイズ時刻表の下り時刻欄表示設定
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_jikoku_display_kudari: Option<Vec<usize>>,
    /// カスタマイズ時刻表の上り時刻欄表示設定
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_jikoku_display_nobori: Option<Vec<usize>>,
    /// カスタマイズ時刻表の下り種別変更等情報欄表示設定
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_syubetsu_change_display_kudari: Option<Vec<usize>>,
    /// カスタマイズ時刻表の上り種別変更等情報欄表示設定
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    jikokuhyou_syubetsu_change_display_nobori: Option<Vec<usize>>,
}
impl Station {
    pub(crate) fn to_node(&self) -> Node {
        let mut values = vec![property(KEY_EKIMEI, &self.name)];
        if !self.ekimei_jikoku_ryaku.is_empty() {
            values.push(property(KEY_EKIMEI_JIKOKU_RYAKU, &self.ekimei_jikoku_ryaku));
        }
        values.extend([
            property(
                KEY_EKIJIKOKUKEISIKI,
                self.timetable_display_format.to_oudia_string(),
            ),
            property(KEY_EKIKIBO, self.sta_scale.to_oudia_string()),
        ]);
        if !matches!(
            self.diagram_ressyajouhou_hyouji_kudari,
            DiagramRessyajouhouHyouji::Origin
        ) {
            values.push(property(
                KEY_DIAGRAM_RESSYAJOUHOU_HYOUJI_KUDARI,
                self.diagram_ressyajouhou_hyouji_kudari.to_oudia_string(),
            ));
        }
        if !matches!(
            self.diagram_ressyajouhou_hyouji_nobori,
            DiagramRessyajouhouHyouji::Origin
        ) {
            values.push(property(
                KEY_DIAGRAM_RESSYAJOUHOU_HYOUJI_NOBORI,
                self.diagram_ressyajouhou_hyouji_nobori.to_oudia_string(),
            ));
        }
        values.push(property(KEY_DOWN_MAIN, self.down_main.to_string()));
        values.push(property(KEY_UP_MAIN, self.up_main.to_string()));
        if self.brunch_core_eki_index != 0 {
            values.push(property(
                KEY_BRUNCH_CORE_EKI_INDEX,
                self.brunch_core_eki_index.to_string(),
            ));
        }
        if self.brunch_opposite {
            values.push(property(KEY_BRUNCH_OPPOSITE, "1"));
        }
        if self.loop_irigin_eki_index != 0 {
            values.push(property(
                KEY_LOOP_ORIGIN_EKI_INDEX,
                self.loop_irigin_eki_index.to_string(),
            ));
        }
        if self.loop_opposite {
            values.push(property(KEY_LOOP_OPPOSITE, "1"));
        }
        if self.jikokuhyou_track_display_kudari {
            values.push(property(KEY_JIKOKUHYOU_TRACK_DISPLAY_KUDARI, "1"));
        }
        if self.jikokuhyou_track_display_nobori {
            values.push(property(KEY_JIKOKUHYOU_TRACK_DISPLAY_NOBORI, "1"));
        }
        if self.diagram_track_display {
            values.push(property(KEY_DIAGRAM_TRACK_DISPLAY, "1"));
        }
        if !self.eki_track2_cont.is_empty() {
            values.push(Node::Directory(Directory::new_with_value(
                KEY_EKI_TRACK2_CONT,
                self.eki_track2_cont.iter().map(EkiTrack::to_node).collect(),
            )));
        }
        values.extend(self.outer_terminal.iter().map(OuterTerminal::to_node));
        if self.next_eki_distance != 0 {
            values.push(property(
                KEY_NEXT_EKI_DISTANCE,
                self.next_eki_distance.to_string(),
            ));
        }
        if self.jikokuhyou_track_omit {
            values.push(property(KEY_JIKOKUHYOU_TRACK_OMIT, "1"));
        }
        if self.jikokuhyou_operation_origin != 0 {
            values.push(property(
                KEY_JIKOKUHYOU_OPERATION_ORIGIN,
                self.jikokuhyou_operation_origin.to_string(),
            ));
        }
        if self.jikokuhyou_operation_terminal != 0 {
            values.push(property(
                KEY_JIKOKUHYOU_OPERATION_TERMINAL,
                self.jikokuhyou_operation_terminal.to_string(),
            ));
        }
        if let Some(numbers) = &self.jikokuhyou_jikoku_display_kudari {
            values.push(property(
                KEY_JIKOKUHYOU_JIKOKU_DISPLAY_KUDARI,
                join_numbers(numbers),
            ));
        }
        if let Some(numbers) = &self.jikokuhyou_jikoku_display_nobori {
            values.push(property(
                KEY_JIKOKUHYOU_JIKOKU_DISPLAY_NOBORI,
                join_numbers(numbers),
            ));
        }
        if let Some(numbers) = &self.jikokuhyou_syubetsu_change_display_kudari {
            values.push(property(
                KEY_JIKOKUHYOU_SYUBETSU_CHANGE_DISPLAY_KUDARI,
                join_numbers(numbers),
            ));
        }
        if let Some(numbers) = &self.jikokuhyou_syubetsu_change_display_nobori {
            values.push(property(
                KEY_JIKOKUHYOU_SYUBETSU_CHANGE_DISPLAY_NOBORI,
                join_numbers(numbers),
            ));
        }
        Node::Directory(Directory::new_with_value(KEY_EKI, values))
    }
}

impl TryFrom<&Node> for Station {
    type Error = Error;

    fn try_from(node: &Node) -> Result<Self, Self::Error> {
        let mut result = Self::default();

        if let Node::Property(_) = node {
            return Err(Error::NodeTypeError);
        } else if let Node::Directory(dir) = node {
            // Ekimei
            if let Some(ekimei) = dir.find(KEY_EKIMEI)
                && let Node::Property(ekimei) = ekimei
            {
                result.name = ekimei.value.clone();
            }

            // EkimeiJikokuRyaku
            if let Some(Node::Property(ryaku)) = dir.find(KEY_EKIMEI_JIKOKU_RYAKU) {
                result.ekimei_jikoku_ryaku = ryaku.value.clone();
            }

            // Ekijikokukeisiki
            if let Some(ekimei) = dir.find(KEY_EKIJIKOKUKEISIKI)
                && let Node::Property(ekimei) = ekimei
            {
                result.timetable_display_format = Ekijikokukeisiki::from_str(&ekimei.value)?;
            }

            // Ekikibo
            if let Some(ekikibo) = dir.find(KEY_EKIKIBO)
                && let Node::Property(ekikibo) = ekikibo
            {
                result.sta_scale = StationScale::from_str(&ekikibo.value)?;
            }

            // DiagramRessyajouhouHyoujiKudari
            if let Some(hyouji) = dir.find(KEY_DIAGRAM_RESSYAJOUHOU_HYOUJI_KUDARI)
                && let Node::Property(hyouji) = hyouji
            {
                result.diagram_ressyajouhou_hyouji_kudari =
                    DiagramRessyajouhouHyouji::from_str(&hyouji.value)?;
            }

            // DiagramRessyajouhouHyoujiNobori
            if let Some(hyouji) = dir.find(KEY_DIAGRAM_RESSYAJOUHOU_HYOUJI_NOBORI)
                && let Node::Property(hyouji) = hyouji
            {
                result.diagram_ressyajouhou_hyouji_nobori =
                    DiagramRessyajouhouHyouji::from_str(&hyouji.value)?;
            }

            // DownMain
            if let Some(value) = dir.find(KEY_DOWN_MAIN)
                && let Node::Property(value) = value
            {
                result.down_main = value.value.parse().map_err(|_| Error::InvalidNumber {
                    field: KEY_DOWN_MAIN.to_string(),
                    value: value.value.to_string(),
                })?;
            }

            // UpMain
            if let Some(value) = dir.find(KEY_UP_MAIN)
                && let Node::Property(value) = value
            {
                result.up_main = value.value.parse().map_err(|_| Error::InvalidNumber {
                    field: KEY_UP_MAIN.to_string(),
                    value: value.value.to_string(),
                })?;
            }

            // BrunchCoreEkiIndex
            if let Some(value) = dir.find(KEY_BRUNCH_CORE_EKI_INDEX)
                && let Node::Property(value) = value
            {
                result.brunch_core_eki_index =
                    value.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_BRUNCH_CORE_EKI_INDEX.to_string(),
                        value: value.value.to_string(),
                    })?;
            }

            // BrunchOpposite
            if let Some(value) = dir.find(KEY_BRUNCH_OPPOSITE)
                && let Node::Property(value) = value
            {
                result.brunch_opposite = value.value == "1";
            }

            // LoopOriginEkiIndex
            if let Some(value) = dir.find(KEY_LOOP_ORIGIN_EKI_INDEX)
                && let Node::Property(value) = value
            {
                result.loop_irigin_eki_index =
                    value.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_LOOP_ORIGIN_EKI_INDEX.to_string(),
                        value: value.value.to_string(),
                    })?;
            }

            // LoopOpposite
            if let Some(value) = dir.find(KEY_LOOP_OPPOSITE)
                && let Node::Property(value) = value
            {
                result.loop_opposite = value.value == "1";
            }

            // JikokuhyouTrackDisplayKudari
            if let Some(value) = dir.find(KEY_JIKOKUHYOU_TRACK_DISPLAY_KUDARI)
                && let Node::Property(value) = value
            {
                result.jikokuhyou_track_display_kudari = value.value == "1";
            }

            // JikokuhyouTrackDisplayNobori
            if let Some(value) = dir.find(KEY_JIKOKUHYOU_TRACK_DISPLAY_NOBORI)
                && let Node::Property(value) = value
            {
                result.jikokuhyou_track_display_nobori = value.value == "1";
            }

            // DiagramTrackDisplay
            if let Some(value) = dir.find(KEY_DIAGRAM_TRACK_DISPLAY)
                && let Node::Property(value) = value
            {
                result.diagram_track_display = value.value == "1";
            }

            // EkiTrack2Cont
            if let Some(cont) = dir.find(KEY_EKI_TRACK2_CONT)
                && let Node::Directory(cont) = cont
            {
                let mut arr = vec![];
                for track in cont.values.iter() {
                    arr.push(EkiTrack::try_from(track)?);
                }
                result.eki_track2_cont = arr;
            }

            // OuterTerminal[]
            for node in dir.find_all(KEY_OUTER_TERMINAL) {
                result.outer_terminal.push(OuterTerminal::try_from(node)?);
            }

            // NextEkiDistance
            if let Some(value) = dir.find(KEY_NEXT_EKI_DISTANCE)
                && let Node::Property(value) = value
            {
                result.next_eki_distance =
                    value.value.parse().map_err(|_| Error::InvalidNumber {
                        field: KEY_NEXT_EKI_DISTANCE.to_string(),
                        value: value.value.to_string(),
                    })?;
            }

            // JikokuhyouTrackOmit
            if let Some(value) = dir.find(KEY_JIKOKUHYOU_TRACK_OMIT)
                && let Node::Property(value) = value
            {
                result.jikokuhyou_track_omit = value.value == "1";
            }

            // JikokuhyouOperationOrigin
            if let Some(value) = dir.find(KEY_JIKOKUHYOU_OPERATION_ORIGIN)
                && let Node::Property(value) = value
            {
                result.jikokuhyou_operation_origin =
                    parse_number(KEY_JIKOKUHYOU_OPERATION_ORIGIN, &value.value)?;
            }

            // JikokuhyouOperationTerminal
            if let Some(value) = dir.find(KEY_JIKOKUHYOU_OPERATION_TERMINAL)
                && let Node::Property(value) = value
            {
                result.jikokuhyou_operation_terminal =
                    parse_number(KEY_JIKOKUHYOU_OPERATION_TERMINAL, &value.value)?;
            }

            // JikokuhyouJikokuDisplayKudari
            if let Some(Node::Property(value)) = dir.find(KEY_JIKOKUHYOU_JIKOKU_DISPLAY_KUDARI) {
                result.jikokuhyou_jikoku_display_kudari = Some(parse_numbers(
                    KEY_JIKOKUHYOU_JIKOKU_DISPLAY_KUDARI,
                    &value.value,
                )?);
            }

            // JikokuhyouJikokuDisplayNobori
            if let Some(Node::Property(value)) = dir.find(KEY_JIKOKUHYOU_JIKOKU_DISPLAY_NOBORI) {
                result.jikokuhyou_jikoku_display_nobori = Some(parse_numbers(
                    KEY_JIKOKUHYOU_JIKOKU_DISPLAY_NOBORI,
                    &value.value,
                )?);
            }

            // JikokuhyouSyubetsuChangeDisplayKudari
            if let Some(Node::Property(value)) =
                dir.find(KEY_JIKOKUHYOU_SYUBETSU_CHANGE_DISPLAY_KUDARI)
            {
                result.jikokuhyou_syubetsu_change_display_kudari = Some(parse_numbers(
                    KEY_JIKOKUHYOU_SYUBETSU_CHANGE_DISPLAY_KUDARI,
                    &value.value,
                )?);
            }

            // JikokuhyouSyubetsuChangeDisplayNobori
            if let Some(Node::Property(value)) =
                dir.find(KEY_JIKOKUHYOU_SYUBETSU_CHANGE_DISPLAY_NOBORI)
            {
                result.jikokuhyou_syubetsu_change_display_nobori = Some(parse_numbers(
                    KEY_JIKOKUHYOU_SYUBETSU_CHANGE_DISPLAY_NOBORI,
                    &value.value,
                )?);
            }
        } else {
            unreachable!()
        }

        Ok(result)
    }
}

fn property(name: &str, value: impl Into<String>) -> Node {
    Node::Property(Property::new_with_value(name, value.into()))
}

fn join_numbers(values: &[usize]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_numbers(field: &str, value: &str) -> Result<Vec<usize>, Error> {
    value
        .split(',')
        .map(|value| parse_number(field, value))
        .collect()
}

fn parse_number(field: &str, value: &str) -> Result<usize, Error> {
    value.parse().map_err(|_| Error::InvalidNumber {
        field: field.to_string(),
        value: value.to_string(),
    })
}

/// 駅表示形式を表す
#[derive(Debug, Default, PartialEq, Clone)]
pub enum Ekijikokukeisiki {
    /// 発車時刻のみ
    #[default]
    DepartureOnly,
    /// 発車時刻・到着時刻
    DepartureAndArrival,
    /// 下りは着時刻のみ、上りは発時刻のみ
    OutboundArrival,
    /// 下りは発時刻のみ、上りは着時刻のみ
    InboundArrival,
    /// 下りは発着時刻、上りは発時刻のみ
    OutboundDepartureAndArrival,
    /// 下りは発時刻のみ、上りは発着時刻
    InboundDepartureAndArrival,
}
impl Ekijikokukeisiki {
    const KEY_HATSU: &str = "Jikokukeisiki_Hatsu";
    const KEY_HATSUCHAKU: &str = "Jikokukeisiki_Hatsuchaku";
    const KEY_KUDARI_CHAKU: &str = "Jikokukeisiki_KudariChaku";
    const KEY_NOBORI_CHAKU: &str = "Jikokukeisiki_NoboriChaku";
    const KEY_KUDARI_HATSUCHAKU: &str = "Jikokukeisiki_KudariHatsuchaku";
    const KEY_NOBORI_HATSUCHAKU: &str = "Jikokukeisiki_NoboriHatsuchaku";
}

impl FromStr for Ekijikokukeisiki {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "" => Err(Error::InvalidEnum {
                field: "Jikokukeisiki".to_string(),
                value: value.to_string(),
            }),
            Self::KEY_HATSU => Ok(Self::DepartureOnly),
            Self::KEY_HATSUCHAKU => Ok(Self::DepartureAndArrival),
            Self::KEY_KUDARI_CHAKU => Ok(Self::OutboundArrival),
            Self::KEY_NOBORI_CHAKU => Ok(Self::InboundArrival),
            Self::KEY_KUDARI_HATSUCHAKU => Ok(Self::OutboundDepartureAndArrival),
            Self::KEY_NOBORI_HATSUCHAKU => Ok(Self::InboundDepartureAndArrival),
            _ => Err(Error::InvalidEnum {
                field: "Jikokukeisiki".to_string(),
                value: value.to_string(),
            }),
        }
    }
}

impl Ekijikokukeisiki {
    fn to_oudia_string(&self) -> &'static str {
        match self {
            Self::DepartureOnly => Self::KEY_HATSU,
            Self::DepartureAndArrival => Self::KEY_HATSUCHAKU,
            Self::OutboundArrival => Self::KEY_KUDARI_CHAKU,
            Self::InboundArrival => Self::KEY_NOBORI_CHAKU,
            Self::OutboundDepartureAndArrival => Self::KEY_KUDARI_HATSUCHAKU,
            Self::InboundDepartureAndArrival => Self::KEY_NOBORI_HATSUCHAKU,
        }
    }
}

/// 駅規模
#[derive(Debug, Default, PartialEq, Clone)]
pub enum StationScale {
    /// 一般駅
    #[default]
    Normal,
    /// 主要駅
    Terminal,
}
impl StationScale {}

impl FromStr for StationScale {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "" => Err(Error::InvalidEnum {
                field: "Ekikibo".to_string(),
                value: value.to_string(),
            }),
            "Ekikibo_Ippan" => Ok(Self::Normal),
            "Ekikibo_Syuyou" => Ok(Self::Terminal),
            _ => Err(Error::InvalidEnum {
                field: "Ekikibo".to_string(),
                value: value.to_string(),
            }),
        }
    }
}

impl StationScale {
    fn to_oudia_string(&self) -> &'static str {
        match self {
            Self::Normal => "Ekikibo_Ippan",
            Self::Terminal => "Ekikibo_Syuyou",
        }
    }
}

#[derive(Debug, Default, PartialEq, Clone)]
pub enum DiagramRessyajouhouHyouji {
    #[default]
    Origin,
    Anytime,
    Not,
}
impl DiagramRessyajouhouHyouji {}

impl FromStr for DiagramRessyajouhouHyouji {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "" => Ok(Self::Origin),
            "DiagramRessyajouhouHyouji_Anytime" => Ok(Self::Anytime),
            "DiagramRessyajouhouHyouji_Not" => Ok(Self::Not),
            _ => Err(Error::InvalidEnum {
                field: "DiagramRessyajouhouHyouji".to_string(),
                value: value.to_string(),
            }),
        }
    }
}

impl DiagramRessyajouhouHyouji {
    fn to_oudia_string(&self) -> &'static str {
        match self {
            Self::Origin => "",
            Self::Anytime => "DiagramRessyajouhouHyouji_Anytime",
            Self::Not => "DiagramRessyajouhouHyouji_Not",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Station;
    use crate::opt::{directory::Directory, node::Node, property::Property};

    fn property(name: &str, value: &str) -> Node {
        Node::Property(Property::new_with_value(name, value.to_string()))
    }

    fn eki_node(values: Vec<Node>) -> Node {
        Node::Directory(Directory::new_with_value("Eki", values))
    }

    fn property_value(node: &Node, name: &str) -> Option<String> {
        let Node::Directory(dir) = node else {
            panic!("expected a directory");
        };
        match dir.find(name) {
            Some(Node::Property(property)) => Some(property.value.clone()),
            Some(_) => panic!("expected a property"),
            None => None,
        }
    }

    #[test]
    fn opposite_flags_are_parsed_and_written() {
        let parsed = Station::try_from(&eki_node(vec![
            property("BrunchOpposite", "1"),
            property("LoopOpposite", "1"),
        ]))
        .unwrap();

        let node = parsed.to_node();
        assert!(*parsed.brunch_opposite());
        assert!(*parsed.loop_opposite());
        assert_eq!(
            property_value(&node, "BrunchOpposite").as_deref(),
            Some("1")
        );
        assert_eq!(property_value(&node, "LoopOpposite").as_deref(), Some("1"));
    }

    #[test]
    fn absent_opposite_flags_are_not_written() {
        let parsed = Station::try_from(&eki_node(vec![])).unwrap();

        let node = parsed.to_node();
        assert_eq!(property_value(&node, "BrunchOpposite"), None);
        assert_eq!(property_value(&node, "LoopOpposite"), None);
    }

    #[test]
    fn outer_terminals_are_parsed_and_written() {
        let outer = Node::Directory(Directory::new_with_value(
            "OuterTerminal",
            vec![property("OuterTerminalEkimei", "鳥屋洲")],
        ));
        let parsed = Station::try_from(&eki_node(vec![outer])).unwrap();

        assert_eq!(parsed.outer_terminal().len(), 1);
        assert_eq!(parsed.outer_terminal()[0].name(), "鳥屋洲");
        let Node::Directory(dir) = parsed.to_node() else {
            panic!("expected a directory");
        };
        assert_eq!(dir.find_all("OuterTerminal").len(), 1);
    }

    #[test]
    fn next_eki_distance_is_parsed_and_written() {
        let parsed =
            Station::try_from(&eki_node(vec![property("NextEkiDistance", "120")])).unwrap();

        assert_eq!(parsed.next_eki_distance(), &120);
        assert_eq!(
            property_value(&parsed.to_node(), "NextEkiDistance").as_deref(),
            Some("120")
        );
    }

    #[test]
    fn zero_next_eki_distance_is_not_written() {
        let parsed = Station::try_from(&eki_node(vec![])).unwrap();

        assert_eq!(parsed.next_eki_distance(), &0);
        assert_eq!(property_value(&parsed.to_node(), "NextEkiDistance"), None);
    }

    #[test]
    fn jikokuhyou_track_omit_is_parsed_and_written() {
        let parsed =
            Station::try_from(&eki_node(vec![property("JikokuhyouTrackOmit", "1")])).unwrap();

        assert!(*parsed.jikokuhyou_track_omit());
        assert_eq!(
            property_value(&parsed.to_node(), "JikokuhyouTrackOmit").as_deref(),
            Some("1")
        );
    }

    #[test]
    fn disabled_jikokuhyou_track_omit_is_not_written() {
        let parsed =
            Station::try_from(&eki_node(vec![property("JikokuhyouTrackOmit", "0")])).unwrap();

        assert!(!*parsed.jikokuhyou_track_omit());
        assert_eq!(
            property_value(&parsed.to_node(), "JikokuhyouTrackOmit"),
            None
        );
    }

    #[test]
    fn ekimei_jikoku_ryaku_is_parsed_and_written() {
        let parsed =
            Station::try_from(&eki_node(vec![property("EkimeiJikokuRyaku", "三宮")])).unwrap();

        assert_eq!(parsed.ekimei_jikoku_ryaku(), "三宮");
        assert_eq!(
            property_value(&parsed.to_node(), "EkimeiJikokuRyaku").as_deref(),
            Some("三宮")
        );
    }

    #[test]
    fn operation_column_counts_are_parsed_and_written() {
        let parsed = Station::try_from(&eki_node(vec![
            property("JikokuhyouOperationOrigin", "2"),
            property("JikokuhyouOperationTerminal", "3"),
        ]))
        .unwrap();

        assert_eq!(parsed.jikokuhyou_operation_origin(), &2);
        assert_eq!(parsed.jikokuhyou_operation_terminal(), &3);
        let node = parsed.to_node();
        assert_eq!(
            property_value(&node, "JikokuhyouOperationOrigin").as_deref(),
            Some("2")
        );
        assert_eq!(
            property_value(&node, "JikokuhyouOperationTerminal").as_deref(),
            Some("3")
        );
    }

    #[test]
    fn zero_operation_column_counts_are_not_written() {
        let parsed = Station::try_from(&eki_node(vec![])).unwrap();

        let node = parsed.to_node();
        assert_eq!(property_value(&node, "JikokuhyouOperationOrigin"), None);
        assert_eq!(property_value(&node, "JikokuhyouOperationTerminal"), None);
    }

    #[test]
    fn jikokuhyou_display_settings_are_parsed_and_written() {
        let parsed = Station::try_from(&eki_node(vec![
            property("JikokuhyouJikokuDisplayKudari", "1,0"),
            property("JikokuhyouJikokuDisplayNobori", "0,1"),
            property("JikokuhyouSyubetsuChangeDisplayKudari", "2,0,1,2"),
            property("JikokuhyouSyubetsuChangeDisplayNobori", "0,1,0,2"),
        ]))
        .unwrap();

        assert_eq!(
            parsed.jikokuhyou_jikoku_display_kudari().as_deref(),
            Some([1, 0].as_slice())
        );
        assert_eq!(
            parsed.jikokuhyou_jikoku_display_nobori().as_deref(),
            Some([0, 1].as_slice())
        );
        assert_eq!(
            parsed
                .jikokuhyou_syubetsu_change_display_kudari()
                .as_deref(),
            Some([2, 0, 1, 2].as_slice())
        );
        assert_eq!(
            parsed
                .jikokuhyou_syubetsu_change_display_nobori()
                .as_deref(),
            Some([0, 1, 0, 2].as_slice())
        );

        let node = parsed.to_node();
        for (name, value) in [
            ("JikokuhyouJikokuDisplayKudari", "1,0"),
            ("JikokuhyouJikokuDisplayNobori", "0,1"),
            ("JikokuhyouSyubetsuChangeDisplayKudari", "2,0,1,2"),
            ("JikokuhyouSyubetsuChangeDisplayNobori", "0,1,0,2"),
        ] {
            assert_eq!(property_value(&node, name).as_deref(), Some(value));
        }
    }

    #[test]
    fn absent_jikokuhyou_display_settings_are_not_written() {
        let parsed = Station::try_from(&eki_node(vec![])).unwrap();

        let node = parsed.to_node();
        for name in [
            "JikokuhyouJikokuDisplayKudari",
            "JikokuhyouJikokuDisplayNobori",
            "JikokuhyouSyubetsuChangeDisplayKudari",
            "JikokuhyouSyubetsuChangeDisplayNobori",
        ] {
            assert_eq!(property_value(&node, name), None);
        }
    }
}
