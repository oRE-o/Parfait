use super::Command;
use crate::ui_text::search_text;

impl Command {
    /// Alternative names are search terms only. Bindings and menu labels stay stable.
    pub(crate) fn matches_search(self, query: &str) -> bool {
        query.is_empty()
            || search_text(crate::menus::menu_label(self)).contains(query)
            || search_text(self.label()).contains(query)
            || self.search_terms().iter().any(|term| term.contains(query))
    }

    // Lowercase without spaces, matching the normalized query.
    fn search_terms(self) -> &'static [&'static str] {
        use Command::*;
        match self {
            About => &[
                "버전정보",
                "문제보고",
                "시스템정보",
                "systeminfo",
                "version",
                "bugreport",
            ],
            ShowCommandBar => &[
                "툴바",
                "도구모음",
                "상단바",
                "커맨드바숨기기",
                "toolbar",
                "hidecommandbar",
            ],
            TransformLauncher => &["변형확인", "변형도구모음", "transformbar"],
            SelectionEdges => &[
                "marchingants",
                "selectionboundary",
                "hideselectionedges",
                "선택경계",
                "선택윤곽",
                "점선숨기기",
                "선택테두리",
            ],
            OpenProject => &[
                "openfile",
                "openimage",
                "파일열기",
                "이미지열기",
                "openpng",
                "openjpg",
                "openjpeg",
                "openbmp",
                "opentiff",
                "opentga",
                "opentarga",
                "openwebp",
                "openpsd",
                "openora",
                "openkra",
                "ora열기",
                "kra열기",
                "png열기",
                "jpg열기",
                "jpeg열기",
                "bmp열기",
                "tiff열기",
                "tif열기",
                "tga열기",
                "targa열기",
                "webp열기",
                "psd열기",
            ],
            DefineBrush => &[
                "definebrushpreset",
                "brushfromselection",
                "brushfromlayer",
                "createbrush",
                "makebrush",
                "선택영역으로브러시",
                "선택범위로브러시",
                "브러시사전설정정의",
                "브러시정의",
                "브러쉬만들기",
                "브러시끝등록",
                "소재등록",
            ],
            ExportBrushSet => &[
                "exportbrushzip",
                "savebrushset",
                "brushpack",
                "브러시세트저장",
                "브러쉬묶음내보내기",
                "브러시일괄저장",
                "zip내보내기",
            ],
            ExportBrush => &[
                "exportbrushtip",
                "exportbrushes",
                "exportgbr",
                "exportpbrush",
                "exportpngbrush",
                "tipmask",
                "brushmask",
                "savebrush",
                "브러시끝내보내기",
                "브러시내보내기",
                "브러쉬내보내기",
                "브러시마스크",
                "브러시저장",
                "png마스크",
                "gbr내보내기",
                "브러시공유",
            ],
            ImportBrushes => &[
                "importbrushes",
                "loadbrushes",
                "loadbrushpresets",
                "importsubtool",
                "importabr",
                "orabrush",
                "oratip",
                "ora통합이미지",
                "ora브러시",
                "오픈래스터브러시",
                "krabrush",
                "kratip",
                "kra통합이미지",
                "kra브러시",
                "psdbrush",
                "psdtip",
                "psd브러시",
                "psd통합이미지",
                "importgbr",
                "importgih",
                "importpat",
                ".pat",
                "gimppattern",
                "gimppat",
                "pat가져오기",
                "김프패턴",
                "패턴브러시",
                "importbundle",
                "importbrushzip",
                ".zip",
                "브러시묶음가져오기",
                "압축브러시",
                "importpbrush",
                ".abr",
                ".gbr",
                ".gih",
                ".bundle",
                ".pbrush",
                "photoshopbrushes",
                "gimpbrushes",
                "kritabrushes",
                "kritabundle",
                "imagebrush",
                "imagetip",
                "pngbrush",
                "브러시가져오기",
                "브러쉬가져오기",
                "보조도구가져오기",
                "브러시불러오기",
                "브러쉬불러오기",
                "브러시끝가져오기",
                "브러시프리셋가져오기",
                "포토샵브러시",
                "이미지브러시",
                "abr가져오기",
                "gbr가져오기",
                "gih가져오기",
                "크리타브러시",
            ],
            PreferencePresets => &[
                "settingspresets",
                "preferenceprofiles",
                "settingsprofiles",
                "savepreferences",
                "loadpreferences",
                "환경설정저장",
                "환경설정불러오기",
                "설정프로필",
                "설정전환",
            ],
            ShortcutPresets => &[
                "keyboardpresets",
                "keymap",
                "shortcutprofiles",
                "importshortcuts",
                "exportshortcuts",
                ".pkeys",
                "단축키저장",
                "단축키불러오기",
                "단축키가져오기",
                "단축키내보내기",
                "단축키전환",
                "키맵",
            ],
            ToolKeyPresets => &[
                "toolkeypresets",
                "toolshortcuts",
                "clipstudiopaintshortcuts",
                "cspshortcuts",
                "photoshopshortcuts",
                "도구단축키",
                "키배치프리셋",
                "클튜단축키",
                "클립스튜디오단축키",
                "포토샵단축키",
                "csp단축키",
                "photoshop단축키",
            ],
            ImportImage => &[
                "importimage",
                "openasnewimage",
                "이미지가져오기",
                "그림가져오기",
                "importpng",
                "importjpg",
                "importjpeg",
                "importbmp",
                "importtiff",
                "importtga",
                "importtarga",
                "importwebp",
                "importkra",
                "importora",
                "kra가져오기",
                "ora가져오기",
                "png가져오기",
                "jpg가져오기",
                "jpeg가져오기",
                "bmp가져오기",
                "tiff가져오기",
                "tif가져오기",
                "tga가져오기",
                "targa가져오기",
                "webp가져오기",
            ],
            ImportImageLayer => &[
                "openaslayer",
                "importaslayer",
                "importimageaslayer",
                "레이어로가져오기",
                "레이어로열기",
            ],
            PlaceImageLayer => &[
                "placeimage",
                "placeembedded",
                "placelayer",
                "레이어배치",
                "이미지배치",
                "위치지정",
                "포함가져오기",
            ],
            SaveCopyBmp => &[
                "saveacopybmp",
                "saveduplicatebmp",
                "복제저장bmp",
                "사본저장bmp",
                "bmp사본저장",
            ],
            SaveCopyTiff => &[
                "saveacopytiff",
                "saveduplicatetiff",
                "복제저장tiff",
                "사본저장tiff",
                "tiff사본저장",
                "saveacopytif",
                "saveduplicatetif",
                "복제저장tif",
                "사본저장tif",
                "tif사본저장",
            ],
            SaveCopyTarga => &[
                "saveacopytarga",
                "saveduplicatetarga",
                "복제저장targa",
                "사본저장targa",
                "targa사본저장",
                "saveacopytga",
                "saveduplicatetga",
                "복제저장tga",
                "사본저장tga",
                "tga사본저장",
            ],
            SaveCopyWebP => &[
                "saveacopywebp",
                "saveduplicatewebp",
                "복제저장webp",
                "사본저장webp",
                "webp사본저장",
            ],
            ExportBmp => &[
                "exportbmp",
                "exportsinglelayerbmp",
                "통합내보내기bmp",
                "bmp내보내기",
            ],
            ExportTiff => &[
                "exporttiff",
                "exportsinglelayertiff",
                "통합내보내기tiff",
                "tiff내보내기",
                "exporttif",
                "exportsinglelayertif",
                "통합내보내기tif",
                "tif내보내기",
            ],
            ExportTarga => &[
                "exporttarga",
                "exportsinglelayertarga",
                "통합내보내기targa",
                "targa내보내기",
                "exporttga",
                "exportsinglelayertga",
                "통합내보내기tga",
                "tga내보내기",
            ],
            ExportWebP => &[
                "exportwebp",
                "exportsinglelayerwebp",
                "통합내보내기webp",
                "webp내보내기",
            ],
            SaveCopyProject => &[
                "saveacopyparfait",
                "saveacopyproject",
                "saveduplicateproject",
                "saveprojectcopy",
                "duplicateproject",
                "saveasacopy",
                "복제저장parfait",
                "복제저장프로젝트",
                "작업파일복제저장",
                "사본저장프로젝트",
                "프로젝트사본저장",
                "작업파일사본",
            ],
            SaveCopyPng => &[
                "saveacopypng",
                "saveasacopypng",
                "saveduplicatepng",
                "savepngcopy",
                "pngcopy",
                "복제저장png",
                "사본저장png",
                "png사본저장",
                "png저장",
            ],
            SaveCopyJpeg => &[
                "saveacopyjpeg",
                "saveacopyjpg",
                "saveasacopyjpeg",
                "saveduplicatejpeg",
                "savejpegcopy",
                "jpegcopy",
                "jpgcopy",
                "복제저장jpeg",
                "사본저장jpeg",
                "jpeg사본저장",
                "jpg복제저장",
                "jpg저장",
                "jpeg저장",
            ],
            ExportPsd => &[
                "saveacopypsd",
                "saveduplicatepsd",
                "복제저장psd",
                "사본저장psd",
                "psd사본저장",
            ],
            SaveAs => &["다른이름으로저장", "saveas"],
            ExportJpeg => &["exportjpeg", "exportjpg", "jpg내보내기"],
            EditPreferences => {
                &["preferences", "settings", "기본설정", "환경설정"]
            }
            EditModifierSettings => &[
                "modifierkeysettings",
                "수식키",
                "보조키",
                "도구별보조키",
                "도구별수식키",
                "toolspecificsettings",
                "toolspecificmodifiers",
            ],
            EditPressure => &["penpressure", "tablet", "타블렛", "태블릿"],
            EditCommandBarSettings => {
                &["commandbar", "toolbar", "툴바", "도구모음"]
            }
            EditQuickSettings => &["quickaccess", "quickmenu", "퀵액세스"],
            ShortcutSettings => &["keyboardshortcuts", "hotkeys", "키설정"],
            RegisterWorkspace => &[
                "saveworkspace",
                "newworkspace",
                "작업영역저장",
                "작업공간등록",
                "배치저장",
                "워크스페이스저장",
            ],
            FitToNavigator => &[
                "autofit",
                "fitonresize",
                "자동맞춤",
                "자동피팅",
                "창에맞추기",
            ],
            FitCanvas => &["fitonscreen", "전체보기", "화면맞춤"],
            ActualSize => {
                &["actualsize", "actualpixels", "실제크기", "원본크기"]
            }
            CanvasScrollbars => {
                &["캔버스스크롤바", "scrollbar", "scrollbars", "화면이동"]
            }
            AlwaysShowTabs => &[
                "항상탭표시",
                "탭숨기기",
                "문서탭",
                "canvastabs",
                "hidetabs",
                "showtabs",
                "documenttabs",
            ],
            PreviousCanvas => &[
                "이전탭",
                "이전문서",
                "previoustab",
                "previouscanvas",
                "previousdocument",
            ],
            NextCanvas => {
                &["다음탭", "다음문서", "nexttab", "nextcanvas", "nextdocument"]
            }
            CloseCanvas => &[
                "탭닫기",
                "그림닫기",
                "closetab",
                "closecanvas",
                "closedocument",
            ],
            WorkspaceFiles => &[
                "importworkspace",
                "exportworkspace",
                "workspacefile",
                "playout",
                "배치파일",
                "작업공간가져오기",
                "작업공간내보내기",
            ],
            ManageWorkspaces => &[
                "manageworkspaces",
                "switchworkspace",
                "작업영역관리",
                "작업공간관리",
                "배치전환",
                "워크스페이스전환",
            ],
            WorkspacePresets => &[
                "workspacepresets",
                "추천배치",
                "작업공간프리셋",
                "작업화면미리설정",
                "시작배치",
                "선화",
                "채색",
                "넓은캔버스",
                "레이어편집",
                "왼손",
                "lefthanded",
                "lineart",
                "coloring",
                "widecanvas",
            ],
            IllustrationWorkspace => &[
                "illustration",
                "referenceworkspace",
                "일러스트레이션",
                "참조그림배치",
                "삽화배치",
            ],
            ComicWorkspace => {
                &["comic", "manga", "만화배치", "웹툰", "webtoon"]
            }
            PreviousWorkspace => &[
                "previousworkspace",
                "restoreworkspace",
                "이전배치",
                "배치복원",
            ],
            LockDockWidth => &["도크너비고정", "열너비잠금", "lockdockwidth"],
            LockDockHeight => &["행높이잠금", "lockdockheight"],
            LockPalettePlacement => &[
                "배치잠금",
                "도킹잠금",
                "lockworkspace",
                "lockpaletteplacement",
            ],
            ResetPaletteLayout => {
                &["resetworkspace", "작업영역초기화", "워크스페이스초기화"]
            }
            PaletteTools => &["tools", "toolbox", "도구상자"],
            PaletteLayerProperties => {
                &["layerinspector", "레이어속성창", "레이어속성팔레트"]
            }
            PaletteToolSliders => &[
                "brushsize",
                "brushopacity",
                "불투명도조절",
                "브러시슬라이더",
                "브러쉬슬라이더",
                "선택농도",
            ],
            PaletteSubView => &[
                "subview",
                "referenceimage",
                "참조그림",
                "참조이미지",
                "서브뷰",
                "레퍼런스",
            ],
            PaletteWorkInfo => &[
                "info",
                "coordinates",
                "좌표",
                "선택크기",
                "작업정보",
                "픽셀정보",
            ],
            PaletteAlignment => {
                &["align", "distribution", "등간격", "레이어정렬", "정렬분포"]
            }
            PaletteQuickAccess => &[
                "퀵메뉴팔레트",
                "빠른실행",
                "즐겨찾기명령",
                "quickmenu",
                "favoritespanel",
                "quickactions",
            ],
            PaletteSliders => &[
                "rgbpanel",
                "hsvpanel",
                "hslpanel",
                "색상슬라이더팔레트",
                "컬러슬라이더패널",
                "채널슬라이더",
            ],
            PaletteSwatches => &[
                "swatchpalette",
                "colorsetpanel",
                "dockableswatches",
                "견본팔레트",
                "컬러세트팔레트",
                "스와치패널",
            ],
            PaletteHistory => &["히스토리", "작업기록"],
            PaletteBrushes => {
                &["brushes", "brushpresets", "브러쉬", "브러시목록"]
            }
            PaletteProperties => &["tooloptions", "도구설정", "도구옵션"],
            View90 => &["보기90", "90도회전", "rotateview90", "view90"],
            View180 => &["보기180", "180도회전", "rotateview180", "view180"],
            View270 => {
                &["보기270", "270도회전", "보기-90", "rotateview270", "view270"]
            }
            ToolRotate => &["캔버스회전", "회전도구", "rotatecanvas"],
            ToolZoomIn => &["확대도구", "돋보기", "zoomtool"],
            ToolZoomOut => &["축소도구", "돋보기", "zoomtool"],
            ToolObject => &["조작도구", "개체선택", "objectselection"],
            ToolMoveLayer => &["이동도구", "레이어움직이기", "movetool"],
            ToolRectangleSelect => &[
                "사각형선택윤곽도구",
                "사각선택",
                "선택범위",
                "rectangleselect",
                "rectangularselection",
            ],
            ToolEllipseSelect => &[
                "원형선택",
                "원형선택윤곽도구",
                "선택범위",
                "ellipseselect",
                "ellipticalselection",
            ],
            ToolLasso => {
                &["자유선택", "자유형선택", "선택범위", "freehandselection"]
            }
            ToolPolylineSelect => &[
                "다각형올가미도구",
                "다각형선택",
                "직선올가미",
                "선택범위",
                "polylineselection",
            ],
            ToolSelectionPen => &["선택브러시", "선택범위펜", "selectionbrush"],
            ToolSelectionEraser => {
                &["선택해제펜", "선택범위지우개", "eraseselection"]
            }
            ToolAutoAll => &[
                "마술봉",
                "마법봉",
                "빠른선택",
                "자동선택도구",
                "다른레이어참조선택",
                "autoselect",
                "referalllayers",
            ],
            ToolAutoLayer => &[
                "마술봉",
                "편집레이어만참조선택",
                "현재레이어선택",
                "selectcurrentlayer",
            ],
            ToolAutoReference => {
                &["마술봉", "참조레이어용선택", "참조레이어선택"]
            }
            ToolPickerLayer => {
                &["편집레이어에서취득", "레이어스포이드", "samplecurrentlayer"]
            }
            ToolFillAll => &[
                "페인트통도구",
                "다른레이어참조채우기",
                "버킷",
                "filltool",
                "referotherlayers",
            ],
            ToolFillLayer => &[
                "페인트통",
                "편집레이어만참조채우기",
                "현재레이어채우기",
                "fillcurrentlayer",
            ],
            ToolFillReference => &["페인트통", "참조레이어채우기"],
            ToolLinearGradient => &[
                "그레이디언트도구",
                "그래디언트",
                "직선그라데이션",
                "gradienttool",
            ],
            ToolRadialGradient => &[
                "그레이디언트도구",
                "그래디언트",
                "방사형그라데이션",
                "gradienttool",
            ],
            ToolLine => &["선도구", "도형", "figure", "shape", "straightline"],
            ToolRectangle => &["사각형도구", "도형", "figure", "shape"],
            ToolEllipse => &["원형도구", "도형", "figure", "shape"],
            ToolText => &[
                "문자도구",
                "글자입력",
                "글씨쓰기",
                "texttool",
                "horizontaltype",
            ],
            ToolHand => &["pan", "패닝", "손도구"],
            ToolPicker => &[
                "eyedropper",
                "색상추출",
                "스포이트",
                "주변색평균",
                "평균색",
                "샘플크기",
                "samplesize",
                "pointsample",
                "averagecolor",
                "최상단레이어",
                "밑그림제외",
                "용지제외",
                "색비교",
                "색상비교",
                "샘플링링",
                "samplingring",
                "colorpickercircle",
                "toplayer",
                "samplealllayers",
                "currentlayer",
            ],
            ToolPaint => &["brushtool", "브러쉬도구", "브러시도구"],
            ColorSet => &[
                "swatches",
                "swatchgroup",
                "colorpalette",
                "견본세트",
                "견본관리",
                "colorset",
                "색상견본",
                "고정색상",
                "스와치",
                "색상세트",
                "색상팔레트",
            ],
            ColorHistory => {
                &["recentcolors", "최근사용색상", "색상기록", "색상히스토리"]
            }
            IntermediateColor => &[
                "중간컬러",
                "색보간",
                "색상보간",
                "colorblend",
                "interpolate",
                "blendcolors",
            ],
            ApproximateColor => &[
                "비슷한색",
                "유사컬러",
                "similarcolors",
                "colorvariations",
                "색상변형",
                "색상변주",
            ],
            LayerDetails => &[
                "레이어속성",
                "레이어설정",
                "레이어정보",
                "레이어구분색상",
                "레이어색상",
                "팔레트색상",
                "레이어옵션",
                "layerproperties",
                "layeroptions",
                "layerdetails",
                "layerlabel",
                "palettecolor",
                "layercolor",
                "blendingoptions",
            ],
            ParentPaletteColor => &[
                "부모폴더색상",
                "폴더구분색상",
                "레이어색상",
                "상위폴더",
                "foldercolor",
                "parentlabel",
                "layerlabel",
                "colorlabel",
            ],
            CanvasPaletteColor => &[
                "캔버스구분색상",
                "레이어색상",
                "색상오버레이",
                "캔버스색상",
                "canvascolor",
                "coloroverlay",
                "layerlabel",
                "colorlabel",
            ],
            SearchLayers => &[
                "레이어찾기",
                "레이어필터",
                "레이어색상",
                "레이어종류",
                "레이어이름",
                "필터링",
                "findlayer",
                "layersearch",
                "layerfilter",
                "filterlayers",
                "searchlayer",
                "layerkind",
                "layername",
            ],
            ColorMixing => &[
                "색혼합",
                "혼색",
                "컬러믹서",
                "물감섞기",
                "색섞기",
                "믹서브러시",
                "조색",
                "mixingpalette",
                "colormixer",
                "mixerbrush",
                "scratchpad",
                "blendcolors",
            ],
            ColorSlider => &[
                "colorslider",
                "색상슬라이더",
                "색상패널",
                "rgb슬라이더",
                "hsv슬라이더",
                "hsb",
                "hls",
                "hsl슬라이더",
                "colorpanel",
                "색상조절",
            ],
            ColorSettings => &[
                "colorpicker",
                "컬러피커",
                "색상피커",
                "색상선택기",
                "hex",
                "rgb",
                "hsv",
            ],
            EditResolution => {
                &["imagesize", "이미지크기", "리사이즈", "resize"]
            }
            EditCanvasSize => &["canvassize", "캔버스사이즈"],
            EditCrop => &["crop", "크롭"],
            EditTransformFree => &["freetransform", "자유변형"],
            EditTransformDistort => &["distort", "왜곡변형"],
            EditTransformMesh => &["meshtransform", "warp"],
            EditBrightnessContrast => &["brightness", "contrast"],
            EditHsl => &["hue/saturation", "huesaturation", "hsl", "색상채도"],
            EditLevels => &["levels"],
            EditToneCurve => &["curves", "곡선"],
            EditPosterize => &["posterize", "포스터화"],
            EditThreshold => &["threshold", "한계값", "임계값", "이진화"],
            EditGradientMap => &["gradientmap", "그레이디언트맵"],
            EditColorBalance => &["colorbalance", "색상균형"],
            EditInvert => &["invert", "색상반전"],
            SelectColorGamut => &["colorrange", "색상범위"],
            FeatherSelection => &["featherselection", "페더"],
            ExpandSelection => &["expandselection", "growselection"],
            ShrinkSelection => &["contractselection", "shrinkselection"],
            SaveSelectionLayer => &["saveselectionaslayer"],
            EditTransformScaleRotate => &["scaleandrotate", "크기회전변형"],
            EditBorder => &["strokeselection", "insideborder"],
            EditClearOutside => &["clearoutsideselection", "선택밖지우기"],
            EditCut => &["cut"],
            EditCopy => &["copy"],
            EditFill => &["fill"],
            LayerAlphaLock => {
                &["locktransparentpixels", "알파잠금", "투명도잠금"]
            }
            LayerClipping => &["clippingmask", "클리핑마스크"],
            NewLayerFolder => &["newgroup", "새그룹"],
            GroupLayersInFolder => &["grouplayers", "레이어그룹화"],
            MergeLayerDown => &["mergedown", "아래레이어와병합"],
            MergeVisibleLayers => &["mergevisible", "보이는레이어병합"],
            FlattenImage => &["배경으로이미지병합"],
            RasterizeNativeLayer => &["rasterize", "래스터라이즈"],
            _ => &[],
        }
    }
}

