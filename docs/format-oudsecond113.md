# `OuDiaSecond.1.13` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
			- `CrossingCheckRule[]`
	- `DispProp`

`OuDiaSecond.1.13`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.12`形式からの変更点

### CrossingCheckRule Directory

|Key|Type|Required|概要|
|---|---|---|---|
|HeadwaySecondMinimum|Integer (Property)|Optional|許容する運転時隔の最小値を秒で表します。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.13`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

交差チェックルールのその他の項目と共通構造は[OuDiaSecond 1.12](./format-oudsecond112.md)から継承します。

## 履歴上の根拠

このPropertyとFileTypeはコミット `38a63cc`（`OuDiaSecond ver 2.06.05`）で確認できます。