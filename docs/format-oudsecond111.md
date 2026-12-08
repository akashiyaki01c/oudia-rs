# `OuDiaSecond.1.11` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
			- `CrossingCheckRule[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.11`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.10`形式からの変更点

### Eki Directory

駅に`CrossingCheckRule` Directoryが追加されました。1駅に複数のルールを設定できます。

### CrossingCheckRule Directory

|Key|Type|Required|概要|
|---|---|---|---|
|Caption|String (Property)|Required|ルール名です。空文字は保存できません。|
|Enable|Boolean (Property)|Optional|ルールを有効にするかを表します。|
|HeadwaySecond|Integer (Property)|Optional|基本の運転時隔を秒で表します。|
|BeforeFromTrackContentCont|String (Property)|Optional|作業前の発着番線条件をセミコロン区切りで表します。各要素は番線種別とインデックスを`$`で区切ります。|
|BeforeToTrackContentCont|String (Property)|Optional|作業前の着番線条件を表します。|
|BeforeIsArrival|Boolean (Property)|Optional|作業前条件が着扱いかを表します。|
|BeforeIsTsuuka|Boolean (Property)|Optional|作業前条件が通過扱いかを表します。|
|AfterFromTrackContentCont|String (Property)|Optional|作業後の発番線条件を表します。|
|AfterToTrackContentCont|String (Property)|Optional|作業後の着番線条件を表します。|
|AfterIsArrival|Boolean (Property)|Optional|作業後条件が着扱いかを表します。|
|AfterIsTsuuka|Boolean (Property)|Optional|作業後条件が通過扱いかを表します。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.11`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.10](./format-oudsecond110.md)から継承します。1.10〜1.18は現行の`CconvCentDed`コンバータで読み込まれます。

## 履歴上の根拠

これらの変更とFileTypeはコミット `46f9305`（`OuDiaSecond ver 2.06`）で確認できます。