# `OuDiaSecond.1.04` File Format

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

`OuDiaSecond.1.04`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.03`形式からの変更点

### Rosen Directory

|Key|Type|Required|概要|
|---|---|---|---|
|KudariDiaAlias|String (Property)|Optional|下り時刻表の別名を表します。|
|NoboriDiaAlias|String (Property)|Optional|上り時刻表の別名を表します。|

### Eki Directory

|Key|Type|Required|概要|
|---|---|---|---|
|BrunchOpposite|Boolean (Property)|Optional|分岐方向の反転を表します。|
|LoopOpposite|Boolean (Property)|Optional|環状方向の反転を表します。|
|OuterTerminal|Directory[]|Optional|終端駅情報を表します。子Directoryの項目は下表のとおりです。|

### OuterTerminal Directory

|Key|Type|Required|概要|
|---|---|---|---|
|OuterTerminalEkimei|String (Property)|Optional|終端駅名を表します。|

### DispProp Directory

|Key|Type|Required|概要|
|---|---|---|---|
|DisplayOuterTerminalEkimeiOriginSide|Boolean (Property)|Optional|時刻表の起点側で終端駅名を表示するかを表します。`1`が表示、`0`が非表示です。|
|DisplayOuterTerminalEkimeiTerminalSide|Boolean (Property)|Optional|時刻表の終点側で終端駅名を表示するかを表します。`1`が表示、`0`が非表示です。|
|DiagramDisplayOuterTerminal|Integer (Property)|Optional|ダイヤグラムでの終端駅表示方法を表す列挙値です。|

### EkiTrack2 Directory

|Key|Type|Required|概要|
|---|---|---|---|
|TrackNoboriRyakusyou|String (Property)|Optional|上り方向で使用する番線略称を表します。|

### Ressyasyubetsu Directory

|Key|Type|Required|概要|
|---|---|---|---|
|ParentSyubetsuIndex|Unsigned Int (Property)|Optional|親となる列車種別のインデックスを表します。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.04`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.03](./format-oudsecond103.md)から継承します。1.01〜1.05は`CconvCentDedS05`コンバータで読み込まれます。

## 履歴上の根拠

これらのキーとFileTypeはコミット `3e9739d`（`OuDiaSecond ver 1.04`）で確認できます。