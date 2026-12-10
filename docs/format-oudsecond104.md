# `OuDiaSecond.1.04` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
			- `OuterTerminal[]`
			- `EkiTrack2Cont`
				- `EkiTrack2[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari`
				- `Ressya`
			- `Nobori`
				- `Ressya`
	- `DispProp`

`OuDiaSecond.1.04` 形式は、 `OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアル化します。

## `OuDiaSecond.1.03` 形式からの変更点

- `/FileType` が `OuDiaSecond.1.03` から `OuDiaSecond.1.04` に変更されました。
- `Rosen` Directoryに `KudariDiaAlias` / `NoboriDiaAlias` Propertyが追加されました。
- `Eki` Directoryに `BrunchOpposite` / `LoopOpposite` Propertyが追加されました。
- `Eki` Directoryに `OuterTerminal` Directoryが追加されました。
- `EkiTrack2` Directoryに `TrackNoboriRyakusyou` Propertyが追加されました。
- `Ressyasyubetsu` Directoryに `ParentSyubetsuIndex` Propertyが追加されました。
- `RessyaTrack` Propertyの始終着駅作業に、路線外始発終着を表す作業コード `3` が追加されました。
- `DispProp` Directoryに `DisplayOuterTerminalEkimeiOriginSide` / `DisplayOuterTerminalEkimeiTerminalSide` / `DiagramDisplayOuterTerminal` Propertyが追加されました。

## OuPropertiesText

`OuPropertiesText`は、`.ini`形式を階層構造に対応できるように拡張した格好のフォーマットです。
以下の、2つの要素から構成されます。

- Directory
- Property

Directoryは、階層構造を表す要素です。`{DirectoryKey}.`で開始し、複数の要素を記述し、`.`で終了します。DirectoryKeyに`=`を含むことはできません。

Propertyは、1つのKey-Value構造を表す要素であり、`Key`文字列と、`Value`文字列から構成されます。Keyに`=`を含むことはできませんが、Valueに含むことはできます。また、Valueに改行が含まれる場合には、改行文字をエスケープし`\n`に置換します。Valueにバックスラッシュ`\`が含まれる場合には、エスケープとして`\\`に置換します。

```ebnf
(* OuPropertiesTextのファイルは、要素の配列によって構成される *)
File          ::= ElementList ;

(* 要素の配列は、1つ以上の要素で構成される *)
ElementList   ::= Element { Element } ;
(* 要素は PropertyとDirectoryによって構成される *)
Element       ::= Property | Directory ;

(* Propertyは `{Key}={Value}` の並びで構成される *)
Property      ::= Key Eq Value Newline ;
Eq            ::= "=" ;

(* Directoryは、`{DirectoryKey}.` によって開始し、要素の配列が続き、 `.` によって終了する *)
Directory     ::= DirectoryKey Dot Newline ElementList Dot Newline ;
Dot           ::= "." ;

