use crate::model::{error::Error, oudiasecond106::jikoku::Jikoku};
use getset::{CloneGetters, Getters, MutGetters, Setters, WithSetters};
use std::str::FromStr;

/// 一つの駅時刻を表す構造体
#[derive(
    Debug, Default, PartialEq, Clone, Getters, Setters, WithSetters, MutGetters, CloneGetters,
)]
pub struct Ekijikoku {
    /// 駅扱いの種別
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    ekiatsukai: usize,
    /// 到着時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    chaku: Option<Jikoku>,
    /// 発車時刻
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    hatsu: Option<Jikoku>,
    /// 発着番線のインデックス
    #[getset(get = "pub", set = "pub", get_mut = "pub", set_with = "pub")]
    track_index: Option<usize>,
}

impl FromStr for Ekijikoku {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() {
            return Ok(Self::default());
        }

        // ';' で「駅扱い」と「時刻部分」に分離
        let (str_ekiatsukai, rest) = value.split_once(';').unwrap_or((value, ""));

        if !value.contains(';') {
            // 駅扱いのみ、または駅扱いと発着番線のみ
            let (str_ekiatsukai, str_track) = value.split_once('$').unwrap_or((value, ""));

            return Ok(Self {
                ekiatsukai: parse_number(str_ekiatsukai)?,
                chaku: None,
                hatsu: None,
                track_index: optional_number(str_track)?,
            });
        }

        // 時刻部分を '$' で「時刻」と「発着番線」に分離
        let (rest, str_track) = rest.split_once('$').unwrap_or((rest, ""));

        // 時刻部分を '/' で「着」と「発」に分離
        let (str_chaku, str_hatsu) = if rest.is_empty() {
            ("", "")
        } else if let Some((chaku, hatsu)) = rest.split_once('/') {
            (chaku, hatsu) // 着発あり
        } else {
            ("", rest) // 発のみ
        };

        Ok(Self {
            ekiatsukai: parse_number(str_ekiatsukai)?,
            chaku: Jikoku::optional_from_str(str_chaku)?,
            hatsu: Jikoku::optional_from_str(str_hatsu)?,
            track_index: optional_number(str_track)?,
        })
    }
}

impl Ekijikoku {
    pub(crate) fn to_oudia_string(&self) -> String {
        let chaku = self.chaku.map(Jikoku::to_oudia_string).unwrap_or_default();
        let hatsu = self.hatsu.map(Jikoku::to_oudia_string).unwrap_or_default();
        let times = match (chaku.is_empty(), hatsu.is_empty()) {
            (true, true) => String::new(),
            (true, false) => hatsu,
            (false, true) => format!("{chaku}/"),
            (false, false) => format!("{chaku}/{hatsu}"),
        };
        let mut result = if times.is_empty() && self.ekiatsukai == 0 {
            String::new()
        } else if times.is_empty() {
            self.ekiatsukai.to_string()
        } else {
            format!("{};{}", self.ekiatsukai, times)
        };
        if let Some(track_index) = self.track_index
            && !result.is_empty()
        {
            result.push('$');
            result.push_str(&track_index.to_string());
        }
        result
    }
}

fn parse_number(value: &str) -> Result<usize, Error> {
    value.parse().map_err(|_| Error::InvalidNumber {
        field: "EkiAtsukai".to_string(),
        value: value.to_string(),
    })
}

fn optional_number(value: &str) -> Result<Option<usize>, Error> {
    if value.is_empty() {
        Ok(None)
    } else {
        value.parse().map(Some).map_err(|_| Error::InvalidNumber {
            field: "EkiJikoku.track_index".to_string(),
            value: value.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Ekijikoku;

    #[test]
    fn parses_and_writes_track_index() {
        let parsed: Ekijikoku = "1;1230/1245$2".parse().unwrap();

        assert_eq!(parsed.ekiatsukai, 1);
        assert_eq!(parsed.track_index, Some(2));
        assert_eq!(parsed.to_oudia_string(), "1;1230/1245$2");
    }

    #[test]
    fn parses_and_writes_track_index_without_times() {
        let parsed: Ekijikoku = "2$3".parse().unwrap();

        assert_eq!(parsed.ekiatsukai, 2);
        assert_eq!(parsed.track_index, Some(3));
        assert_eq!(parsed.to_oudia_string(), "2$3");
    }

    #[test]
    fn keeps_absent_track_index() {
        let parsed: Ekijikoku = "1;1230".parse().unwrap();

        assert_eq!(parsed.track_index, None);
        assert_eq!(parsed.to_oudia_string(), "1;1230");
    }

    #[test]
    fn parses_empty_value_as_no_service() {
        let parsed: Ekijikoku = "".parse().unwrap();

        assert_eq!(parsed, Ekijikoku::default());
        assert_eq!(parsed.to_oudia_string(), "");
    }
}
