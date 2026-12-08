# `OuDiaSecond.1.07` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.07`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.06`形式からの変更点

### Rosen Directory

|Key|Type|Required|概要|
|---|---|---|---|
|OperationNumberReverse|Boolean (Property)|Optional|運用番号を逆順で扱う設定です。真の場合に`1`が出力されます。|

### Operation{駅順}A/B Property

`Operation`値の作業種別にコード`5`（連結作業）と`6`（運用番号変更）が追加されました。コード`5`は時刻と運用番号列、コード`6`は変更後の運用番号列を表します。コード`6`の運用番号が空の場合は、運用番号の逆順設定を使用する動作です。

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.07`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.06](./format-oudsecond106.md)から継承します。1.06〜1.09は`CconvCentDedS09`コンバータで読み込まれます。

## 履歴上の根拠

このPropertyとFileTypeはコミット `83c5018`（`OuDiaSecond ver 2.00.05`）で確認できます。