(* PropertyのKeyには、Equalを除くAlphabetが使用できる *)
Key           ::= { Alphanumeric - "=" } ;
(* Valueには、改行を除く全ての文字が使用できる *)
Value         ::= { Character - "\r\n" } ;
(* DirectoryNameには、Equalを除くAlphabetが使用できる *)
DirectoryKey  ::= { Alphanumeric - "=" } ;
(* 改行コードはCRLFである *)
Newline       ::= "\r\n" ;
```

## RosenFileData Directory

1つの`.oud`ファイルあるいは`.oud2`ファイルを表します。

`RosenFileData` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|FileType|String (Property)|Required|ファイル形式を表します。|
|Rosen|[Rosen](#rosen-directory) (Directory)|Required|1つの路線情報を表します。|
|DispProp|[DispProp](#dispprop-directory) (Directory)|Required|表示設定情報を表します。|
|FileTypeAppComment|String (Property)|Optional|ファイルがどのアプリケーションで作成されたかを表します。|

## Rosen Directory

`.oud`ファイルに保存されている路線情報を表します。

`Rosen` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|Rosenmei|String (Property)|Optional|路線名を表します。|
|Eki|[Eki](#eki-directory)\[\] (Directory)|Optional|駅を表します。この要素は複数含むことができます。|
|Ressyasyubetsu|[Ressyasyubetsu](#ressyasyubetsu-directory)\[\] (Directory)|Optional|列車種別を表します。この要素は、複数含むことができます。|
|Dia|[Dia](#dia-directory)\[\] (Directory)|Optional|時刻表を表します。この要素は、複数含むことができます。|
|KitenJikoku|[Jikoku](#jikoku-property) (Property)|Optional|ダイヤグラム描画の起点時刻を表します。|
|DiagramDgrYZahyouKyoriDefault|Unsigned Int (Property)|Optional|列車が設定されていない時の、次駅までの秒相当の駅間距離|
|EnableOperation|Boolean (Property)|Optional|運用機能の有効・無効を表します。有効な場合のみ`1`が出力され、未指定時は無効として扱われます。|
|*KudariDiaAlias*|String (Property)|Optional|下り時刻表の別名を表します。|
|*NoboriDiaAlias*|String (Property)|Optional|上り時刻表の別名を表します。|
|Comment|String (Property)|Optional|自由に記述できるコメントを表します。|

## Eki Directory

1つの駅(停車場、停留場、信号場等)を表します。

`Eki` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|Ekimei|String (Property)|Optional|駅名を表します。また、空文字を認めます。|
|Ekijikokukeisiki|[Ekijikokukeisiki](#ekijikokukeisiki-property) (Property)|Optional|時刻表での駅時刻の表示形式を表します。|
|Ekikibo|[Ekikibo](#ekikibo-property) (Property)|Optional|時刻表やダイヤグラムでの規模による駅表示形式を表します。|
|Kyoukaisen|Boolean (Property)|Optional|時刻表上で、この駅の下り側に境界線を描画するかどうかを表します。|
|DiagramRessyajouhouHyoujiKudari|[DiagramRessyajouhouHyouji](#diagramressyajouhouhyouji-property) (Property)|Optional|(不明)|
|DiagramRessyajouhouHyoujiNobori|[DiagramRessyajouhouHyouji](#diagramressyajouhouhyouji-property) (Property)|Optional|(不明)|
|DownMain|Unsigned Int (Property)|Optional|下り本線の番線インデックスを表します。1始まりです。|
|UpMain|Unsigned Int (Property)|Optional|上り本線の番線インデックスを表します。1始まりです。|
|BrunchCoreEkiIndex|Unsigned Int(Property)|Optional|分岐駅のインデックスを表します。|
|*BrunchOpposite*|Boolean (Property)|Optional|分岐駅設定における反転駅設定の有効無効を表します。|
|LoopOriginEkiIndex|Unsigned Int (Property)|Optional|環状設定駅のインデックスを表します。|
|*LoopOpposite*|Boolean (Property)|Optional|環状線設定における反転駅設定の有効無効を表します。|
|JikokuhyouTrackDisplayKudari|Boolean (Property)|Optional|下り時刻表上において番線を表示するかどうかを表します。|
|JikokuhyouTrackDisplayNobori|Boolean (Property)|Optional|上り時刻表上において番線を表示するかどうかを表します。|
|DiagramTrackDisplay|Boolean (Property)|Optional|ダイヤグラム上に番線毎の在線表を表示するかどうかを表します。|
|EkiTrack2Cont|[EkiTrack2Cont](#ekitrack2cont-directory) (Directory)|Optional|駅に所属する番線一覧を表します。|
|*OuterTerminal*|[OuterTerminal](#outerterminal-directory)\[\] (Directory)|Optional|路線外発着駅を表します。この要素は複数含むことができます。|

### Ekijikokukeisiki Property

時刻表での駅時刻の表示形式を表します。

`Ekijikokukeisiki` Propertyは、以下のいずれかの値をとります。

- `Jikokukeisiki_Hatsu`
- `Jikokukeisiki_Hatsuchaku`
- `Jikokukeisiki_KudariChaku`
- `Jikokukeisiki_NoboriChaku`
- `Jikokukeisiki_KudariHatsuchaku`
- `Jikokukeisiki_NoboriHatsuchaku`

### Ekikibo Property

時刻表やダイヤグラムでの規模による駅表示形式を表します。

`Ekikibo` Propertyは、以下のいずれかの値をとります。

- `Ekikibo_Ippan`
- `Ekikibo_Syuyou`

### DiagramRessyajouhouHyouji Property

`DiagramRessyajouhouHyouji` Propertyは、以下のいずれかの値をとります。

- `DiagramRessyajouhouHyouji_Anytime`
- `DiagramRessyajouhouHyouji_Not`

## EkiTrack2Cont Directory

子要素として複数の `EkiTrack2` Directory を含むディレクトリです。

## EkiTrack2 Directory

|Key|Type|Required|概要|
|---|---|---|---|
|TrackName|String (Property)|Required|番線名を表します。この項目は必須です。空文字の場合エラーとなります。|
|TrackRyakusyou|String (Property)|Required|番線名の略称を表します。この項目は必須です。空文字の場合エラーとなります。|
|*TrackNoboriRyakusyou*|String (Property)|Optional|上り方向で使用する番線略称を表します。|

## OuterTerminal Directory

路線外発着駅を表します。

`OuterTerminal` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|*OuterTerminalEkimei*|String (Property)|Optional|路線外発着駅名を表します。|

## Ressyasyubetsu Directory

1つの列車種別を表します。

`Ressyasyubetsu` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|Syubetsumei|String (Property)|Required|列車種別名を表します。この項目は必須です。|
|Ryakusyou|String (Property)|Optional|列車種別の略称名を表します。|
|JikokuhyouMojiColor|[Color](#color-property) (Property)|Optional|時刻表における列車時刻の描画文字色を表します。|
|JikokuhyouFontIndex|Unsigned Int (Property)|Optional|時刻表における描画フォントインデックスを表します。|
|JikokuhyouBackColor|[Color](#color-property) (Property)|Optional|時刻表の種別色を表します。ダイヤのプロパティで「種別色」を選択した時に使われる色です。|
|DiagramSenColor|[Color](#color-property) (Property)|Optional|ダイヤグラムにおける列車線の描画色を表します。|
|DiagramSenStyle|[SenStyle](#senstyle-property) (Property)|Optional|ダイヤグラムにおける列車線の描画線種を表します。|
|DiagramSenIsBold|Boolean (Property)|Optional|ダイヤグラムにおける列車線を太線で描画するかどうかを表します。|
|StopMarkDrawType|[StopMarkDrawType](#stopmarkdrawtype-property) (Property)|Optional|(不明)|
|*ParentSyubetsuIndex*|Unsigned Int (Property)|Optional|親種別機能が有効な場合の、対象種別のインデックスを表します。|

### SenStyle Property

ダイヤグラムにおける列車線の描画線種を表します。

`SenStyle` Propertyは、以下のいずれかの値をとります。

- `SenStyle_Jissen`
- `SenStyle_Hasen`
- `SenStyle_Tensen`
- `SenStyle_Ittensasen`

### StopMarkDrawType Property

`StopMarkDrawType` Propertyは、以下のいずれかの値をとります。

- `EStopMarkDrawType_DrawOnStop`
- `EStopMarkDrawType_Nothing`
- `EStopMarkDrawType_DrawOnPass`

## Dia Directory

1つの時刻表を表します。

`Dia` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|DiaName|String (Property)|Required|時刻表名を表します。この項目は必須です。|
|MainBackColorIndex|Unsigned Int (Property)|Optional|基本背景色の時刻表背景色インデックスを表します。|
|SubBackColorIndex|Unsigned Int (Property)|Optional|補助背景色の時刻表背景色インデックスを表します。|
|BackPatternIndex|Unsigned Int (Property)|Optional|背景色のパターンを表します。|
|Kudari|[Ressya](#ressya-directory)\[\]|Required|時刻表に含まれる下り列車の一覧を表します。`Kudari Directory`の子要素として`Ressya Directory`を複数含むことができます。|
|Nobori|[Ressya](#ressya-directory)\[\]|Required|時刻表に含まれる上り列車の一覧を表します。`Nobori Directory`の子要素として`Ressya Directory`を複数含むことができます。|

## Ressya Directory

1つの列車を表します。

`Ressya` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|Houkou|[Houkou](#houkou-property) (Property)|Required|列車の運転方向を表します。この項目は必須です。|
|Syubetsu|Unsigned Int (Property)|Optional|列車の列車種別インデックスを表します。|
|Ressyabangou|String (Property)|Optional|列車番号を表します。この項目は一意である必要はありません。|
|Ressyamei|String (Property)|Optional|列車名を表します。|
|Gosuu|String (Property)|Optional|列車の号数を表します。|
|EkiJikoku|[EkiJikoku](#ekijikoku-property) (Property)|Optional|列車の駅時刻一覧を表します。|
|RessyaTrack|[RessyaTrack](#ressyatrack-property) (Property)|Optional|列車の発着番線一覧を表します。|
|Bikou|String (Property)|Optional|列車の備考を表します。|
|OperationNumber|String (Property)|Optional|この列車に割り当てられた運用番号を表します。運用機能が有効で、運用番号が空でない場合のみ出力されます。|

### Houkou Property

列車の運転方向を表します。

`Houkou` Propertyは、以下のいずれかの値をとる。

- `Kudari`
- `Nobori`

### EkiJikoku Property

列車に含まれる駅時刻のリストを表します。

`EkiJikoku` Propertyはカンマ区切りの1次元配列の値として表されます。

以下のいずれかの形式を用いて駅時刻を指定します。

- ` ` (空文字) の場合 運行なし
- `{unsigned integer}` の場合 駅扱いのみ指定
- `{unsigned integer};{Jikoku}` の場合 駅扱い、発車時刻のみ指定
- `{unsigned integer};{Jikoku}/` の場合 駅扱い、到着時刻のみ指定
- `{unsigned integer};{Jikoku}/{Jikoku}` の場合 駅扱い、到着時刻、発車時刻を指定

### RessyaTrack Property

列車に含まれる駅時刻の番線リストを表します。

`RessyaTrack` Propertyはカンマ区切りの1次元配列の値として表されます。

以下のいずれかの形式を用いて発着番線を指定します。

- `{unsigned integer}` の場合 発着する番線のインデックスのみ指定
- `{unsigned integer};{unsigned integer}` の場合、発着する番線のインデックス、始終着駅の作業情報を指定
- `{unsigned integer};{unsigned integer}/{string}` の場合、発着する番線のインデックス、始終着駅の作業情報、作業情報の引数を指定
- `{unsigned integer};{unsigned integer}/{string}${jikoku}` の場合、発着する番線のインデックス、始終着駅の作業情報、作業情報の引数、入換発時刻を指定
- `{unsigned integer};{unsigned integer}/{string}${jikoku}/{jikoku}` の場合、発着する番線のインデックス、始終着駅の作業情報、作業情報の引数、入換発時刻、入換着時刻を指定

始終着駅の作業情報には、作業コード `3`（路線外始発終着）を指定できます。

- *`{unsigned integer};3/{unsigned integer}${jikoku}/{string}` の場合、発着する番線のインデックス、路線外始発終着を表す作業コード `3`、路線外発着駅名インデックス、路線外発着駅の発着時刻、運用番号（路線外始発時のみ）を指定*

## DispProp Directory

表示設定情報を表します。

`DispProp` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|JikokuhyouFont|[FontProp](#fontprop-property)\[8\] (Property)|Required|時刻表の列車時刻に使用されるフォント設定を表します。8要素に満たない場合はデフォルト値を代入します。|
|JikokuhyouVFont|[FontProp](#fontprop-property) (Property)|Optional|時刻表上の縦書き部分に使用されるフォント設定を表します。|
|DiaEkimeiFont|[FontProp](#fontprop-property)(Property)|Required|ダイヤグラム上の駅名表示に使用されるフォント設定を表します。|
|DiaJikokuFont|[FontProp](#fontprop-property) (Property)|Required|ダイヤグラム上の時刻表示に使用されるフォント設定を表します。|
|DiaRessyaFont|[FontProp](#fontprop-property) (Property)|Optional|ダイヤグラム上の列車表示に使用されるフォント設定を表します。|
|CommentFont|[FontProp](#fontprop-property) (Property)|Required|コメントに使用されるフォント設定を表します。|
|DiaMojiColor|[Color](#color-property) (Property)|Optional|ダイヤグラム上の文字表示に使用される文字色を表します。|
|DiaHaikeiColor|[Color](#color-property) (Property)|Optional|ダイヤグラムの背景表示に使用される色を表します。|
|DiaRessyaColor|[Color](#color-property) (Property)|Optional|ダイヤグラムの列車表示に使用される既定色を表します。(非推奨)|
|DiaJikuColor|[Color](#color-property) (Property)|Optional|ダイヤグラムの軸表示に表示される色を表します。|
|JikokuhyouBackColor|[Color](#color-property)\[4\] (Property)|Optional|時刻表上の背景色に使用する色設定を表します。4要素に満たない場合はデフォルト値を代入します。|
|StdOpeTimeLowerColor|[Color](#color-property)|Optional|基準運転時分より短いときの時刻表上の背景色を表します。|
|StdOpeTimeHigherColor|[Color](#color-property)|Optional|基準運転時分より長いときの時刻表上の背景色を表します。|
|StdOpeTimeUndefColor|[Color](#color-property)|Optional|基準運転時分が未定義のときの時刻表上の背景色を表します。|
|StdOpeTimeIllegalColor|[Color](#color-property)|Optional|基準運転時分が不正のときの時刻表上の背景色を表します。|
|EkimeiLength|Unsigned Int (Property)|Optional|ダイヤグラム上の駅名表示欄の桁数を表します。|
|JikokuhyouRessyaWidth|Unsigned Int (Property)|Optional|時刻表上での列車表示欄の桁数を表します。|
|DiaRessyajouhouHyoujiEkiOrderKudari|String (Property)|Optional|未使用|
|DiaRessyajouhouHyoujiEkiOrderNobori|String (Property)|Optional|未使用|
|AnySecondIncDec1|Unsigned Int (Property)|Optional|任意秒移動1の秒数を表します。|
|AnySecondIncDec2|Unsigned Int (Property)|Optional|任意秒移動2の秒数を表します。|
|DisplayRessyamei|Boolean (Property)|Optional|時刻表ビューにおける列車名（名称・号数）の表示の有無を表します。|
|*DisplayOuterTerminalEkimeiOriginSide*|Boolean (Property)|Optional|時刻表ビューの路線の起点側（下り列車の始発、上り列車の終着側）で路線外発着表示欄を表示するか否かを表します。|
|*DisplayOuterTerminalEkimeiTerminalSide*|Boolean (Property)|Optional|時刻表ビューの路線の終点側（下り列車の終着、上り列車の始発側）で路線外発着表示欄を表示するか否かを表します。|
|*DiagramDisplayOuterTerminal*|Integer (Property)|Optional|ダイヤグラムビューの在線表非表示駅における路線外発着の表示形式を表します。`0`は駅頭文字+運用番号、`1`は駅頭文字、`2`は運用番号、`3`は無しです。|

## Color Property

RGBからなる色情報を表します。アルファ値は扱いません。

8桁の16進数`00BBGGRR`形式でシリアル化されます。上位8ビットは常に`00`で、各色成分は`RR`・`GG`・`BB`の順に表します。

## FontProp Property

1つの書体にまつわる情報を表します。

`FontProp`では、1行でディレクトリを表現する形式が用いられる。具体的には、`{KEY}={VALUE}`方式のPropertyを複数表すため、`;`(セミコロン)を用いて連結している。KEYまたはVALUEに`;`が含まれていた場合の挙動は不明です。

`FontProp` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|PointTextHeight|Unsigned Int (Property)|Optional||
|LogicalunitTextHeight|Unsigned Int (Property)|Optional||
|LogicalunitCellHeight|Unsigned Int (Property)|Optional||
|Facename|String (Property)|Required|書体名を表す。空文字の場合エラーとなる。|
|Bold|Boolean (Property)|Optional||
|Itaric|Boolean (Property)|Optional||
|Underline|Boolean (Property)|Optional||
|StrikeOut|Boolean (Property)|Optional||
|Escapement|Unsigned Int (Property)|Optional||

## Jikoku Property

`0:00:00`からの経過時間をもって時刻を表すプロパティです。時、分、秒の3要素から構成されます。

`Jikoku` Propertyは、以下の文法によって時刻を表します。

```ebnf

Jikoku	::= TimeWithColon | TimeWithoutColon;

JikokuWithColon		::= Hour Colon Minute [Colon Second];
JikokuWithoutColon	::= Hour Minute [Second];

(* 「時」を表す部分 *)
Hour	::= Digit | Digit Digit | " " Digit;

(* 「分」を表す部分 *)
Minute	::= Digit Digit;

(* 「秒」を表す部分 *)
Second	::= Digit Digit;

(* 時刻表示に使用できる数字 *)
Digit	::= "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9";

Colon	::= ":";
```

## Boolean Property

真偽値を表します。

`Boolean` Propertyは以下のいずれかの値をとります。

- `1` true, 真
- (`1`以外の文字列) false, 偽
