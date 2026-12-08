# `OuDiaSecond.1.12` File Format

## Outline

- `RosenFileData`
	- `Rosen`
	- `DispProp`
	- `WindowPlacement`
		- `ChildWindow[]`

`OuDiaSecond.1.12`は、`OuPropertiesText`記法を用いてダイヤグラムの各要素とウィンドウ配置をシリアライズします。

## `OuDiaSecond.1.11`形式からの変更点

### RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|WindowPlacement|Directory|Optional|路線ペイン幅と子ウィンドウ配置を保存します。|

### WindowPlacement Directory

|Key|Type|Required|概要|
|---|---|---|---|
|RosenViewWidth|Integer (Property)|Optional|路線ペインの幅をピクセル単位で表します。|
|ChildWindow|Directory[]|Optional|子ウィンドウの配置情報です。複数指定できます。|

### ChildWindow Directory

|Key|Type|Required|概要|
|---|---|---|---|
|WindowType|Integer (Property)|Optional|ウィンドウ種別を表すコードです。|
|DiaIndex|Integer (Property)|Optional|対象ダイヤのインデックスです。|
|XPos|Integer (Property)|Optional|ウィンドウ左位置です。|
|YPos|Integer (Property)|Optional|ウィンドウ上位置です。|
|XSize|Integer (Property)|Optional|ウィンドウ幅です。|
|YSize|Integer (Property)|Optional|ウィンドウ高さです。|

## RosenFileData Directory

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|`OuDiaSecond.1.12`を指定します。|
|Rosen|Directory|Required|路線・駅・列車種別・ダイヤ情報を表します。|
|DispProp|Directory|Required|表示設定情報を表します。|
|WindowPlacement|Directory|Optional|ウィンドウ配置情報を表します。|

## 共通仕様

`Rosen`、`DispProp`およびその他の共通Directoryは[OuDiaSecond 1.11](./format-oudsecond111.md)から継承します。

## 履歴上の根拠

これらのPropertyとFileTypeはコミット `d727e02`（`OuDiaSecond ver 2.06.02`）で確認できます。