fn key_query(value: &str) -> Vec<&str> {
    let mut parts: Vec<_> = value
        .split('+')
        .map(|part| match part {
            "cmd" | "command" => "primary",
            "ctrl" | "control" if cfg!(target_os = "macos") => "control",
            "ctrl" | "control" => "primary",
            "option" => "alt",
            _ => part,
        })
        .collect();
    parts.sort_unstable();
    parts
}

pub(crate) struct Query {
    text: String,
    keys: Vec<String>,
}

impl Query {
    pub(crate) fn new(input: &str) -> Self {
        let text = search_text(input);
        let keys = key_query(&text).into_iter().map(str::to_owned).collect();
        Self { text, keys }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    pub(crate) fn matches(
        &self,
        command: Command,
        map: &super::Keymap,
    ) -> bool {
        command.matches_search(&self.text)
            || matches!(command, Command::BrushPreset(_))
                && search_text(map.label(command)).contains(&self.text)
            || self.slot(command, map).is_some()
    }
    pub(super) fn slot(
        &self,
        command: Command,
        map: &super::Keymap,
    ) -> Option<usize> {
        if self.is_empty() || map.hint(command).is_empty() {
            return None;
        }
        map.chords(command).position(|chord| {
            key_query(&search_text(&chord.label())) == self.keys
        })
    }
}
