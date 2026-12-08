# `OuDiaSecond.1.03` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari` / `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.03`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアライズします。

## `OuDiaSecond.1.02`形式からの変更点

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.02`から`OuDiaSecond.1.03`に変更されました。|

導入コミットではコンバータ実装も更新されていますが、1.03だけに属する保存項目の追加・削除を履歴から確実に特定できませんでした。そのため、FileType以外のスキーマ差分は断定していません。

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.03`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|

## 共通仕様

差分を示していないDirectory、Property、値の文法は[OuDiaSecond 1.02](./format-oudsecond102.md)から継承します。1.01〜1.05は`CconvCentDedS05`コンバータで読み込まれます。

## 履歴上の根拠

FileTypeはコミット `30290e7`（`OuDiaSecond ver 1.03`）で確認できます。