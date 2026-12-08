# `OuDiaSecond.1.05` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
			- `OuterTerminal[]`
			- `EkiTrack2Cont` / `EkiTrack2[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.05`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.04`形式からの変更点

### Eki Directory

|Key|Type|Required|概要|
|---|---|---|---|
|NextEkiDistance|Integer (Property)|Optional|この駅から次駅までの駅間距離を表します。未指定時は0として扱われます。|
|JikokuhyouTrackOmit|Boolean (Property)|Optional|時刻表で番線情報を省略する設定です。`1`が省略です。`CconvCentDedS05`の読込処理ではこのキーの反映が無効化されています。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.05`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.04](./format-oudsecond104.md)から継承します。1.01〜1.05は`CconvCentDedS05`コンバータで読み込まれます。

## 履歴上の根拠

これらのキーとFileTypeはコミット `d4b2b59`（`OuDiaSecond ver 1.04.05`）で確認できます。