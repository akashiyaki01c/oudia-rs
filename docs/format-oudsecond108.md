# `OuDiaSecond.1.08` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.08`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.07`形式からの変更点

### DispProp Directory

|Key|Type|Required|概要|
|---|---|---|---|
|SecondRoundChaku|Integer (Property)|Optional|2周目時刻の着時刻に加える秒数を表します。|
|SecondRoundHatsu|Integer (Property)|Optional|2周目時刻の発時刻に加える秒数を表します。|
|Display2400|Boolean (Property)|Optional|0時を24:00と表示する設定です。`1`が有効、`0`が無効です。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.08`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.07](./format-oudsecond107.md)から継承します。1.06〜1.09は`CconvCentDedS09`コンバータで読み込まれます。

## 履歴上の根拠

これらのPropertyとFileTypeはコミット `5ce6635`（`OuDiaSecond ver 2.02.04`）で確認できます。