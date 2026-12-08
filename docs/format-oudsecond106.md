# `OuDiaSecond.1.06` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
					- `EkiJikoku[]` + `Operation{駅順}A/B`
	- `DispProp`

`OuDiaSecond.1.06`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.05`形式からの変更点

### Eki Directory

|Key|Type|Required|概要|
|---|---|---|---|
|JikokuhyouOperationOrigin|Integer (Property)|Optional|始発駅の作業表示方法を表す列挙値です。|
|JikokuhyouOperationTerminal|Integer (Property)|Optional|終着駅の作業表示方法を表す列挙値です。|
|JikokuhyouJikokuDisplayKudari|Integer[] (Property)|Optional|下り時刻表での着発時刻表示設定を表します。|
|JikokuhyouJikokuDisplayNobori|Integer[] (Property)|Optional|上り時刻表での着発時刻表示設定を表します。|
|JikokuhyouSyubetsuChangeDisplayKudari|Boolean (Property)|Optional|下り時刻表で種別変更を表示する設定です。|
|JikokuhyouSyubetsuChangeDisplayNobori|Boolean (Property)|Optional|上り時刻表で種別変更を表示する設定です。|

### Ressya Directory

|Key|Type|Required|概要|
|---|---|---|---|
|SyubetsuChange|Boolean (Property)|Optional|列車の途中で種別が変更されることを表します。|
|Operation{駅順}A / Operation{駅順}B|String (Property)|Optional|各駅の作業後（A）・作業前（B）の作業列です。値は作業のカンマ区切り列で、作業種別・引数を`/`と`$`で区切ります。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.06`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.05](./format-oudsecond105.md)から継承します。1.06〜1.09は`CconvCentDedS09`コンバータで読み込まれます。

## 履歴上の根拠

これらの変更とFileTypeはコミット `2af5cbd`（`OuDiaSecond ver 2.00.03`）で確認できます。