# `OuDiaSecond.1.14` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
	- `DispProp`

`OuDiaSecond.1.14`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.13`形式からの変更点

### Rosen Directory

|Key|Type|Required|概要|
|---|---|---|---|
|KijunDiaIndex|Integer (Property)|Optional|基準運転時分の比較に用いるダイヤのインデックスを表します。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.14`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.13](./format-oudsecond113.md)から継承します。

## 履歴上の根拠

このPropertyとFileTypeはコミット `35a5970`（`OuDiaSecond ver 2.06.07`）で確認できます。