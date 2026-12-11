# `OuDiaSecond.1.18` File Format

## Outline

- `RosenFileData`
	- `Rosen`
		- `Eki[]`
			- `OuterTerminal[]`
			- `CrossingCheckRule[]`
			- `EkiTrack2Cont`
				- `EkiTrack2[]`
		- `Ressyasyubetsu[]`
		- `Dia[]`
			- `Kudari`
				- `Ressya`
			- `Nobori`
				- `Ressya`
			- `OperationTable[]`
				- `OTRessya[]`
	- `DispProp`
	- `WindowPlacement`
		- `ChildWindow[]`

`OuDiaSecond.1.18` 形式は、 `OuPropertiesText`記法を用いてダイヤグラムの各要素をシリアル化します。

## `OuDiaSecond.1.17` 形式からの変更点

- `/FileType` が `OuDiaSecond.1.17` から `OuDiaSecond.1.18` に変更されました。
- `Ressya` Directoryに、駅順付きの `OperationNumber{駅順}` Propertyが追加されました。
- `Dia` Directoryに `OperationTable` Directoryが追加され、運用番号ごとの運用表データが保存されるようになりました。
- `OperationTable` Directoryの子要素として `OTRessya` Directoryが追加されました。
- これらの追加項目は、運用機能が通常モードの場合のみ出力されます。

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
|WindowPlacement|[WindowPlacement](#windowplacement-directory) (Directory)|Optional|路線ペイン幅と子ウィンドウ配置を保存します。|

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
|EnableOperation|Integer (Property)|Optional|運用機能の動作モードを表します。`0`は無効、`1`は簡易モード、`2`は通常モードです。`0`以外の場合に出力されます。|
|KudariDiaAlias|String (Property)|Optional|下り時刻表の別名を表します。|
|NoboriDiaAlias|String (Property)|Optional|上り時刻表の別名を表します。|
|Comment|String (Property)|Optional|自由に記述できるコメントを表します。|
|OperationNumberReverse|Boolean (Property)|Optional|「下り⇔上りの折り返しで運用番号を反転させる」設定が有効なことを表します。`1`の場合のみ出力されます。|
|OperationCrossKitenJikoku|Boolean (Property)|Optional|「ダイヤグラム起点時刻を挟んで運用を接続する」設定が有効なことを表します。`1`の場合のみ出力されます。|
|KijunDiaIndex|Integer (Property)|Optional|基準運転時分の比較に用いるダイヤのインデックスを表します。|
|DisableHiddenSyubetsu|Boolean (Property)|Optional|隠し種別機能が無効状態であることを示します。`1`の場合のみ出力されます。|

## Eki Directory

1つの駅(停車場、停留場、信号場等)を表します。

`Eki` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|Ekimei|String (Property)|Optional|駅名を表します。また、空文字を認めます。|
|EkimeiJikokuRyaku|String (Property)|Optional|時刻表ビューにおける駅名略称を表します。始発・終着駅名欄に用います。|
|EkimeiDiaRyaku|String (Property)|Optional|運用一覧図で用いる駅名略称を表します。空の場合は駅名の頭文字で代用します。|
|Ekijikokukeisiki|[Ekijikokukeisiki](#ekijikokukeisiki-property) (Property)|Optional|時刻表での駅時刻の表示形式を表します。|
|Ekikibo|[Ekikibo](#ekikibo-property) (Property)|Optional|時刻表やダイヤグラムでの規模による駅表示形式を表します。|
|DiagramRessyajouhouHyoujiKudari|[DiagramRessyajouhouHyouji](#diagramressyajouhouhyouji-property) (Property)|Optional|(不明)|
|DiagramRessyajouhouHyoujiNobori|[DiagramRessyajouhouHyouji](#diagramressyajouhouhyouji-property) (Property)|Optional|(不明)|
|DownMain|Unsigned Int (Property)|Optional|下り本線の番線インデックスを表します。0始まりです。|
|UpMain|Unsigned Int (Property)|Optional|上り本線の番線インデックスを表します。0始まりです。|
|BrunchCoreEkiIndex|Unsigned Int(Property)|Optional|分岐駅のインデックスを表します。|
|BrunchOpposite|Boolean (Property)|Optional|分岐駅設定における反転駅設定の有効無効を表します。|
|LoopOriginEkiIndex|Unsigned Int (Property)|Optional|環状設定駅のインデックスを表します。|
|LoopOpposite|Boolean (Property)|Optional|環状線設定における反転駅設定の有効無効を表します。|
|JikokuhyouTrackDisplayKudari|Boolean (Property)|Optional|下り時刻表上において番線を表示するかどうかを表します。|
|JikokuhyouTrackDisplayNobori|Boolean (Property)|Optional|上り時刻表上において番線を表示するかどうかを表します。|
|JikokuhyouTrackOmit|Boolean (Property)|Optional|時刻表ビューで番線編集モードがONの時に、この駅の番線欄表示を省略するか否かを表します。`1`の場合のみ出力されます。|
|DiagramTrackDisplay|Boolean (Property)|Optional|ダイヤグラム上に番線毎の在線表を表示するかどうかを表します。|
|DiagramTrackOmit|Integer[] (Property)|Optional|在線表で番線ごとの表示を省略する設定をカンマ区切りで表します。`1`が省略、`0`が表示です。|
|DiagramColorNextEki|Integer (Property)|Optional|ダイヤグラムビューにおける次駅までの背景色設定を表します。`0`は基本色、`1`〜`4`は個別色1〜4を使用します。|
|EkiTrack2Cont|[EkiTrack2Cont](#ekitrack2cont-directory) (Directory)|Optional|駅に所属する番線一覧を表します。|
|OuterTerminal|[OuterTerminal](#outerterminal-directory)\[\] (Directory)|Optional|路線外発着駅を表します。この要素は複数含むことができます。|
|NextEkiDistance|Integer (Property)|Optional|この駅から次駅までの駅間距離を秒相当で表します。`0`〜`7200`の値をとり、`0`は無効を意味します。|
|JikokuhyouOperationOrigin|Integer (Property)|Optional|始発側（下り前・上り後）の前後作業欄数を指定します。`0`〜`3`の値をとり、`0`の場合は出力されません。|
|JikokuhyouOperationTerminal|Integer (Property)|Optional|終着側（下り後・上り前）の前後作業欄数を指定します。`0`〜`3`の値をとり、`0`の場合は出力されません。|
|JikokuhyouOperationOriginDownBeforeUpAfter|Boolean (Property)|Optional|起点側作業（下り前・上り後）に、下り増結前・上り解結後の作業欄を表示する設定です。`1`の場合のみ出力されます。|
|JikokuhyouOperationOriginDownAfterUpBefore|Boolean (Property)|Optional|起点側作業（下り前・上り後）に、下り解結後・上り増結前の作業欄を表示する設定です。`1`の場合のみ出力されます。|
|JikokuhyouOperationTerminalDownBeforeUpAfter|Boolean (Property)|Optional|終点側作業（下り後・上り前）に、下り増結前・上り解結後の作業欄を表示する設定です。`1`の場合のみ出力されます。|
|JikokuhyouOperationTerminalDownAfterUpBefore|Boolean (Property)|Optional|終点側作業（下り後・上り前）に、下り解結後・上り増結前の作業欄を表示する設定です。`1`の場合のみ出力されます。|
|JikokuhyouJikokuDisplayKudari|Integer[] (Property)|Optional|カスタマイズ時刻表における下り時刻表欄の表示設定です。カンマ区切りで着時刻、発時刻の順に`0`または`1`を指定します。|
|JikokuhyouJikokuDisplayNobori|Integer[] (Property)|Optional|カスタマイズ時刻表における上り時刻表欄の表示設定です。カンマ区切りで着時刻、発時刻の順に`0`または`1`を指定します。|
|JikokuhyouOuterDisplayKudari|Integer[] (Property)|Optional|下り時刻表の路線外発着表示欄の表示設定です。カンマ区切りで路線外始発、路線外終着の表示有無を`0`または`1`で指定します。|
|JikokuhyouOuterDisplayNobori|Integer[] (Property)|Optional|上り時刻表の路線外発着表示欄の表示設定です。カンマ区切りで路線外始発、路線外終着の表示有無を`0`または`1`で指定します。|
|JikokuhyouSyubetsuChangeDisplayKudari|Integer[] (Property)|Optional|カスタマイズ時刻表における下りの種別変更等情報欄の表示設定です。列車番号、運用番号、種別、列車名、運用番号段数の順に指定します。値域は`0`〜`3`、`0`〜`4`、`0`〜`3`、`0`〜`3`、`1`〜`5`です。|
|JikokuhyouSyubetsuChangeDisplayNobori|Integer[] (Property)|Optional|カスタマイズ時刻表における上りの種別変更等情報欄の表示設定です。列車番号、運用番号、種別、列車名、運用番号段数の順に指定します。値域は`0`〜`3`、`0`〜`4`、`0`〜`3`、`0`〜`3`、`1`〜`5`です。|
|JikokuhyouPrevSyubetsuChangeDisplayKudari|Integer[] (Property)|Optional|カスタマイズ時刻表における下りの前列車の列車情報欄の表示設定です。列車番号、運用番号、種別、列車名、運用番号段数の順に指定します。値域は`0`〜`3`、`0`〜`4`、`0`〜`3`、`0`〜`3`、`1`〜`5`です。|
|JikokuhyouPrevSyubetsuChangeDisplayNobori|Integer[] (Property)|Optional|カスタマイズ時刻表における上りの前列車の列車情報欄の表示設定です。列車番号、運用番号、種別、列車名、運用番号段数の順に指定します。値域は`0`〜`3`、`0`〜`4`、`0`〜`3`、`0`〜`3`、`1`〜`5`です。|
|JikokuhyouNyuusenJikokuDisplayKudari|Boolean (Property)|Optional|カスタマイズ時刻表における下りの入線時刻欄を表示する設定です。`1`の場合のみ出力されます。|
|JikokuhyouNyuusenJikokuDisplayNobori|Boolean (Property)|Optional|カスタマイズ時刻表における上りの入線時刻欄を表示する設定です。`1`の場合のみ出力されます。|
|OperationTableDisplayJikoku|Boolean (Property)|Optional|この駅の時刻を運用表に表示するかどうかを表します。`1`の場合のみ出力されます。|
|CrossingCheckRule|[CrossingCheckRule](#crossingcheckrule-directory)\[\] (Directory)|Optional|交差支障チェックルールを表します。この要素は複数含むことができます。|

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
|TrackNoboriRyakusyou|String (Property)|Optional|上り方向で使用する番線略称を表します。|

## OuterTerminal Directory

路線外発着駅を表します。

`OuterTerminal` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|OuterTerminalEkimei|String (Property)|Optional|路線外発着駅名を表します。|
|OuterTerminalJikokuRyaku|String (Property)|Optional|路線外発着駅名の時刻表ビュー用略称を表します。路線外始発・終着駅欄および始発・終着作業欄に用います。|
|OuterTerminalDiaRyaku|String (Property)|Optional|路線外発着駅名のダイヤグラム用略称を表します。|

## CrossingCheckRule Directory

1つの交差支障チェックルールを表します。

`CrossingCheckRule` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|Caption|String (Property)|Required|ルール名を表します。空文字は保存できません。|
|Enable|Boolean (Property)|Optional|ルールを有効にするかを表します。`0`が無効、`1`が有効です。|
|HeadwaySecond|Integer (Property)|Optional|運転時隔の上限を秒で表します。`1`〜`7200`の値をとり、下限は `HeadwaySecondMinimum` で指定します。|
|HeadwaySecondMinimum|Integer (Property)|Optional|許容する運転時隔の下限値を秒で表します。`-7200`〜`7199`の値をとります。|
|BeforeFromTrackContentCont|String (Property)|Optional|前動作の移動元番線を表します。表記は [TrackContentCont Property](#trackcontentcont-property) を参照してください。|
|BeforeToTrackContentCont|String (Property)|Optional|前動作の移動先番線を表します。表記は [TrackContentCont Property](#trackcontentcont-property) を参照してください。|
|BeforeIsArrival|Boolean (Property)|Optional|前動作が着時刻か発時刻かを表します。`0`が出発時刻、`1`が到着時刻です。|
|BeforeIsTsuuka|Boolean (Property)|Optional|前動作が停車か通過かを表します。`0`が停車、`1`が通過です。|
|AfterFromTrackContentCont|String (Property)|Optional|後動作の移動元番線を表します。表記は [TrackContentCont Property](#trackcontentcont-property) を参照してください。|
|AfterToTrackContentCont|String (Property)|Optional|後動作の移動先番線を表します。表記は [TrackContentCont Property](#trackcontentcont-property) を参照してください。|
|AfterIsArrival|Boolean (Property)|Optional|後動作が着時刻か発時刻かを表します。`0`が出発時刻、`1`が到着時刻です。|
|AfterIsTsuuka|Boolean (Property)|Optional|後動作が停車か通過かを表します。`0`が停車、`1`が通過です。|

### TrackContentCont Property

`BeforeFromTrackContentCont` / `BeforeToTrackContentCont` / `AfterFromTrackContentCont` / `AfterToTrackContentCont` は、移動元・移動先の番線条件を表します。`From` が移動元、`To` が移動先です。

値は `[0-3]$[0-];…` の形式で、各要素は番線種別とインデックスを `$` で区切り、複数指定する場合はセミコロンで区切ります。

- 番線種別 `0`: 番線。インデックスは駅設定での並び順（上から0,1,…）を表します。
- 番線種別 `1`: 駅到着/出発（起点側）。インデックスは駅番号（駅設定で左端に表示される番号）を表します。
- 番線種別 `2`: 駅到着/出発（終点側）。インデックスは駅番号を表します。
- 番線種別 `3`: 路線外発着駅。インデックスは駅設定での路線外発着駅の並び順（上から0,1,…）を表します。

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
|ParentSyubetsuIndex|Unsigned Int (Property)|Optional|親種別機能が有効な場合の、対象種別のインデックスを表します。|
|Hidden|Boolean (Property)|Optional|隠し種別であることを示します。`1`の場合のみ出力されます。|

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
|PatternDiagramPreviewEnable|Boolean (Property)|Optional|パターンダイヤプレビューが有効であることを示します。`1`の場合のみ出力されます。|
|PatternDiagramPreviewCycleSecond|Integer (Property)|Optional|パターンダイヤプレビュー機能の、1サイクルの秒数を示します。`60`〜`10800`の値をとります。|
|*OperationTable*|[OperationTable](#operationtable-directory)\[\] (Directory)|Optional|運用番号ごとの運用表データです。複数指定できます。|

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
|Bikou|String (Property)|Optional|列車の備考を表します。|
|Operation{駅順}A / Operation{駅順}B|String (Property)|Optional|各駅の作業後（A）・作業前（B）の作業列です。値は作業のカンマ区切り列で、作業種別・引数を`/`と`$`で区切ります。|
|Canceled|Boolean (Property)|Optional|列車が運休扱いであることを示します。`1`の場合のみ出力されます。|
|*OperationNumber{駅順}*|String (Property)|Optional|その駅順の駅を発車した時点での運用番号を表します。`{駅順}`は方向別の駅順（0〜駅数-1）です。列車の有効始発駅および運用番号が変わった駅に出力され、運用番号が複数個の場合はセミコロンで区切ります。運用機能が通常モードの場合のみ出力されます。|

### Houkou Property

列車の運転方向を表します。

`Houkou` Propertyは、以下のいずれかの値をとる。

- `Kudari`
- `Nobori`

### EkiJikoku Property

列車に含まれる駅時刻のリストを表します。

`EkiJikoku` Propertyはカンマ区切りの1次元配列の値として表されます。

駅扱いを表す第1要素は `0`〜`2` の値をとり、`1`は停車、`2`は通過を表します。`0`は運行なしを表し、通常は駅時刻全体を空文字として出力します。経由なしを表す値は廃止されました。時刻部分の後ろに `$` 区切りで発着番線を表す値を追加できます。

以下のいずれかの形式を用いて駅時刻を指定します。

- ` ` (空文字) の場合 運行なし
- `{unsigned integer}` の場合 駅扱いのみ指定
- `{unsigned integer};{Jikoku}` の場合 駅扱い、発車時刻のみ指定
- `{unsigned integer};{Jikoku}/` の場合 駅扱い、到着時刻のみ指定
- `{unsigned integer};{Jikoku}/{Jikoku}` の場合 駅扱い、到着時刻、発車時刻を指定
- 上記の末尾に `${unsigned integer}` を付けた場合、発着番線インデックスを指定

発着番線は 0〜(番線数-1) の個別指定で、`0` が主本線を意味する扱いはありません。

### Operation{駅順}A/B Property

駅作業は、各駅の前後作業別に `Operation{駅順}A`（作業後）・`Operation{駅順}B`（作業前）Propertyとして保存されます。`{駅順}`は方向別の駅順（0〜駅数-1）です。増結編成前作業・解結編成後作業は、元の作業名の後に `.` と元の作業の順番（0始まり）を加え、さらに `B` または `A` を付けた Property に保存されます。

値は作業をカンマで区切った列で、各作業は作業コードと `/`、`$` で区切った引数から構成されます。

- `0/{trackIndex}${hatsuJikoku}/{chakuJikoku}${0|1}` の場合、入換を表す作業コード `0`、入換番線、入換発時刻、入換着時刻、入換時刻を当駅着時刻（発時刻）にする設定の有効無効を指定します。
- `1/{0|1}${jikoku}` の場合、増結を表す作業コード `1`、増結位置、増結時刻を指定します。
- `2/{0-2}${1-10}/{jikoku}` の場合、解結を表す作業コード `2`、解結位置、解結編成数、解結時刻を指定します。
- `3/{hhmmss}${string}/{string};{string};…` の場合、出区入区を表す作業コード `3`、出区・入区時刻、入出区連携コード、運用番号を指定します。運用番号は出区の場合のみで、複数個の場合はセミコロンで区切ります。
- `4/{unsigned integer}${jikoku}/{jikoku}${string}/{string};{string};…` の場合、路線外始発終着を表す作業コード `4`、路線外始発終着駅名インデックス、路線外始発駅発時刻または当駅発時刻、当駅着時刻または路線外終着駅着時刻、入出区連携コード、運用番号を指定します。運用番号は路線外始発の場合のみで、複数個の場合はセミコロンで区切ります。
- `5/{hhmmss}${string};{string};…` の場合、前列車接続を表す作業コード `5`、起点終点時刻、仮運用番号を指定します。仮運用番号は複数個の場合セミコロンで区切ります。
- `5/{hhmmss}${0-3}` の場合、次列車接続を表す作業コード `5`、起点終点時刻、次列車接続タイプを指定します。
- `6/{string};{string};…` の場合、運用番号変更を表す作業コード `6`、変更後の運用番号を指定します。運用番号は複数個の場合はセミコロンで区切ります。
- `6/` のように運用番号が空の場合、運用番号順反転を意味します。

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
|OperationTableFont|[FontProp](#fontprop-property) (Property)|Optional|運用表・運用一覧表・運用一覧図における基本フォントを表します。|
|AllOperationTableJikokuFont|[FontProp](#fontprop-property) (Property)|Optional|運用一覧図において始発・終着駅の分を表示するときのフォントを表します。|
|CommentFont|[FontProp](#fontprop-property) (Property)|Required|コメントに使用されるフォント設定を表します。|
|DiaMojiColor|[Color](#color-property) (Property)|Optional|ダイヤグラム上の文字表示に使用される文字色を表します。|
|DiaBackColor|[Color](#color-property)\[5\] (Property)|Optional|ダイヤグラムビューにおける背景色を5要素の色配列で表します。旧キー`DiaHaikeiColor`から名称が変更されました。|
|DiaRessyaColor|[Color](#color-property) (Property)|Optional|ダイヤグラムの列車表示に使用される既定色を表します。(非推奨)|
|DiaJikuColor|[Color](#color-property) (Property)|Optional|ダイヤグラムの軸表示に表示される色を表します。|
|JikokuhyouBackColor|[Color](#color-property)\[4\] (Property)|Optional|時刻表上の背景色に使用する色設定を表します。4要素に満たない場合はデフォルト値を代入します。|
|StdOpeTimeLowerColor|[Color](#color-property)|Optional|基準運転時分より短いときの時刻表上の背景色を表します。|
|StdOpeTimeHigherColor|[Color](#color-property)|Optional|基準運転時分より長いときの時刻表上の背景色を表します。|
|StdOpeTimeUndefColor|[Color](#color-property)|Optional|基準運転時分が未定義のときの時刻表上の背景色を表します。|
|StdOpeTimeIllegalColor|[Color](#color-property)|Optional|基準運転時分が不正のときの時刻表上の背景色を表します。|
|OperationStringColor|[Color](#color-property) (Property)|Optional|運用表・運用一覧表・運用一覧図における文字色を表します。|
|OperationGridColor|[Color](#color-property) (Property)|Optional|運用表・運用一覧表・運用一覧図における枠線色を表します。運用一覧図の時刻縦線は除きます。|
|EkimeiLength|Unsigned Int (Property)|Optional|ダイヤグラム上の駅名表示欄の桁数を表します。|
|JikokuhyouRessyaWidth|Unsigned Int (Property)|Optional|時刻表上での列車表示欄の桁数を表します。|
|DiaRessyajouhouHyoujiEkiOrderKudari|String (Property)|Optional|未使用|
|DiaRessyajouhouHyoujiEkiOrderNobori|String (Property)|Optional|未使用|
|AnySecondIncDec1|Unsigned Int (Property)|Optional|任意秒移動1の秒数を表します。|
|AnySecondIncDec2|Unsigned Int (Property)|Optional|任意秒移動2の秒数を表します。|
|DisplayRessyamei|Boolean (Property)|Optional|時刻表ビューにおける列車名（名称・号数）の表示の有無を表します。|
|DisplayOuterTerminalEkimeiOriginSide|Boolean (Property)|Optional|時刻表ビューの路線の起点側（下り列車の始発、上り列車の終着側）で路線外発着表示欄を表示するか否かを表します。|
|DisplayOuterTerminalEkimeiTerminalSide|Boolean (Property)|Optional|時刻表ビューの路線の終点側（下り列車の終着、上り列車の始発側）で路線外発着表示欄を表示するか否かを表します。|
|DiagramDisplayOuterTerminal|Integer (Property)|Optional|ダイヤグラムビューの在線表非表示駅における路線外発着の表示形式を表します。`0`は駅頭文字+運用番号、`1`は駅頭文字、`2`は運用番号、`3`は無しです。|
|SecondRoundChaku|Integer (Property)|Optional|秒単位表示OFF時の着時刻の秒の処理方法を表します。`0`は切り捨て、`1`は30秒以上切り上げ、`2`は切り上げです。|
|SecondRoundHatsu|Integer (Property)|Optional|秒単位表示OFF時の発時刻の秒の処理方法を表します。`0`は切り捨て、`1`は30秒以上切り上げ、`2`は切り上げです。|
|Display2400|Boolean (Property)|Optional|着時刻が0時0分のときに24時0分表記を行うかどうかを表します。`1`が有効、`0`が無効です。|
|OperationNumberRows|Unsigned Int (Property)|Optional|（カスタマイズ）時刻表ビューにおける運用番号欄の段数を表します。`1`〜`5`の値をとります。|
|DisplayInOutLinkCode|Boolean (Property)|Optional|時刻表ビューの始発駅・終着駅作業欄および前作業・後作業欄の増結編成前作業欄・解結編成後作業欄における入出区連携コード欄を表示するか否かを表します。|

## WindowPlacement Directory

ウィンドウ配置情報を表します。

`WindowPlacement` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|RosenViewWidth|Integer (Property)|Optional|路線ペインの幅を表します。|
|ChildWindow|[ChildWindow](#childwindow-directory)\[\] (Directory)|Optional|子ウィンドウの配置情報です。複数指定できます。|

## ChildWindow Directory

1つの子ウィンドウの配置情報を表します。

`ChildWindow` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|WindowType|Integer (Property)|Optional|ウィンドウ種別を表すコードです。`0`〜`6`の値をとります。|
|DiaIndex|Integer (Property)|Optional|対象ダイヤのインデックスです。路線ビューの最上位にあるものが0です。|
|XPos|Integer (Property)|Optional|ウィンドウ左位置です。|
|YPos|Integer (Property)|Optional|ウィンドウ上位置です。|
|XSize|Integer (Property)|Optional|ウィンドウ幅です。|
|YSize|Integer (Property)|Optional|ウィンドウ高さです。|

`WindowType` は以下のいずれかの値をとります。

- `0`: 下り時刻表
- `1`: 上り時刻表
- `2`: ダイヤグラム
- `3`: 下りカスタマイズ時刻表
- `4`: 上りカスタマイズ時刻表
- `5`: 運用一覧表
- `6`: 運用一覧図

## OperationTable Directory

1つの運用番号に対する運用表データを表します。

`OperationTable` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|OTOperationNumber|String (Property)|Optional|この運用表の運用番号を表します。|
|OTRessya|[OTRessya](#otressya-directory)\[\] (Directory)|Optional|運用に含まれる列車情報です。複数指定できます。|

## OTRessya Directory

運用表内の1つの列車情報を表します。

`OTRessya` Directoryには、以下の要素が含まれます。

|Key|Type|Required|概要|
|---|---|---|---|
|OTHoukou|[Houkou](#houkou-property) (Property)|Optional|列車の方向です。`Kudari`または`Nobori`を指定します。|
|OTRessyaIndex|Integer (Property)|Optional|方向別列車一覧内の列車インデックスです。0始まりで、`0`〜(各ダイヤ内の列車本数-1)の値をとります。|
|SihatsuEkiOrder|Integer (Property)|Optional|この運用番号が、この列車のどの駅から運行を始めているかを示します。駅順は方向別です。基本は列車の始発駅と同値ですが、増結の場合は列車の途中駅になることもあります。|
|BeforeType|[BeforeAfterType](#beforeaftertype-property) (Property)|Optional|この運用番号がこの列車の始発側でどの作業なのか、あるいは前列車との関係はどうなのかを示します。|
|OuterShihatsuekiIndex|Integer (Property)|Optional|路線外始発駅のインデックスです。`BeforeType`が`BeforeAfterType_Outer`の場合のみ出力されます。|
|OuterShihatsuJikoku|[Jikoku](#jikoku-property) (Property)|Optional|路線外始発駅の発時刻です。`BeforeType`が`BeforeAfterType_Outer`の場合のみ出力されます。|
|ChakuJikoku|[Jikoku](#jikoku-property) (Property)|Optional|データ上の始発駅の着時刻です。`BeforeType`が`BeforeAfterType_Outer`の場合のみ出力されます。|
|SyuuchakuEkiOrder|Integer (Property)|Optional|この運用番号が、この列車のどの駅で運行を終えているかを示します。駅順は方向別です。基本は列車の終着駅と同値ですが、解結の場合は列車の途中駅になることもあります。|
|AfterType|[BeforeAfterType](#beforeaftertype-property) (Property)|Optional|この運用番号がこの列車の終着側でどの作業なのか、あるいは次列車との関係はどうなのかを示します。|
|OuterShuchakuekiIndex|Integer (Property)|Optional|路線外終着駅のインデックスです。`AfterType`が`BeforeAfterType_Outer`の場合のみ出力されます。|
|HatsuJikoku|[Jikoku](#jikoku-property) (Property)|Optional|データ上の終着駅の発時刻です。`AfterType`が`BeforeAfterType_Outer`の場合のみ出力されます。|
|OuterShuchakuJikoku|[Jikoku](#jikoku-property) (Property)|Optional|路線外終着駅の着時刻です。`AfterType`が`BeforeAfterType_Outer`の場合のみ出力されます。|

運用表ビューでは、`BeforeAfterType_PropertySame`でつながっている2列車は1行にまとめて表示されますが、運用表データ出力においては別々に出力されます。

### BeforeAfterType Property

`BeforeType` / `AfterType` Propertyは、以下のいずれかの値をとります。

- `BeforeAfterType_Unrelated`: 前後列車との接続タイプが「別列車」であること、もしくは接続相手がいないことを示します。
- `BeforeAfterType_ClassChange`: 前後列車との接続タイプが「種別変更」であることを示します。
- `BeforeAfterType_PropertyChange`: 前後列車との接続タイプが「列車情報変更」であることを示します。
- `BeforeAfterType_PropertySame`: 前後列車との接続タイプが「同一列車」であることを示します。
- `BeforeAfterType_OutIn`: 「出区」「入区」であることを示します。
- `BeforeAfterType_Outer`: 「路線外始発」「路線外終着」であることを示します。
- `BeforeAfterType_OperationNumberChange`: 「運用番号変更」であることを示します。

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
