# `OuDiaSecond.1.17` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Dia[]`
	- `DispProp`

`OuDiaSecond.1.17`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.16`形式からの変更点

### Eki Directory

|Key|Type|Required|概要|
|---|---|---|---|
|JikokuhyouNyuusenJikokuDisplayKudari|Boolean (Property)|Optional|下り時刻表に入換時刻を表示する設定です。|
|JikokuhyouNyuusenJikokuDisplayNobori|Boolean (Property)|Optional|上り時刻表に入換時刻を表示する設定です。|
|JikokuhyouPrevSyubetsuChangeDisplayKudari|Boolean (Property)|Optional|下り時刻表に直前の種別変更を表示する設定です。|
|JikokuhyouPrevSyubetsuChangeDisplayNobori|Boolean (Property)|Optional|上り時刻表に直前の種別変更を表示する設定です。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.17`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.16](./format-oudsecond116.md)から継承します。

## 履歴上の根拠

これらのPropertyとFileTypeはコミット `a81fe2b`（`OuDiaSecond ver 2.06.21`）で確認できます。