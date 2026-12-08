# `OuDiaSecond.1.15` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.15`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.14`形式からの変更点

### Rosen Directory

|Key|Type|Required|概要|
|---|---|---|---|
|DisableHiddenSyubetsu|Boolean (Property)|Optional|非表示にした列車種別を無効として扱う設定です。|

### Ressyasyubetsu Directory

|Key|Type|Required|概要|
|---|---|---|---|
|Hidden|Boolean (Property)|Optional|列車種別を非表示にする設定です。|

### Ressya Directory

|Key|Type|Required|概要|
|---|---|---|---|
|Canceled|Boolean (Property)|Optional|列車が運休であることを表します。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.15`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.14](./format-oudsecond114.md)から継承します。

## 履歴上の根拠

これらの変更とFileTypeはコミット `e2e8009`（`OuDiaSecond ver 2.06.15`）で確認できます。