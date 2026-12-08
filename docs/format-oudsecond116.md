# `OuDiaSecond.1.16` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
	- `DispProp`

`OuDiaSecond.1.16`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.15`形式からの変更点

### Eki Directory

|Key|Type|Required|概要|
|---|---|---|---|
|DiagramTrackOmit|Boolean[] (Property)|Optional|番線ごとの表示省略設定をカンマ区切りで表します。各要素は`1`が省略、`0`が表示です。|

### Dia Directory

|Key|Type|Required|概要|
|---|---|---|---|
|PatternDiagramPreviewEnable|Boolean (Property)|Optional|パターンダイヤプレビューの有効設定です。|
|PatternDiagramPreviewCycleSecond|Unsigned Int (Property)|Optional|プレビューの切替周期を秒で表します。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.16`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.15](./format-oudsecond115.md)から継承します。

## 履歴上の根拠

これらのPropertyとFileTypeはコミット `5cd4049`（`OuDiaSecond ver 2.06.18`）で確認できます。