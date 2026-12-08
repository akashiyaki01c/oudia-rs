# `OuDiaSecond.1.02` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.02`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.01`形式からの変更点

`RessyaTrack` Propertyの値に入換着時刻が追加されました。駅ごとの番線および始終着駅での作業情報を表す既存の値形式に、入換発時刻に続けて入換着時刻を指定できます。

### Ressya Directory

|Key|Type|Required|概要|
|---|---|---|---|
|RessyaTrack|String (Property)|Optional|駅ごとの番線と始終着駅の作業情報を表します。1.02では入換着時刻を含む形式が追加されました。値の要素形式は[1.01のRessyaTrack Property](./format-oudsecond101.md#ressyatrack-property)を参照してください。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.02`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

上表以外のDirectory、Property、値の文法は[OuDiaSecond 1.01](./format-oudsecond101.md)から継承します。1.01〜1.05は`CconvCentDedS05`コンバータで読み込まれます。

## 履歴上の根拠

FileTypeと入換着時刻対応はコミット `e5d05d0`（`OuDiaSecond ver 1.02.03.03`）で確認できます。