use crate::model::{error::Error, oudia102::jikoku::Jikoku};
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
}

impl FromStr for Ekijikoku {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() {
            return Ok(Self::default());
        }

        // ';' で「駅扱い」と「時刻部分」に分離
        let (str_ekiatsukai, rest) = value.split_once(';').unwrap_or((value, ""));

        // 時刻部分を '/' で「着」と「発」に分離
        let (str_chaku, str_hatsu) = if rest.is_empty() {
            ("", "")
        } else if let Some((chaku, hatsu)) = rest.split_once('/') {
            (chaku, hatsu) // 着発あり
        } else {
            ("", rest) // 発のみ
        };

        Ok(Self {
            ekiatsukai: str_ekiatsukai.parse().map_err(|_| Error::InvalidNumber {
                field: "EkiAtsukai".to_string(),
                value: str_ekiatsukai.to_string(),
            })?,
            chaku: Jikoku::optional_from_str(str_chaku)?,
            hatsu: Jikoku::optional_from_str(str_hatsu)?,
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
        if times.is_empty() && self.ekiatsukai == 0 {
            String::new()
        } else if times.is_empty() {
            self.ekiatsukai.to_string()
        } else {
            format!("{};{}", self.ekiatsukai, times)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Ekijikoku;
    use crate::model::{error::Error, oudia102::jikoku::Jikoku};
    use std::str::FromStr;

    #[test]
    fn parses_and_writes_station_times() {
        for value in ["", "1", "1;1234", "1;1234/1256"] {
            assert_eq!(Ekijikoku::from_str(value).unwrap().to_oudia_string(), value);
        }
        assert_eq!(
            Ekijikoku::from_str("1;1234/").unwrap().to_oudia_string(),
            "1;1234/"
        );
    }

    #[test]
    fn stores_only_present_times() {
        let departure_only = Ekijikoku::from_str("1;1234").unwrap();
        assert_eq!(departure_only.chaku, None);
        assert_eq!(
            departure_only.hatsu,
            Some(Jikoku::from_str("1234").unwrap())
        );

        let arrival_only = Ekijikoku::from_str("1;1234/").unwrap();
        assert_eq!(arrival_only.chaku, Some(Jikoku::from_str("1234").unwrap()));
        assert_eq!(arrival_only.hatsu, None);

        let no_time = Ekijikoku::from_str("1").unwrap();
        assert_eq!(no_time.chaku, None);
        assert_eq!(no_time.hatsu, None);
    }

    #[test]
    fn rejects_invalid_station_handling_number() {
        assert!(matches!(
            Ekijikoku::from_str("x;1234"),
            Err(Error::InvalidNumber { .. })
        ));
    }
}
