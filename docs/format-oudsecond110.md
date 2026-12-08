# `OuDiaSecond.1.10` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.10`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.09`形式からの変更点

### Rosen Directory

|Key|Type|Required|概要|
|---|---|---|---|
|OperationCrossKitenJikoku|Boolean (Property)|Optional|運用表を基点時刻で交差させて表示する設定です。|

### Eki Directory

|Key|Type|Required|概要|
|---|---|---|---|
|JikokuhyouOperationOriginDownBeforeUpAfter|Boolean (Property)|Optional|始発駅の運用表示を下り先・上り後の順にする設定です。|
|JikokuhyouOperationOriginDownAfterUpBefore|Boolean (Property)|Optional|始発駅の運用表示を下り後・上り先の順にする設定です。|
|JikokuhyouOperationTerminalDownBeforeUpAfter|Boolean (Property)|Optional|終着駅の運用表示を下り先・上り後の順にする設定です。|
|JikokuhyouOperationTerminalDownAfterUpBefore|Boolean (Property)|Optional|終着駅の運用表示を下り後・上り先の順にする設定です。|
|JikokuhyouOuterDisplayKudari|Boolean (Property)|Optional|下り時刻表で外部運用を表示する設定です。|
|JikokuhyouOuterDisplayNobori|Boolean (Property)|Optional|上り時刻表で外部運用を表示する設定です。|

### DispProp Directory

|Key|Type|Required|概要|
|---|---|---|---|
|OperationNumberRows|Unsigned Int (Property)|Optional|運用番号の表示行数を表します。|
|DisplayInOutLinkCode|Boolean (Property)|Optional|入出庫リンクコードの表示設定です。|

### Ressya Directory

|Key|Type|Required|概要|
|---|---|---|---|
|EkiJikoku|String (Property)|Optional|駅時刻列の各要素の末尾に`$`と番線インデックスを付加できる形式になりました。|
|RessyaTrack|—|削除|1.09以前の独立した番線列です。1.06〜1.09の旧コンバータはこの形式を読み込みますが、1.10以降は番線インデックスを`EkiJikoku`内に保存します。|

### Operation{駅順}A/B Property

運転作業値の解釈も変更されました。入出庫作業（コード`3`、`4`）では、入出庫連携コードが追加され、運用番号列の位置が変更されました。コード`5`では従来の解結表示省略フラグがなくなりました。

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.10`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.09](./format-oudsecond109.md)から継承します。1.10〜1.18は現行の`CconvCentDed`コンバータで読み込まれます。`EkiJikoku`の番線インデックス追加と`Operation`値の変更はコミット `d769f5b`で確認できます。

## 履歴上の根拠

これらの変更とFileTypeはコミット `d769f5b`（`OuDiaSecond ver 2.05`）で確認できます。