# `OuDiaSecond.1.18` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
			- `OperationTable[]`
				- `OTRessya[]`
	- `DispProp`

`OuDiaSecond.1.18`は、`OuPropertiesText`記法を用いてダイヤグラムと運用表をシリアライズします。

## `OuDiaSecond.1.17`形式からの変更点

### Dia Directory

|Key|Type|Required|概要|
|---|---|---|---|
|OperationTable|Directory[]|Optional|運用番号ごとの運用表データです。複数指定できます。|

### OperationTable Directory

|Key|Type|Required|概要|
|---|---|---|---|
|OTOperationNumber|String (Property)|Optional|この運用表の運用番号です。|
|OTRessya|Directory[]|Optional|運用に含まれる列車情報です。複数指定できます。|

### OTRessya Directory

|Key|Type|Required|概要|
|---|---|---|---|
|OTHoukou|Enum (Property)|Optional|列車の方向です。`Kudari`または`Nobori`を指定します。|
|OTRessyaIndex|Integer (Property)|Optional|方向別列車一覧内の列車インデックスです。|
|SihatsuEkiOrder|Integer (Property)|Optional|運用開始駅の駅順を表します。|
|BeforeType|Enum (Property)|Optional|列車前の運用状態です。`BeforeAfterType_*`値を指定します。|
|OuterShihatsuekiIndex|Integer (Property)|Optional|外部始発駅のインデックスです。|
|OuterShihatsuJikoku|Jikoku (Property)|Optional|外部始発時刻です。|
|ChakuJikoku|Jikoku (Property)|Optional|運用開始時の着時刻です。|
|SyuuchakuEkiOrder|Integer (Property)|Optional|運用終了駅の駅順を表します。|
|AfterType|Enum (Property)|Optional|列車後の運用状態です。`BeforeAfterType_*`値を指定します。|
|OuterShuchakuekiIndex|Integer (Property)|Optional|外部終着駅のインデックスです。|
|HatsuJikoku|Jikoku (Property)|Optional|運用終了時の発時刻です。|
|OuterShuchakuJikoku|Jikoku (Property)|Optional|外部終着時刻です。|

`BeforeType` / `AfterType`の値は`BeforeAfterType_Unrelated`、`BeforeAfterType_ClassChange`、`BeforeAfterType_PropertyChange`、`BeforeAfterType_PropertySame`、`BeforeAfterType_OutIn`、`BeforeAfterType_Outer`、`BeforeAfterType_OperationNumberChange`です。外部始終着関連の値は対応するTypeが`BeforeAfterType_Outer`の場合に使用されます。

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.18`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

運用表以外のDirectory、Property、値の文法は[OuDiaSecond 1.17](./format-oudsecond117.md)から継承します。

## 履歴上の根拠

これらの変更とFileTypeはコミット `1e881cd`（`OuDiaSecond ver 2.06.24`）で確認できます。