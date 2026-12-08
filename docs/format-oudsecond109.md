# `OuDiaSecond.1.09` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.09`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.08`形式からの変更点

### Eki Directory

|Key|Type|Required|概要|
|---|---|---|---|
|EkimeiDiaRyaku|String (Property)|Optional|ダイヤグラム上で使用する駅名略称を表します。|
|DiagramColorNextEki|Integer (Property)|Optional|次駅方向のダイヤグラム線の色設定を表す整数値です。|

### DispProp Directory

|Key|Type|Required|概要|
|---|---|---|---|
|OperationTableFont|FontProp (Property)|Optional|運用表で使用するフォントを表します。|
|AllOperationTableJikokuFont|FontProp (Property)|Optional|全運用表の時刻表示に使用するフォントを表します。|
|OperationStringColor|Color (Property)|Optional|運用表の文字色を表します。|
|OperationGridColor|Color (Property)|Optional|運用表の罫線色を表します。|
|DiaBackColor|Color[] (Property)|Optional|ダイヤグラムの背景色配列です。旧キー`DiaHaikeiColor`から名称が変更されました。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.09`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.08](./format-oudsecond108.md)から継承します。1.06〜1.09は`CconvCentDedS09`コンバータで読み込まれます。

## 履歴上の根拠

これらの変更とFileTypeはコミット `e3d22ee`（`OuDiaSecond ver 2.03`）で確認できます。