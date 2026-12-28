# 외부 브러시와 익숙한 작업 환경

2026년 12월 28일 14시 39분부터 29일 2시 39분까지 한국 시간 기준. [이전 인계](continuous-improvement-handoff-2026-12-28.md)와 최종 병합 `37164d2`에서 이어 간다.

## 작업표

- [x] [ABR 샘플 읽기](#abr-샘플-읽기). 리소스 상한, 손상 입력과 PSD 회귀 확인.
- [x] [브러시 끝 가져오기](#브러시-끝-가져오기). 선택 창·끌어놓기·이름 충돌·분류·저장 후 재실행 확인.
- [x] [GBR과 이미지 팁](#gbr과-이미지-팁) 가져오기와 파일별 지원 범위 확인.
- [x] [여러 파일과 GIH 가져오기](#여러-파일과-gih-가져오기). 형식별 안내와 실패한 파일 목록, 획 미리보기, 다시 연 팁의 반투명 픽셀 확인.
- [x] [가져올 브러시 찾기](#가져올-브러시-찾기). 검색 결과만 선택·해제하고 긴 이름의 끝 번호와 숨겨진 선택 수를 확인한다.
- [x] [최근 가져온 브러시](#최근-가져온-브러시)에서 시험 그리기·즐겨찾기·이름 변경·단축키 설정을 연다. 긴 목록과 삭제 후 연결도 확인했다.
- [x] [단축키 교환](#단축키-교환)에서 변경할 두 키를 확인하고 두 명령의 키를 교환하거나 교체한다. 공유 키와 취소·복원 동작을 확인했다.
- [x] [단축키 프리셋](#단축키-프리셋)을 이름으로 저장하고 비교·전환·삭제한다. 누락된 브러시와 중복 이름은 [직접 연결](#단축키의-브러시-다시-연결)해야 교체할 수 있다.
- [x] [환경 설정 프리셋](#환경-설정-프리셋)을 이름으로 저장하고 원하는 분류만 적용한다. 개인정보 제외, 취소·복원과 재시작을 확인했다.
- [x] [이미지별 브러시 마스크](#이미지별-브러시-마스크)에서 알파·어두운 부분·밝은 부분을 바꿔 보고 선택한 모양만 저장한다.
- [x] [브러시 가져오기 키보드](#브러시-가져오기-키보드)에서 좁은 팔레트, Classic 18과 Plum 24의 대비, 한영 검색과 키보드 안내를 점검했다.
- [x] [Krita 자원 묶음](#krita-자원-묶음) 안의 PNG·GBR·GIH 팁을 선택하고 저장한다. 직접 구성한 묶음의 중복 목록, 크기 제한, 깨진 데이터와 다시 연 마스크를 확인했다.
- [x] [같은 모양 찾기](#같은-모양-찾기)에서 라이브러리와 이번 목록의 중복을 구별하고 검색 결과에서 새 모양만 고른다.
- [x] [묶음에서 읽지 못한 팁](#묶음에서-읽지-못한-팁)을 확인하고 정상 항목만 저장한다. 클립보드 설정과 복사 동작을 확인했다.
- [x] [보조 도구에서 바로 가져오기](#보조-도구에서-바로-가져오기). 좁은 팔레트의 버튼과 큰 글꼴에서 검토 목록의 키보드 이동·획 보기·취소를 점검했다.
- [x] [큰 글꼴의 내비게이터와 레이어](#큰-글꼴의-내비게이터와-레이어)에서 확대·회전 두 줄과 불투명도 증감 버튼이 보이는지 확인했다.
- [x] [브러시와 설정 바로가기](#브러시와-설정-바로가기)에서 한영 검색, 불러오기와 프리셋 편집 진입, 커맨드 바 등록·재시작을 확인했다.
- [x] [브러시 내보내기](#브러시-내보내기). PNG 두 방식과 GBR, PBRUSH를 저장하고 다시 읽어 마스크와 경로 보호 확인.
- [x] [선택 영역으로 브러시 만들기](#선택-영역으로-브러시-만들기). 활성 레이어의 선택 농도와 마스크, 등록 후 재시작, 선택 범위 런처 설정 이관을 확인했다.
- [x] [브러시 ZIP 묶음](#브러시-zip-묶음)으로 여러 프리셋을 옮기고 형식별 보존 범위와 일부 손상, 저장 취소와 재시도를 확인했다.
- [x] [보조 도구에 끌어놓기](#보조-도구에-끌어놓기)에서 이미지와 브러시를 함께 검토한다. 캔버스의 그림 열기와 구분하고 숨김·분리 팔레트를 확인했다.
- [x] [도구 속성과 필압 설정](#도구-속성과-필압-설정)에서 글꼴과 폭에 맞춰 숫자·트랙과 필압 버튼을 배치하고 최소 창에서 저장과 닫기를 확인했다.
- [x] [보조 도구 견본](#보조-도구-견본)에서 획·끝 모양·이름 표시 전환, 설정 저장, 큰 글꼴과 여러 열의 이름 끝 번호·선택 상태를 확인했다.
- [x] [PSD 통합 이미지와 마스크 일괄 변경](#psd-통합-이미지와-마스크-일괄-변경). 저장된 합성만 읽고 가져오기·드롭 위치·ZIP·검색·마스크 복원·재시작을 확인했다.
- [x] [OpenRaster와 Krita 통합 이미지](#openraster와-krita-통합-이미지). 저장된 합성을 팁·새 그림·레이어·참조로 사용하고 누락, 손상, 크기 제한과 원본 보존을 확인했다.
- [x] [GIMP PAT 패턴](#gimp-pat-패턴). 네 가지 채널 구성, ZIP·Krita 묶음, 드롭·오류·재등록과 픽셀 확인.
- [x] [브러시 형식 안내](#브러시-형식-안내). 보조 도구 관리와 검토 화면에서 한영 검색, 파일 선택·드롭, 돌아가기와 선택 유지를 확인했다.
- [x] [가져오기 전 이름과 간격](#가져오기-전-이름과-간격). 개별 획 미리보기, 이름 충돌, 검색·선택 유지, 한글 조합과 취소·복원, 저장 후 재시작을 확인했다.
- [x] [선택한 브러시 간격 일괄 변경](#선택한-브러시-간격-일괄-변경). 숨긴 선택, 이름과 PBRUSH 보호, 변경 수, 각 간격 복원과 저장 후 재시작을 확인했다.
- [x] [단축키의 브러시 다시 연결](#단축키의-브러시-다시-연결). 프리셋과 PKEYS의 빠진 이름을 직접 연결하고 변경 미리보기·해제·되돌리기·저장 후 복원을 확인했다.
- [x] [브러시 시트 분할](#브러시-시트-분할). 원본 해상도에서 분리한 뒤 마스크별 빈 칸·순서·크기·개수 제한과 취소, 저장 후 재시작을 확인했다.
- [x] [시트 여백과 칸 간격](#시트-여백과-칸-간격)에서 가장자리 네 곳과 가로·세로 간격, 초기화, 잘못된 치수와 원본 보존을 확인했다.
- [x] [단축키 연결 대상 찾기](#단축키-연결-대상-찾기)에서 한영 이름 검색과 모양 미리보기, 작은 창과 큰 글꼴에서 키보드 선택과 취소를 확인했다.
- [x] [PNG 시트 내보내기](#png-시트-내보내기)에서 이미지 팁 필터와 투명·흰 배경, 크기가 다른 팁의 원본 픽셀, 빈 칸과 재분할을 확인했다.
- [x] [GIH 내보내기](#gih-내보내기)에서 팁을 정렬하고 전환 방식을 고른다. 개별 팁의 재등록과 재시작을 확인했다.
- [x] [Netpbm 마스크](#netpbm-마스크)에서 PBM·PGM·PPM·PAM·PNM과 ZIP의 가져오기, 명암·알파 미리보기, 저장 후 재시작과 손상 검사를 확인했다.
- [x] [GIMP VBR과 등록 전 크기](#gimp-vbr과-등록-전-크기)에서 1.0·1.5 읽기, 한영 검색, 직접 드롭·ZIP, 등록 후 그리기와 크기만 복원하기를 확인했다.
- [x] [브러시 가져오기 키보드](#브러시-가져오기-키보드)에서 파일 선택기 진입과 취소, 검색·선택·마스크·분류 변경과 등록을 확인했다.
- [x] [검토 중 파일 추가](#검토-중-파일-추가)에서 다른 형식 끌어놓기와 파일 선택, 되돌리기, 마스크 중복·선택·분류·편집 보존, 저장 실패 후 재시도와 합산 한도를 확인했다.
- [x] [환경 설정 파일 교환](#환경-설정-파일-교환)에서 분류별 변경을 비교했다. 예전 파일·알 수 없는 값, 개인정보 제외와 취소를 확인했다.
- [x] [단축키 파일 놓기](#단축키-파일-놓기)에서 변경 비교, 혼합 드롭·잘못된 파일 거절, 브러시 재연결과 기존 초안 보존을 확인했다.
- [x] [스킨 파일 놓기와 비교](#스킨-파일-놓기와-비교)에서 .pskin v1·v2 미리보기, 이전 색과 비교, 다른 설정 유지, 저장과 취소를 확인했다.
- [x] [등록 없이 브러시 변환](#등록-없이-브러시-변환)에서 선택 편집과 최대 용량, 취소·저장 오류·시트 픽셀을 확인했다.
- [x] [팁 하나를 단일 파일로 변환](#팁-하나를-단일-파일로-변환)하고 F6·F7과 편집 안내를 확인했다.
- [x] [APNG 프레임](#apng-프레임)을 합성해 팁으로 가져오고 손상된 입력과 용량 제한을 확인했다.
- [x] [한 항목만 선택하고 복원](#한-항목만-선택하고-복원)에서 숨긴 선택과 파일 추가, 단일 PNG 저장 후 복원을 확인했다.
- [x] [큰 묶음을 나눠 변환](#큰-묶음을-나눠-변환)할 때 남은 자리와 파일 한도, 숨긴 체크, 범위별 저장을 확인했다.
- [x] [색상표 교환과 미리보기](#색상표-교환과-미리보기)로 5종의 RGB 견본을 창에 놓거나 파일로 열어 확인하고 다른 형식으로 저장한다.
- [x] [마지막 색상표만 되돌리기](#마지막-색상표만-되돌리기)와 큰 글씨에서의 버튼 정렬을 확인했다.
- [x] [파일 형식과 가져오기 도구](#파일-형식과-가져오기-도구)에서 확장자로 찾은 도구를 열거나 파일을 놓는다. 메뉴, 커맨드 바 등록과 재시작, 단축키 검색, 검토 내용 보호를 확인했다.
- [x] [최종 선별 검사와 다음 실기 순서](continuous-improvement-handoff-2026-12-29.md#검증과-다음-순서)를 인계했다. 코드 병합 dfcc94e를 원격 main과 대조했다.

## ABR 샘플 읽기

[저장소 모듈](../crates/parfait-storage/src/abr.rs)에서 v6·v10 하위 버전 1·2의 8비트 샘플을 읽는다. 원시 행과 PackBits 압축 행을 지원한다. 사각형 마스크는 가로세로 비율을 유지하도록 가운데를 맞추고 빈 공간을 투명하게 채운다. 큰 팁은 최대 256×256으로 줄인다. 파일 64 MiB, 팁 128개, 원본 한 변 8192px, 전체 64 Mi 픽셀로 제한한다. 전체 해상도의 픽셀 버퍼를 만들지 않는다.

직접 구성한 [행·다중 팁·잘린 파일 검사](../crates/parfait-storage/src/abr/tests.rs)와 공유한 [PackBits](../crates/parfait-storage/src/packbits.rs)의 PSD 읽기 회귀를 macOS에서 확인했다. `cargo test --offline --locked -j 1 -p parfait-storage --lib -- abr::tests psd::reader::tests --test-threads=1` 9건 통과. 상용 앱에서 저장한 파일은 별도 검증이 남았다.

## 브러시 끝 가져오기

[Photoshop에서 선택한 브러시를 내보내는 방법](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/painting/presets/photoshop-brush-presets/exporting-brush-presets-from-photoshop)과 [CLIP STUDIO PAINT에서 보조 도구를 가져오는 방법](https://help.clip-studio.com/en-us/manual_en/150_tools/Importing_tools.htm)을 비교했다. 사용 권한이 있는 로컬 파일만 선택한다.

Parfait에서 **보조 도구 → 더보기 → 브러시 끝·프리셋 가져오기**로 ABR 하나를 고르거나 창에 놓는다. [선택 창](../apps/parfait/src/brushes/tips/review.rs)에서 모양과 등록 분류를 고르고 추가한다. 팁이 하나면 미리 선택한다. 여러 개면 직접 고르거나 남은 자리만큼 한 번에 고른다. 현재 라이브러리 한도는 64개다. 파일 이름과 팁 순번으로 이름을 만들며 같은 이름이면 번호를 더한다.

가져오는 범위는 **브러시 끝의 불투명도 모양**이다. 필압과 간격에는 Parfait 기본값을 사용한다. 원본 프리셋 이름, 계산형 브러시, 16비트 팁, 질감, 이중 브러시와 동작 설정은 재현하지 않는다. 서로 다른 설정에서 같은 끝 모양을 공유하는 경우 원본 브러시 개수와 보이는 팁 수가 다를 수 있다.

[앱 검사](../apps/parfait/src/brushes/tips/tests.rs)는 macOS 410×520pt, 24pt 글꼴을 모의 입력으로 확인했다. 대문자 확장자, 혼합 드롭 거부, 다른 편집 창 보호, 취소, 두 번째 팁만 ‘이동’에 등록, 다시 열어 기존 키와 팁 픽셀 확인, 이름 중복과 저장 실패 시 복원을 포함한다. 가져올 때 작업 중인 그림과 선택한 색은 그대로 유지했다. 아래 검사 7건 통과.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips::tests brushes::naming::tests manage_menu_keeps dropped_files_validate --test-threads=1
```

[실제 가져오기 창](images/abr-tips-2026-12-28.png)은 별도 캐시 프로필에서 직접 만든 96×96px 팁 여덟 개로 확인했다. `--preview-abr <파일> --screenshot-once <경로>`로 열어 네 열의 모양과 분류, 미선택 시 비활성 상태를 확인했다. 저장을 누르지 않고 정상 종료했다.

## GBR과 이미지 팁

[형식별 읽기](../apps/parfait/src/brushes/tips/formats.rs)와 [선택 창](../apps/parfait/src/brushes/tips/review.rs)을 연결했다. 보조 도구 메뉴에서 파일 하나를 선택하면 모양과 추가할 분류를 미리 볼 수 있다. 일반 이미지 파일을 작업 창에 놓으면 기존처럼 그림을 연다.

| 파일 | 가져올 수 있는 내용 | 확인할 제한 |
| --- | --- | --- |
| [GIMP GBR](https://developer.gimp.org/core/standards/gbr/) | v1·v2 회색조 값 또는 RGBA 알파와 유효한 UTF-8 이름. v2의 폭 기준 간격은 여백을 포함한 지름 기준으로 바꾼다. | 원본 RGB는 저장하지 않는다. v1은 기본 간격을 쓴다. 적용 가능한 범위는 1~1000%다. 다른 브러시 파일과 함께 놓아도 된다. |
| PNG·JPEG·BMP·TIFF·TGA·WebP | 투명한 곳이 있으면 알파를 사용한다. 불투명한 그림은 어두운 부분이 진하게 찍힌다. 직사각형은 투명한 여백으로 비율을 유지한다. | 빈 팁, 다중 페이지·레이어 TIFF, 애니메이션 WebP는 제외한다. 여러 이미지를 함께 선택해 가져올 항목을 고를 수 있다. |

GBR과 이미지 팁은 파일당 최대 16 MiB, 한 변 최대 8192px다. TIFF에는 그림 가져오기와 동일한 추가 제한이 있다. 등록한 끝 모양은 최대 256×256으로 저장한다. 브러시 크기와 색은 등록 후 바꿀 수 있다.

macOS에서 [관련 검사](../apps/parfait/src/brushes/tips/tests.rs) 6건 통과. 직접 구성한 GBR v2의 회색조·RGBA, 한글 이름, 23% 간격, 잘못된 서명과 헤더, 여섯 이미지 형식에서 가로세로 비율과 알파·빈 팁, 기존 ABR 드롭과 등록을 검사했다. v1은 아래 다중 파일 검사에서 확인했다. 외부 앱에서 내보낸 실제 파일은 추가 확인이 필요하다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: manage_menu_keeps dropped_files_validate --test-threads=1
```

## 여러 파일과 GIH 가져오기

[보조 도구 메뉴](../apps/parfait/src/brushes.rs)에서 ABR·GBR·GIH·PBRUSH와 이미지 파일을 함께 고른다. 브러시 파일들만 창에 놓아도 같은 [검토 창](../apps/parfait/src/brushes/tips/review.rs)이 열린다. 그림과 브러시를 함께 놓을 때는 [보조 도구 팔레트](#보조-도구에-끌어놓기)를 대상으로 삼는다. **획 보기**로 모양과 획을 비교하고, 분류와 추가할 항목을 고른다. 남은 자리만큼 선택할 때는 직접 체크한 항목을 유지한다. 획 미리보기는 보이는 항목 중 화면 갱신당 두 개까지 생성하고 캐시한다.

- [GIMP의 공개 GIH 사양](https://developer.gimp.org/core/standards/gih/)에 따라 들어 있는 GBR들을 각각 읽어 개별 브러시로 만든다. 압력·순서·무작위 선택에 따라 팁이 바뀌는 기능은 가져오지 않는다. PBRUSH v1~9는 설정을 그대로 읽는다. SUT를 놓으면 지원하지 않는다는 안내와 끝 모양 이미지나 원본 ABR을 선택하는 방법을 보여 준다.
- [읽기 처리](../apps/parfait/src/brushes/tips/formats.rs)는 파일을 하나씩 읽고 문제가 있는 파일 이름과 사유를 **주의** 목록에 모은다. 잘못된 GIH는 해당 파일 전체를 제외한다. 가져올 항목이 하나도 없으면 첫 세 오류와 추가 개수를 표시한다. 원본을 건드리지 않으며 확인을 누르기 전까지 라이브러리에도 저장하지 않는다.
- 한 번에 파일 64개, 입력 128 MiB, 검토할 항목 128개까지다. 파일 한 개는 ABR 64 MiB, 나머지는 16 MiB까지다. 빈자리와 관계없이 검토할 수 있으나 라이브러리가 이미 64개로 가득 차면 먼저 빈자리를 만들어야 한다. 같은 이름은 한영 표시 이름과 공백·대소문자·한글 정규화를 고려해 번호를 붙인다.

[실행 화면](images/mixed-brush-review-2026-12-28.png)은 macOS 별도 캐시 프로필에서 직접 만든 GIH·GBR·ABR과 미지원 SUT를 각각 `--preview-tip`으로 지정하고 `--screenshot-once`로 저장했다. 4개 파일, 모양 12개, 주의 1건이 보이고 정상 종료 표시 1을 확인했다. [입력과 저장 검사](../apps/parfait/src/brushes/tips/tests.rs)는 GIH 개수 불일치, GBR v1·v2, 혼합 파일 선택과 취소, 깨진 파일 제외, 기존 단축키와 작업물 보존, 다시 연 브러시로 한 번 찍은 알파값 75·255·128·0까지 포함해 8건 통과했다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: manage_menu_keeps dropped_files_validate --test-threads=1
```

## 가져올 브러시 찾기

두 개 이상을 검토할 때 [검색](../apps/parfait/src/brushes/tips/filter.rs)에 이름, 원본 파일명, 형식이나 ‘포토샵’, ‘GIMP’, ‘이미지’를 입력한다. 공백·영문 대소문자를 무시하며 한글을 정규화한다. Cmd/Ctrl+F로 검색어를 선택하고 위아래 키로 이동한다. Enter는 현재 항목만 켜고 끈다. Esc로 검색어를 지운다. ×는 검색어와 필터를 함께 지우고 ✓는 선택한 항목만 표시한다.

[목록](../apps/parfait/src/brushes/tips/review.rs)에서 결과 선택과 해제는 보이는 항목에만 적용된다. 검색 결과 밖의 선택 개수를 표시하며 추가할 때는 숨겨진 선택도 포함한다. 긴 이름은 끝의 순번을 남기고 가운데를 줄인다. 마우스를 올리면 전체 이름과 파일, 크기, 형식과 간격을 확인할 수 있다.

[macOS 실행 화면](images/brush-review-filter-2026-12-28.png)은 별도 캐시 프로필에 긴 한글 이름의 ABR과 GIH·GBR을 지정해 확인했다. 12개 타일과 01~08 순번을 확인했고 정상 종료 표시 1을 기록했다. 위의 앱 검사 명령으로 [검색과 숨겨진 선택 검사](../apps/parfait/src/brushes/tips/tests.rs)를 포함해 9건이 통과했다. 410×520pt에서 분해된 한글, 공백을 넣은 형식명, 검색 중 Enter·Esc, 체크한 항목만 표시, 전체 취소와 기존 라이브러리 보존을 모의 입력으로 확인했다.

## 최근 가져온 브러시

[보조 도구](../apps/parfait/src/brushes.rs)에 마지막으로 등록한 첫 브러시가 보이도록 스크롤한다. 시계 아이콘을 누르면 [최근 가져온 브러시 찾기](../apps/parfait/src/brushes/finder.rs)가 열린다. 전체 검색에서 즐겨찾기만 보도록 설정해도 이 목록에는 방금 등록한 브러시가 모두 나온다. 한글·영문으로 찾고 위아래 키와 Enter로 선택한다. 이름 끝의 순번을 남겨 같은 묶음의 팁을 구분한다.

붓은 해당 브러시로 시험 그리기를 연다. 현재 브러시의 크기와 잉크 변경은 유지한다. 별은 목록을 열어 둔 채 즐겨찾기를 전환한다. 연필은 이름 변경, 키보드는 해당 브러시의 단축키 설정을 연다. 일반 브러시의 우클릭 메뉴에도 시험 그리기와 즐겨찾기를 추가했다.

시계는 실행 중 마지막으로 저장에 성공한 묶음만 추적한다. 취소·저장 실패 시 이전 목록을 유지한다. 이름 변경과 삭제를 반영하며 전부 삭제하면 사라진다. 경로와 팁 사본은 보관하지 않는다. 다시 실행하면 등록한 브러시와 즐겨찾기는 분류와 전체 검색에서 찾는다.

[macOS 실행 화면](images/recent-brushes-2026-12-28.png)은 별도 캐시 프로필에서 `--brush-recent --screenshot-once`로 기본 브러시 여섯 개를 표시한 예다. 정상 종료 표시 1을 확인했다. [등록과 실패 복구](../apps/parfait/src/brushes/tips/tests.rs), 190pt 팔레트의 자동 스크롤, 검색·아이콘 입력, 삭제 후 연결, 시험 그리기의 원본 보존, 재시작을 포함한 관련 검사 24건이 통과했다. 분리한 팔레트의 창 간 포커스와 실제 펜 입력은 추가 확인이 필요하다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::naming::tests scratch_ compact_library finder_ list_density imported_batch favorites_filters manage_menu_keeps dropped_files_validate --test-threads=1
```

## 단축키 교환

[단축키 설정](../apps/parfait/src/shortcuts/editor/ui.rs)에서 키 변경을 누르고 다른 명령이 쓰는 키를 입력하면 변경 전후와 기존 명령을 표시한다. ‘키 교환’에 마우스를 올리면 두 명령의 변경 내용을 함께 볼 수 있다. [교환](../apps/parfait/src/shortcuts/keymap.rs)하면 기존 명령은 편집 중인 명령의 이전 키를 받는다. 다른 보조 단축키는 유지한다. ‘기존 지정 바꾸기’는 기존 명령에서 입력한 키를 해제한다. 충돌할 때 Enter로 교체되지 않는다.

키 추가 중이거나 한 키를 여러 도구가 공유할 때는 교환을 제안하지 않는다. 도구끼리는 기존처럼 같은 키로 순환하도록 지정할 수 있다. Esc로 키 입력을 취소하고, 교환 후 되돌리기로 두 명령을 함께 복원한다. ‘적용 후 닫기’에서 저장한다.

[macOS 실행 화면](images/shortcut-swap-2026-12-28.png)은 별도 캐시 프로필에서 `--shortcut-swap --screenshot-once`로 실행 취소와 다시 실행의 키 교환을 미리 본 예다. 정상 종료 표시 1을 확인했다. [410×520pt, 글꼴 24 입력 검사](../apps/parfait/src/shortcuts/editor/tests/compact.rs)와 키맵 검사 등 24건 통과. 공유 키 양쪽과 예약 키, 중복, 다른 명령으로 바뀐 키에 대한 교환 거부, 적용 전 원본 보존, 되돌리기와 재시작을 확인했다. Windows·Linux 키보드 실기는 미확인이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::editor::tests shortcuts::keymap::tests --test-threads=1
```

## 단축키 프리셋

[단축키 설정 → 프리셋·파일](images/shortcut-presets-2026-12-28.png)에서 이름을 입력하고 ‘초안 저장’을 누르면 편집 중인 키 배치가 이 기기에 저장된다. 예를 들어 [도구 키](validation/tool-key-presets-2026-12-27.md)에서 원하는 키만 추가한 뒤 펜 작업용과 사진 편집용을 따로 저장할 수 있다. 초안을 취소해도 명시적으로 저장한 프리셋은 남는다.

[프리셋 선택](../apps/parfait/src/shortcuts/editor/exchange.rs)에서 바뀌는 명령 수와 변경 전후 키를 확인한다. ‘초안 교체’는 편집 중인 전체 키 배치만 바꾸고, 빠진 키는 해제한다. ‘되돌리기’는 직전 초안을 복원한다. ‘적용 후 닫기’에서 실제 배치가 바뀐다. 휴지통에서 삭제를 확인하거나 Esc로 취소해도 사용 중인 키는 유지된다.

[로컬 목록](../apps/parfait/src/named_presets.rs)은 프로필의 `shortcut-presets.json`에 최대 24개, 총 2 MiB까지 보관한다. 이름은 1~32자이며 공백·대소문자·한글 정규화 차이는 중복으로 본다. 덮어쓰기는 지원하지 않는다. 창을 열었을 때와 파일 내용이 다르면 다시 열도록 안내한다. [파일 교환과 같은 형식](../apps/parfait/src/shortcuts/keymap/exchange.rs)으로 명령과 브러시 이름만 연결한다. 브러시가 없거나 같은 이름이 여럿이면 [직접 연결](#단축키의-브러시-다시-연결)할 수 있다. 같은 이름을 다른 브러시에 다시 사용하면 그 이름에 연결된다.

별도 캐시 프로필에서 `--shortcut-files --screenshot-once`로 빈 목록과 편집 중인 단축키를 확인했다. macOS 정상 종료 표시 1. [410×520pt 글꼴 24 모의 입력](../apps/parfait/src/shortcuts/editor/tests/compact.rs)에서 한글 이름으로 두 배치 저장, 미리보기, 되돌리기, 취소와 재실행, 실제 적용, 삭제 확인과 취소, 누락·중복 브러시 오류 표시를 확인했다. 파일 교환과 손상·크기·외부 변경 검사를 포함해 30건이 통과했다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::editor::tests shortcuts::keymap:: named_presets:: --test-threads=1
```

## 환경 설정 프리셋

환경 설정 하단에서 ‘프리셋…’을 연다. 좁은 화면에서는 저장 아이콘으로 표시한다. [프리셋 창](images/preference-presets-2026-12-28.png)에서 ‘초안 저장’을 누르면 아래 네 분류가 이 기기의 `preference-presets.json`에 저장된다. [단축키 프리셋과 같은 목록 관리](../apps/parfait/src/named_presets.rs)를 사용한다. 이름을 새로 지정해 추가하고 삭제할 때 확인한다.

| 분류 | 저장 항목 |
| --- | --- |
| 화면 | 스킨, 밝기, 강조색, 글꼴 크기, 레이어·보조 도구 목록 밀도 |
| 도구 | 브러시 커서, 길게 눌러 전환과 지연, 공통·도구별 보조키 동작 |
| 캔버스 | 눈금자, 픽셀 격자, 스크롤 바, 배경 밝기, 회전 단계, 내비게이터 프레임·조작부 |
| 레이어 | 복제 이름, 새 폴더 통과, 마스크 표시 색·불투명도·새 마스크 영역 표시 |

[저장 범위와 비교](../apps/parfait/src/settings/preferences_ui/profiles.rs)는 위 항목만 다룬다. 개인정보, 최근 파일, 복구, 경로, 필압, 단축키, 팔레트 배치, 커맨드 바와 확대 단계 등은 그대로 둔다. 미리보기에서 분류별 변경 수와 전후 값을 확인하고 원하는 분류만 체크한다. ‘초안 반영’ 후 같은 창에 다시 들어가면 ‘복원’으로 마지막에 반영한 분류를 직전 상태로 되돌린다. 그 사이 해당 분류에 더한 변경도 함께 돌아간다. 환경 설정에서 확인을 눌러 적용하거나 취소해 원래 상태를 유지한다. 별도 저장한 프리셋은 취소해도 남는다.

[작은 화면 입력 검사](../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서 410×520pt, 글꼴 24로 저장·선택·분류 제외·복원·취소·재시작과 잘못된 글꼴 크기 거부를 확인했다. 설정·스킨·목록 검사 12건 통과. 별도 macOS 캐시 프로필에서 `--preference-presets --screenshot-once`로 항목별 아이콘과 값 정렬을 확인했다. 정상 종료 표시 1. Windows·Linux 및 실제 태블릿 입력과 밝기별 대비는 추후 확인한다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- preference_profile compact_preferences_ preference_changes_ skin_exchange_preview theme_skin_preview custom_accent_hex named_presets:: --test-threads=1
```

## 이미지별 브러시 마스크

[가져오기 화면](images/brush-image-masks-2026-12-28.png)의 이미지 아래에서 투명도만 쓰는 ‘알파’, 흰 종이에 그린 선을 살리는 ‘어두운 부분’, 검은 바탕의 빛을 살리는 ‘밝은 부분’을 고른다. 선택과 별개로 모양과 획 미리보기가 바뀐다. 기본값은 투명 픽셀이 있으면 알파, 불투명하면 어두운 부분, 전체가 흰색이면 밝은 부분이다. 빈 선택지는 비활성화하고 완전히 투명한 파일은 제외한다. 원본 색은 보존하지 않으며 저장한 후 다른 방식으로 바꾸려면 원본에서 다시 가져온다.

[마스크 변환](../apps/parfait/src/brushes/tips/masks.rs)은 RGB 평균 명암에 알파를 곱한 뒤 축소한다. 반전은 불투명한 영역 안의 명암에만 적용하므로 투명 여백이나 숨은 색이 번지지 않는다. 검토 중 마스크 픽셀은 한 장당 최대 256×256×3바이트이며 확인하면 한 종류만 남는다. [입력 검사](../apps/parfait/src/brushes/tips/tests.rs)는 410×520pt와 글꼴 24에서 두 이미지 중 하나의 마스크를 세 번 전환한 뒤 재실행해 픽셀을 대조했다. 숨은 검정 픽셀과 흰 픽셀이 교차하는 512×2 축소, 빈 마스크, 취소 및 기존 파일 형식 검사 포함 11건 통과. 별도 macOS 캐시 프로필에서 직접 만든 PNG 네 장으로 화면 확인, 정상 종료 표시 1. 실물 브러시와 다른 OS에서의 대조는 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: image_import::formats::tests manage_menu_keeps dropped_files_validate --test-threads=1
```

## Krita 자원 묶음

[보조 도구의 가져오기 화면](images/krita-bundle-2026-12-28.png)에서 `.bundle`을 선택하거나 창에 놓는다. 다른 브러시 파일과 함께 검토할 수 있다. ‘Krita’, ‘크리타’, 묶음 이름, 내부 경로 또는 형식으로 필터링한다. PNG는 마스크를 선택하고 GBR은 간격을 가져오며 GIH는 낱개로 등록한다. [PNG·GIMP PAT 패턴](#gimp-pat-패턴)은 한 칸을 팁으로 읽는다. KPP 엔진 설정, 반복 배치, 태그, SVG, GIH 순환 규칙은 가져오지 않는다. ZIP이나 자원 목록이 잘못되면 해당 묶음을 제외하고 경고한다. 내부 팁 자체의 읽기 오류는 아래와 같이 분리한다. 다른 파일의 정상 항목은 그대로 검토한다.

[Krita 자원 관리](https://docs.krita.org/en/reference_manual/resource_management.html)와 [브러시 공유 안내](https://docs.krita.org/en/user_manual/loading_saving_brushes.html), [공개 매니페스트 정의](https://github.com/KDE/krita/blob/master/libs/resources/KoResourceBundleManifest.cpp)를 참고했다. [로컬 읽기](../crates/parfait-storage/src/bundle.rs)는 ZIP 안의 `META-INF/manifest.xml`에서 Krita 자원 묶음 유형과 `brushes/`·`patterns/` 아래 목록을 확인한다. 압축을 디스크에 풀지 않고 선택 대상만 순차적으로 읽는다. ZIP 항목의 CRC를 확인하며 매니페스트의 별도 해시 값은 대조하지 않는다. 압축 방식은 무압축과 Deflate를 지원한다.

| 범위 | 상한 |
| --- | --- |
| 선택 파일 합계와 검토할 팁 | 128 MiB, 128개 |
| 묶음당 ZIP 항목과 목록 문서 | 4,096개, 1 MiB |
| 묶음당 목록의 브러시·패턴 경로 | 128개 |
| 압축 해제한 팁 파일 | 각각 16 MiB, 묶음당 합계 64 MiB |
| PNG 픽셀 데이터 | 각각 64 MiB, 묶음당 누적 256 MiB |

[저장소 검사](../crates/parfait-storage/src/bundle/tests.rs) 4건에서 손상·누락·중복·빈 목록·취소·크기 초과와 경로 검사를 확인했다. [앱 검사](../apps/parfait/src/brushes/tips/tests.rs) 12건 중 새 검사는 한글 이름의 묶음을 410×520pt 창에 놓고 PNG와 검색한 GIH의 둘째 팁을 함께 등록해 다시 열고 픽셀을 대조했다. 별도 캐시의 macOS 앱에서 Python 표준 ZIP으로 직접 만든 묶음으로 4개 팁의 화면을 확인했다. 정상 종료 표시 1. Krita 자체에서 내보낸 묶음이나 Windows·Linux 실기와의 대조는 남아 있다.

```sh
cargo test --locked --offline -j 1 -p parfait-storage --lib -- bundle:: --test-threads=1
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: image_import::formats::tests manage_menu_keeps dropped_files_validate --test-threads=1
```

## 같은 모양 찾기

[복사 아이콘이 붙은 항목](images/tip-duplicates-2026-12-28.png)에 포인터를 올리면 같은 모양의 저장된 브러시 또는 목록에서 먼저 나온 브러시 이름을 확인할 수 있다. ‘중복’, ‘duplicate’나 원래 이름으로도 검색한다. 기존에 저장된 모양 하나를 다시 열면 선택을 비운 상태로 시작한다. 간격이나 필압 설정이 다를 수 있으므로 직접 체크해서 추가할 수 있다. 원본은 그대로 둔다.

‘새 모양만’은 화면에 표시한 결과에서 저장한 모양을 제외하고 모양마다 하나씩 고른다. 직접 선택한 변형을 우선하고 검색으로 숨겨진 선택과 남은 자리도 반영한다. [비교 코드](../apps/parfait/src/brushes/tips/duplicates.rs)는 이미지 팁의 최종 폭·높이와 마스크 픽셀 전체를 가져오기 작업 스레드에서 비교한다. 이미지의 알파·어두운 부분·밝은 부분을 바꾸면 중복 표시도 즉시 바뀐다. 기본 도형과 유사한 모양, 브러시 설정의 일치 여부는 판정하지 않는다.

[검사](../apps/parfait/src/brushes/tips/tests.rs) 13건 통과. 410×520pt, 글꼴 24에서 간격이 다른 같은 마스크 두 개와 ABR을 검토하고, 선택 우선순위·숨긴 선택·자리 제한·다시 열기·한 픽셀 차이·취소를 확인했다. 별도 macOS 캐시 프로필에서 직접 만든 Krita 묶음의 PNG와 독립 PNG의 같은 모양 표시를 확인했다. 정상 종료 표시 1.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: image_import::formats::tests manage_menu_keeps dropped_files_validate --test-threads=1
```

## 묶음에서 읽지 못한 팁

[실행 화면](images/bundle-issues-2026-12-28.png)은 직접 만든 묶음에 잘못된 PNG·GBR을 섞은 예다. 정상적인 팁 4개를 검토할 수 있다. ‘주의 2건’을 열면 묶음 이름과 내부 파일 경로, 실패 이유가 보인다. 개별 팁 오류는 묶음당 8건까지 표시하고 초과분은 개수로 요약한다. 개인정보 설정에서 클립보드 쓰기를 허용한 경우에만 ‘내역 복사’로 안내 내용을 복사한다. ‘목록으로’ 돌아와도 기존 선택은 유지된다.

[가져오기 처리](../apps/parfait/src/brushes/tips/formats.rs)는 압축 해제와 검증을 통과한 항목의 형식 해석 오류만 분리한다. ZIP·CRC·자원 목록 오류와 압축 해제 상한 초과 시 묶음 전체를 거부한다. [작은 화면 검사](../apps/parfait/src/brushes/tips/tests.rs)에서 410×520pt 창의 실패 내역 열기, 클립보드 허용·차단, 선택 유지와 재시작 후 픽셀을 확인했다. 위 앱 검사 명령으로 13건 통과. 별도 캐시 macOS 실행의 정상 종료 표시 1. 실제 OS 클립보드는 건드리지 않았다.

## 보조 도구에서 바로 가져오기

[팔레트 아래의 가져오기](images/tip-import-footer-2026-12-28.png)는 기존 관리 메뉴와 같은 파일 선택기를 연다. 폭과 글꼴에 맞춰 두 버튼의 글자를 줄이고 아이콘과 한영 안내를 남긴다. [클래식 스킨 글꼴 24](images/large-keys-2026-12-28.png)에서 검토 창의 제목과 형식 표시 크기를 조정했고 확인과 취소 버튼을 같은 높이에 맞췄다.

| 가져오기 창에서 누르는 키 | 동작 |
| --- | --- |
| Ctrl 또는 Cmd + F | 검색창에서 전체 검색어 선택 |
| 검색 중 ↑·↓, Page Up·Down | 한 항목씩 이동하거나 현재 열 수만큼 이동 |
| 검색 중 Enter | 표시한 항목 선택·해제 |
| Ctrl 또는 Cmd + P | 모양과 획 미리보기 전환 |
| Ctrl 또는 Cmd + Enter | 선택한 항목 추가. 한글 조합 중과 드롭다운이 열린 동안 보류 |
| Esc | 주의 내역에서 목록으로 돌아가기, 검색창의 검색어나 선택 필터 지우기, 기본 화면에서 취소 |

[팔레트 검사](../apps/parfait/src/brushes.rs)는 폭 156~560pt 여섯 단계, 글꼴 13·18·24에서 하단 버튼의 겹침과 높이, 추가 메뉴 열기를 확인했다. [가져오기 검사](../apps/parfait/src/brushes/tips/tests.rs)는 410×520pt 글꼴 24에서 12개 팁을 이동해 두 개만 저장하고, IME 조합·확정과 반복 키, 주의 내역에서 선택 유지, 하단 정렬을 확인했다. 아래 최종 검사 15건 통과. macOS 별도 캐시에서 Graphite와 Classic 각각 정상 종료 표시 1을 확인했다. 실제 OS 파일 선택기는 자동 조작하지 않았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: image_import::formats::tests import_footer_and_add compact_library_category dropped_files_validate --test-threads=1
```

## 큰 글꼴의 내비게이터와 레이어

[Classic 글꼴 24 실행 화면](images/navigator-classic-2026-12-28.png) 오른쪽에 확대·회전 두 줄과 레이어 불투명도 증감 버튼이 모두 보인다. 숫자 입력란은 최대 표시 길이를 기준으로 공간을 잡고 필요한 경우에만 글자를 줄인다. 미리보기는 남은 높이에 맞춘다. 불투명도 슬라이더 양 끝은 손잡이 안쪽 2pt까지 0과 100을 유지한다.

[내비게이터 검사](../apps/parfait/src/navigator/tests.rs)는 폭 156·180·210·260pt, 높이 60·190·360pt에서 Graphite 12와 Classic 24를 확인했다. [팔레트 검사](../apps/parfait/src/panels.rs)는 글꼴 24에서 폭 180~360pt 다섯 단계의 레이어 불투명도와 증감 버튼, 합성 모드 위치와 그림 불변을 확인했다. 아래 관련 검사 14건 통과. macOS 별도 캐시 프로필의 정상 종료 표시 1을 확인했다. 사용자 설치 글꼴, 다른 운영체제의 배율, 실제 펜 입력은 미검증이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- navigator::tests:: navigator_pending_and_ready palette_contents_fit_narrow layer_controls::tests:: opacity_drag_from_existing opacity_arrows --test-threads=1
```

## 브러시와 설정 바로가기

**파일 → 가져오기 → 브러시 끝·프리셋 가져오기**는 그림을 열기 전에도 쓸 수 있다. 보조 도구 버튼과 같은 창을 연다. 저장 공간이 가득 찼거나 기존 설정을 읽지 못했을 때는 파일을 고르기 전에 이유를 보여 준다. **로고 → 프리셋**과 **편집 → 설정**에서 환경 설정, 단축키 파일, 도구 키 배치 비교로 바로 들어간다. 각 창을 열기만 해서는 현재 설정이 바뀌지 않는다.

[Graphite 14 실행 화면](images/brush-command-bar-2026-12-28.png)에서 저장 오른쪽의 붓과 화살표가 가져오기다. 화면 맞춤 오른쪽의 세 버튼은 각각 환경 설정 프리셋, 단축키 프리셋·파일, 도구 키 배치 비교다. 모두 선택 등록이며 기본 도구 모음과 기존 단축키는 유지한다.

| 커맨드 바·단축키 설정에서 찾을 명령 | 검색 예시 |
| --- | --- |
| 브러시 끝·프리셋 가져오기 | ABR, .gbr, Krita Bundle, 보조 도구 가져오기, Import Brushes |
| 환경 설정 프리셋 | 설정 프로필, Settings Profiles |
| 단축키 프리셋·파일 | 키맵, .pkeys, Import Shortcuts |
| 도구 키 배치 비교 | 클튜 단축키, CSP shortcuts, 포토샵 단축키 |

[가져오기 검사](../apps/parfait/src/brushes/tips/tests.rs)에서 빈 작업 공간 등록과 재실행, 직접 만든 ABR 두 팁과 PNG 한 팁의 동시 검토를 확인했다. [파일 선택기 검사](../apps/parfait/src/file_dialog/tests.rs)는 지정한 키가 한 번만 파일 창을 요청하고 취소해도 그림이 유지되는지 확인한다. OS 창의 응답은 테스트 대역을 썼다. [커맨드 바 검사](../apps/parfait/src/settings/command_picker/tests/search.rs)는 한영 검색으로 네 명령을 추가하고 설정을 저장한 뒤 재시작까지 확인했다. 관련 검사 32건 통과. macOS 별도 프로필의 정상 종료 표시 1을 확인했다. 실제 OS 파일 선택, Windows와 Linux, 타사 앱 원본 파일은 미검증이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: shortcut_search_uses direct_preset_commands import_command preset_command_search static_menu_catalog every_catalog_group palette_shortcuts_share_header defaults_cache_and_serialization_stay native_palette_drag_blocks local_shortcut_presets preference_profiles_save start_guide_routes import_footer_and_add application_mark_opens command_rows_keep_icons preset_registration_search --test-threads=1
```

## 브러시 내보내기

파일 → 기타 내보내기 또는 보조 도구 관리에서 ‘현재 프리셋 내보내기’를 선택하면 아직 저장하지 않은 조정도 반영한다. 보조 도구 행을 우클릭하면 현재 도구를 그대로 두고 저장된 브러시를 내보낼 수 있다. 단축키, 커맨드 바와 빠른 메뉴에서도 ‘브러시 내보내기’를 찾을 수 있다.

[내보내기 창](../apps/parfait/src/brushes/export.rs)에서 끝 모양과 예시 획을 비교한다. Cmd/Ctrl+Enter로 저장 위치를 고르고 파일 선택을 취소하면 같은 창에서 다시 시도한다. Esc는 창을 닫는다. 형식에 맞지 않는 확장자, 심볼릭 링크, 열어 둔 작업 원본과 보호 경로를 거부한다. 확장자를 자동으로 덧붙인 경로에 기존 파일이 있으면 중단한다. 확장자까지 직접 지정한 대상은 원자적으로 교체할 수 있다.

| 형식 | 저장하는 범위 |
| --- | --- |
| PBRUSH v9 | 모든 브러시의 이름, 브러시 설정과 속성 배치. 즐겨찾기는 제외한다. |
| PNG | 이미지 팁의 검은 잉크와 투명도 또는 흰 바탕의 회색조. 다시 읽을 때 각각 투명도와 어두운 부분을 선택한다. |
| [GIMP GBR v2](https://developer.gimp.org/core/standards/gbr/) | 이미지 팁의 8비트 단일 채널 마스크, UTF-8 이름, 폭 기준 정수 백분율로 환산한 기본 간격. |

PNG와 GBR은 Parfait에 저장한 최대 256px의 팁을 사용한다. 원본 파일의 고해상도 픽셀, 압력에 따른 변화와 회전 등은 포함하지 않는다. 직사각형은 다시 가져올 때 정사각형으로 여백이 붙을 수 있다.

macOS에서 [내보내기 검사](../apps/parfait/src/brushes/export/tests.rs)와 [재가져오기 검사](../apps/parfait/src/brushes/tips/tests.rs) 등 25건 통과. 직접 만든 256단계 마스크의 두 PNG 표현과 GBR·PBRUSH 왕복, 기본 간격, 410×520pt에서 파일 선택 취소와 재시도, 보호 경로를 확인했다. 별도 프로필에서 [Classic 24pt 화면](images/brush-export-large-2026-12-28.png)을 캡처하고 정상 종료를 확인했다. 파일 선택은 테스트 대역을 썼다. 실제 외부 앱 간 교환과 Windows·Linux 실기 검증은 남아 있다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::export:: brushes::tips:: manage_menu_keeps static_menu_catalog every_catalog_group palette_shortcuts_share_header defaults_cache_and_serialization_stay failed_cancelled_and_changed_targets shortcut_search_uses --test-threads=1
```

## 선택 영역으로 브러시 만들기

편집 → 소재 등록 → **레이어로 브러시 만들기** 또는 보조 도구 관리에서 연다. [만들기 창](images/canvas-brush-2026-12-28.png)에서 알파·어두운 부분·밝은 부분을 바꾸며 브러시 끝과 예시 획을 동시에 비교한다. 이름과 분류, 간격을 정한 뒤 **브러시 추가** 또는 Cmd/Ctrl+Enter로 저장한다. Esc로 취소한다. 도장처럼 일정한 크기로 반복하기 위해 초기값은 데코레이션, 간격 100%, 크기 필압 끄기다. 연속 10%와 넓게 150%도 고를 수 있다.

- 선택이 있으면 그 경계 안의 여백을 남긴다. 선택이 없으면 레이어에서 마스크를 반영한 뒤 투명한 바깥 여백을 잘라낸다. 선택이 비었거나 칠한 부분이 없으면 등록하지 않는다. 퀵 마스크와 마스크 편집 중에는 그림 썸네일로 돌아가야 한다.
- [기존 이미지 소재](../apps/parfait/src/local_materials.rs)는 합성 그림을 저장한다. [브러시 만들기](../apps/parfait/src/brushes/tips/canvas.rs)는 활성 레이어의 래스터 픽셀, 켜진 레이어 마스크와 선택 농도를 사용한다. 다른 레이어, 표시 불투명도, 클리핑, 합성 모드와 원본 색상은 제외한다. 그릴 때는 현재 색을 쓴다.
- [코어에서 공유한 읽기 전용 픽셀](../crates/parfait-core/src/image_edit/sample.rs)을 별도 작업 스레드에서 읽고 [기존 이미지 마스크 처리](../apps/parfait/src/brushes/tips/masks.rs)로 최대 256×256의 정사각형에 비율을 유지해 맞춘다. 전체 그림 합성, 원본 크기의 RGBA 사본, 클립보드와 임시 파일이 필요 없다. 처리 중 취소할 수 있다. 실제 최대 메모리와 처리 시간은 측정하지 않았다.
- 단축키와 커맨드 바에서 ‘선택 영역으로 브러시’, ‘Define Brush Preset’으로 검색한다. 표시 → 선택 범위 런처 설정에서 새 아이콘을 켜면 선택 직후 캔버스에서 열 수 있다. 설정 v84는 기존 11개와 16개 구성의 숨김 및 순서를 보존하고 새 버튼은 기본으로 숨긴다.

macOS에서 코어 2건과 앱 34건 통과. [410×520pt·24pt 글꼴 입력 검사](../apps/parfait/src/brushes/tips/tests.rs)에서 128 단계 알파·마스크·선택을 곱해 32가 되는 픽셀, 빈 선택, 여백, 이름 충돌, 취소와 저장 후 재실행을 확인했다. [런처 검사](../apps/parfait/src/selection_launcher/tests.rs)는 아이콘 클릭 시 그리기가 시작되지 않는지, 좁은 화면에서 줄바꿈과 저장된 설정 복원을 확인한다. 별도 프로필에서 직접 만든 96px 꽃 모양으로 Graphite 15pt 화면을 캡처하고 정상 종료를 확인했다. 실제 태블릿과 Windows·Linux는 미검증이다.

```sh
cargo test --locked --offline -j 1 -p parfait-core --lib -- image_edit::sample:: clipboard_respects_selection_mask --test-threads=1
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::export:: brushes::tips:: manage_menu_keeps static_menu_catalog every_catalog_group palette_shortcuts_share_header defaults_cache_and_serialization_stay preset_command_search_adds shortcut_search_uses selection_launcher::tests display_settings_roundtrip legacy_cache_upgrades --test-threads=1
```

## 브러시 ZIP 묶음

- 파일 → 기타 내보내기 → 브러시 묶음 내보내기 또는 보조 도구 관리에서 [저장된 브러시를 선택](images/brush-pack-2026-12-28.png)한다. 이름과 분류를 검색하고 획을 비교해 최대 64개를 한 ZIP에 담는다. 단축키와 커맨드 바에도 등록할 수 있다. 활성 브러시의 미저장 편집까지 옮기려면 먼저 프리셋으로 저장하거나 단일 브러시 내보내기를 쓴다.
- [내보내기](../apps/parfait/src/brushes/tips/pack.rs)는 묶음 전체에 같은 형식을 쓴다. PBRUSH는 이름·간격·필압·속성 배치를 보존한다. 즐겨찾기·분류와 단축키는 제외한다. 이미지 팁의 GBR은 이름과 반올림한 기본 간격을, PNG는 투명도 마스크를 보존한다. 이미지 팁이 없는 브러시가 섞이면 한 번에 선택 해제할 수 있다. 검색 중 숨은 선택도 포함한다. 저장은 한 번에 한 항목씩 별도 스레드에서 처리한다.
- ZIP을 끌어놓거나 브러시 끝·프리셋 가져오기에서 연다. [지원 형식](../apps/parfait/src/brushes/tips/formats.rs)은 PNG·JPEG·BMP·TGA·TIFF·WebP, RGB 8비트 PSD 통합 이미지, GBR·GIH·GIMP PAT, ABR 6·10의 지원되는 8비트 샘플, PBRUSH다. 폴더 안도 읽고 중첩 압축 파일은 건너뛴다. Krita BUNDLE은 따로 연다. 잘못된 브러시는 사유를 표시하고 정상 항목을 고를 수 있다. 대상 분류를 정해 등록하며 기존 이름과 겹치면 번호를 붙인다.
- [ZIP 읽기](../crates/parfait-storage/src/bundle/brush_zip.rs)는 디스크에 풀지 않는다. 경로 이상·중복, 링크, 암호화, 압축 구조나 읽은 항목의 무결성 오류는 ZIP 전체를 거절한다. 입력 합계 128 MiB, ZIP당 항목 1,024개 중 지원 파일 128개, 압축 해제 후 개별 16 MiB·합계 64 MiB, 이미지 디코딩 합계 256 MiB, 가져올 팁은 한 번에 128개까지다.
- 저장소 검사 9건과 [앱 관련 검사](../apps/parfait/src/brushes/tips/tests.rs) 31건 통과. 직접 구성한 여러 형식의 ZIP, 손상 및 취소, 410×520 pt·글꼴 24의 저장 창 대역과 재시도, 세 형식의 재가져오기, 새 프로필에서 다시 연 설정을 확인했다. macOS 격리 프로필에서 Graphite·글꼴 15로 위 화면을 캡처했다. 프레임당 획 두 개 제한을 유지하고 보이는 획이 준비되면 캡처한다. 실제 OS 파일 대화상자, 타 앱과의 교환, Windows·Linux와 실물 펜은 별도 검증이 필요하다.

```sh
cargo test --locked --offline -j 1 -p parfait-storage --lib -- bundle:: abr::tests --test-threads=1
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::export:: brushes::tips:: manage_menu_keeps static_menu_catalog every_catalog_group palette_shortcuts_share_header defaults_cache_and_serialization_stay preset_command_search_adds shortcut_search_uses failed_cancelled_and_changed_targets --test-threads=1
```

## 보조 도구에 끌어놓기

이미지 파일을 캔버스에 놓으면 기존처럼 별도 그림으로 연다. [보조 도구에 놓으면](images/brush-drop-2026-12-28.png) 브러시 가져오기에서 끝 모양·획·분류를 확인하고 선택한 것만 추가한다. 이미지와 ABR·GBR·GIH·BUNDLE·PBRUSH·ZIP을 한 번에 최대 64파일까지 함께 놓을 수 있다. 브러시 파일만 놓으면 메인 창 어디서나 검토 창으로 연결한다. SUT 직접 읽기는 지원하지 않는다. 프로젝트와 배치 파일은 메인 창에 따로 놓는다. PSD는 아래의 [통합 이미지 가져오기](#psd-통합-이미지와-마스크-일괄-변경)를 참고한다.

- [위치와 파일 종류 판정](../apps/parfait/src/file_opens/drops.rs)을 안내와 실제 드롭이 공유한다. [도킹과 떠 있는 팔레트](../apps/parfait/src/workspace.rs)의 보이는 영역을 사용하며 접힘·숨김 상태를 제외한다. 독립된 보조 도구 창에서는 좌표 없이도 팁을 받는다. 현재 편집이나 이동 도중에는 가져오기를 막는다.
- [모의 입력 검사](../apps/parfait/src/brushes/tips/tests.rs)에서 직접 만든 ABR 2팁과 PNG를 같은 검토 목록에 띄우고 작업 중 그림과 프리셋이 그대로인지 확인했다. 떠 있는 팔레트, 숨김 후 이미지 열기, 독립 창의 BMP와 편집 중 차단, 문서·SUT 안내도 확인했다. 파일 열기와 좁은 팔레트 회귀 포함 31건 통과. macOS Graphite 15 pt 별도 프로필로 위 화면을 확인했다. 캡처용 `--screenshot-once`와 `--brush-drop`은 포인터가 팔레트 위에 있다는 조건을 모의한다.
- Finder에서의 실물 드래그, 다중 모니터 배율, Windows·Linux 실기는 남아 있다. macOS와 Windows는 OS 드래그 중 위치 이벤트가 멈출 때를 위해 화면 좌표를 변환한다. Linux는 창에 전달되는 포인터 위치에 의존한다. 대상이 강조되지 않으면 보조 도구의 **가져오기**에서 여러 파일을 함께 고를 수 있다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- file_opens:: brushes::tips:: palette_contents_fit_narrow_widths solid_dock_scrollbars manage_menu_keeps --test-threads=1
```

## 도구 속성과 필압 설정

- [기본 12 pt 화면](images/properties-compact-2026-12-28.png)에서는 짧은 트랙과 촘촘한 배치를 유지한다. [속성 행](../apps/parfait/src/brush_widgets.rs)은 글꼴의 숫자 폭과 값의 범위를 기준으로 입력란을 고정한다. 공간이 부족하면 항목명을 위로 옮기고 트랙이 너무 짧으면 아래에 따로 둔다. 필압 설정은 활성 곡선과 비활성 점선으로 구분하며 버튼의 선택 상태도 전달한다.
- [Graphite 24 pt와 Verdana](images/pressure-graphite-2026-12-28.png)에서 [필압 설정](../apps/parfait/src/brush_details.rs)과 [반응 곡선](../apps/parfait/src/curve_editor.rs)을 확인했다. 한글은 내장 글꼴로 보완한다. 곡선 축의 여백은 실제 글자 폭을 반영한다. 작은 화면에서 설정 내용은 스크롤되고 저장·닫기는 하단에 남는다. [Classic 24 pt](images/stroke-classic-2026-12-28.png)에서 보조 도구 상세의 간격 방식 네 버튼, 간격과 분사 속도, 도움말 및 하단 동작을 확인했다.
- macOS 격리 프로필의 위 화면 3개와 관련 검사 32건 통과. 156 pt 폭·24 pt 글꼴과 260 pt 폭·12 pt에서 슬라이더·증감·필압·직접 입력·방향키를 조작하고 값 변경 시 트랙 좌표가 유지되는지 검사했다. 960×640 pt에서 세 필압 창과 상세 분류 여섯 개의 하단 버튼, 그림과 설정 보존을 확인했다. 큰 글꼴에서 팔레트 하단 속성은 스크롤해 사용한다. 다른 설치 글꼴·Windows·Linux·실제 펜의 조작감과 화면 읽기 프로그램은 미검증이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- curve_editor:: brush_widgets:: brush_details:: brush_stroke:: tool_sliders:: palette_contents_fit_narrow_widths solid_dock_scrollbars --test-threads=1
```

## 보조 도구 견본

**보조 도구 → ⋯ → 보조 도구 목록 크기** 또는 **환경 설정 → 도구 / 수식 키 → 브러시 견본**에서 바꾼다. 환경 설정 검색은 `끝 모양`, `brush tip`, `names only`를 지원한다. 미리 보고 취소하거나 저장한다. [환경 설정 프리셋](../apps/parfait/src/settings/preferences_ui/profiles.rs)의 **화면** 범위에 포함된다. 예전 설정은 획으로 연다.

- [획과 이름 · Classic 18 pt](images/sampleink-2026-12-28.png)는 저장된 설정의 획과 이름을 위아래로 분리한다. [끝 모양과 이름 · Graphite 24 pt](images/sampletips-2026-12-28.png)는 가져온 마스크의 투명도와 비율을 유지한다. 기본 끝은 모양·각도·경도를 적용해 한 점만 찍는다. [이름만 · Lagoon 24 pt](images/samplefinder-2026-12-28.png)는 도구 분류 아이콘과 이름을 표시하고 견본을 만들지 않는다.
- [보조 도구 목록](../apps/parfait/src/brushes.rs)은 화면에 보이는 견본만 한 프레임에 하나씩 갱신하며 입력 중에는 생성을 쉰다. [선택 표시](../apps/parfait/src/widgets.rs)는 왼쪽 선과 배경색을 사용하고 키보드 초점에는 밝은 테두리를 더한다. 같은 브러시를 다시 눌러도 편집 중인 크기 등이 유지된다. 저장된 값으로 돌아갈 때는 도구 속성의 복원을 쓴다.
- macOS 격리 프로필에서 기본 브러시 일부의 이름과 분류를 바꿔 위 세 화면을 확인했다. [전체·최근 검색](../apps/parfait/src/brushes/finder.rs)과 156·246·320·560 pt 목록에서 24 pt 글꼴과 끝 번호 구분, 원본 마스크 알파, 설정 초안 취소·저장·재시작·이전 형식과 프리셋 적용 등 관련 검사 49건 통과. 실제 외부 앱에서 만든 브러시와의 비교, Windows·Linux와 화면 읽기 프로그램은 남아 있다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tests:: brushes::tips::tests:: preference_profile list_density preference_changes_group palette_contents_fit_narrow_widths solid_dock_scrollbars --test-threads=1
```

## PSD 통합 이미지와 마스크 일괄 변경

**보조 도구 → 가져오기** 또는 보조 도구 팔레트 위에 PSD를 놓아 [통합 이미지를 검토](images/psd-tips-2026-12-28.png)한다. 캔버스 위에 놓으면 계속 그림으로 연다. 독립 팔레트와 일반 브러시 ZIP에서도 PSD를 받을 수 있다. 통합 이미지가 없는 PSD는 호환성을 켜서 저장하거나 PNG를 고르도록 안내한다. 단축키 설정에서 `PSD tip`, `PSD 통합 이미지`를 검색할 수 있다.

- [PSD 읽기](../crates/parfait-storage/src/psd/reader.rs)는 레이어 화소를 건너뛰고 원본 캔버스 크기의 저장된 RGB 8비트 합성만 사용한다. 레이어, 저장 선택, ICC 변환과 원본 브러시 설정은 가져오지 않는다. 투명도와 별도 저장 선택 채널을 구분한다. 최대 한 변 4096 px, 전체 입력 128 MiB, ZIP 안의 개별 파일 16 MiB, PSD 픽셀 처리량은 파일당 64 MiB·한 번에 256 MiB로 제한한다. [상세 범위](psd-interoperability.md#using-a-psd-as-a-brush-tip)
- 이미지가 둘 이상이면 검색 오른쪽의 [겹친 사각형 메뉴](images/psd-tips-large-2026-12-28.png)에서 검색 결과에 일괄 적용한다. 체크 아이콘으로 선택한 항목만 보이게 하면 그 안에서만 바뀐다. 각 방식의 변경 개수를 먼저 보고 **알파**, **어두운 부분**, **밝은 부분**을 고른다. **자동**은 각 이미지의 최초 값으로 되돌린다. 빈 마스크·숨긴 항목·비이미지 프리셋은 유지한다. [마스크 전환](../apps/parfait/src/brushes/tips/masks.rs)은 이미 계산한 값으로 견본과 중복 표시를 갱신한다.
- 저장소 14건, 앱 34건 통과. [저장소 검사](../crates/parfait-storage/src/psd/reader/tests.rs)는 네 압축 방식, 잘린 데이터, 저장된 합성 누락·무효 표시, 처리 한도와 취소를 확인했다. 기존 PSD 회귀 검사에서 저장 선택이 항상 사라진다고 가정한 부분을 수정해 기본 보존과 명시적 제외를 모두 확인한다. 두 경우 모두 합성 픽셀과 클리핑 결과가 같다. [앱 검사](../apps/parfait/src/brushes/tips/tests.rs)는 모의 파일 선택·드롭, 여러 형식과 손상 파일이 섞인 경우, ZIP, 원본·작업 중 그림 보존, 취소, 원본이 없어도 재시작 후 저장된 마스크를 재사용하는 경우를 포함한다.
- 직접 작성한 128 × 128 PSD 여섯 개를 macOS 별도 프로필에서 Graphite 16 pt와 Plum 24 pt로 확인했다. 실제 Photoshop·CSP 저장 파일과 실물 드래그, Windows·Linux 동작은 미검증이다.

```sh
cargo test --locked --offline -j 1 -p parfait-storage --lib -- psd --test-threads=1
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: file_opens:: psd_import:: shortcut_search_uses_menu_names --test-threads=1
```

## OpenRaster와 Krita 통합 이미지

보조 도구에 ORA와 KRA를 섞어 놓으면 [모양과 획을 검토](images/paintingtips-2026-12-28.png)하고 각 이미지의 알파나 명암을 선택할 수 있다. 캔버스에 놓으면 새 탭으로 열고, 파일 메뉴에서 [레이어로 배치](images/paintinglayer-2026-12-28.png)하거나 참조 그림으로도 읽는다. 단축키에서 `ORA tip`, `KRA 통합 이미지`, `Open KRA`, `Import ORA`를 찾을 수 있다.

[OpenRaster 파일 구성](https://www.openraster.org/baseline/file-layout-spec.html), [Krita 문서](https://docs.krita.org/en/general_concepts/file_formats/file_kra.html), [PRONOM](https://pronom.nationalarchives.gov.uk/fmt/999)을 참고했다. [읽기 코드](../crates/parfait-storage/src/bundle/painting.rs)는 mimetype과 필수 XML 항목 유무를 확인하고 루트의 `mergedimage.png`만 읽는다. XML 내용, 외부 참조, 원본 레이어, 애니메이션, ICC 변환은 처리하지 않는다. 통합 이미지가 없으면 미리보기로 대체하지 않고 안내한다. 브러시 ZIP 내부의 ORA·KRA도 열지 않는다.

- 파일 128 MiB, 내부 항목 4096개, 통합 PNG 32 MiB가 상한이다. 그림과 참조는 한 변 4096 px까지다. 브러시용 입력은 한 번에 128 MiB까지, 한 변 8192 px, 디코딩한 픽셀 64 MiB까지다. PSD와 ORA·KRA 팁의 합산 디코딩 예산은 256 MiB다.
- 직접 만든 시험 자료로 저장소 8건, [브러시](../apps/parfait/src/brushes/tips/tests.rs)·[이미지](../apps/parfait/src/image_import/tests.rs) 등 앱 35건 통과. 누락·잘못된 형식·취소·경로·크기, 드롭 위치, RGBA, 레이어 실행 취소, 원본 보존, 팁을 저장하고 원본 없이 다시 열기를 확인했다. macOS 별도 프로필로 Graphite 18 pt와 Plum 16 pt 화면을 확인했다. 실제 Krita·GIMP에서 저장한 작업 파일, Windows·Linux는 미검증이다.

```sh
cargo test --locked --offline -j 1 -p parfait-storage --lib -- bundle:: --test-threads=1
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: file_opens:: image_import::tests::painting image_import::tests::malformed image_import::tests::encoded shortcut_search_uses_menu_names --test-threads=1
```

## GIMP PAT 패턴

보조 도구의 가져오기에서 GIMP PAT를 선택하거나 파일을 창에 놓는다. 일반 ZIP의 PAT와 Krita 묶음에서 목록에 있는 `patterns/`의 PNG·PAT도 [같은 화면](images/patterntips-2026-12-28.png)에서 검토한다. 단축키에서 `.pat`, `GIMP Pattern`, `김프 패턴`을 검색할 수 있다.

- [GIMP PAT v1 공개 규격](https://developer.gimp.org/core/standards/pat/)에 따라 [헤더, 이름, 픽셀 수를 검사](../apps/parfait/src/brushes/tips/pattern.rs)한다. 8비트 회색조와 RGB, 각각의 알파 포함 형식을 읽는다. 파일당 16 MiB, 한 변 8192 px, 이름 영역 4096바이트까지다. 전체 RGBA 복사본 없이 타일 한 칸을 최대 256 px 마스크로 줄인다.
- 알파·어두운 부분·밝은 부분 중 한 가지를 골라 현재 그리기 색으로 쓴다. 원본 색과 반복 칠하기는 저장하지 않는다. Photoshop PAT는 지원하지 않으며 PNG로 변환해 가져올 수 있다.
- 직접 만든 자료로 [저장소](../crates/parfait-storage/src/bundle/tests.rs) 8건, [앱](../apps/parfait/src/brushes/tips/tests.rs) 34건 통과. 네 가지 구성의 픽셀, 잘못된 서명·헤더·UTF-8·크기와 잘린 입력, 취소, ZIP·묶음, 선택한 마스크를 원본 없이 다시 열기까지 확인했다. macOS 별도 프로필에서 Plum 18 pt로 여섯 패턴을 확인했다. GIMP·Krita 실제 출력 파일과 Windows·Linux는 미검증이다.

```sh
cargo test --locked --offline -j 1 -p parfait-storage --lib -- bundle:: --test-threads=1
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: file_opens:: shortcut_search_uses_menu_names --test-threads=1
```

## 브러시 형식 안내

**보조 도구 → … → 파일 형식·가져오기 도구**에서 앱 이름, 확장자, 옮기려는 설정이나 ‘끌어놓기’를 검색한다. **EN**과 **한글**로 안내 언어를 바꾼다. **브러시 파일 선택**에서 취소하면 안내로 돌아간다. 이 안내 창을 먼저 열었다면 이미지와 브러시를 함께 놓아도 된다. 안내를 닫은 상태에서는 보조 도구 팔레트로 놓으면 팁을 만들고 캔버스에 놓은 문서용 이미지는 새 그림으로 연다. .apng와 Netpbm은 항상 팁으로 검토한다.

가져오기 검토 중에는 제목 옆 책 아이콘이나 F1로 안내를 연다. Ctrl/Cmd+F로 검색하고 위아래 화살표로 이동한다. 검색 중 Esc로 검색어를 지운 뒤 다시 누르거나 F1을 누르면 선택한 팁을 유지한 채 검토로 돌아간다. 기존 검토를 새 파일로 덮어쓸 수 없다. SUT와 KPP 설정은 직접 가져오지 않는다. KPP가 섞인 경우 변환 안내를 남기고 지원하는 항목은 계속 검토한다.

[안내와 검색](../apps/parfait/src/brushes/tips/guide.rs), [팔레트 메뉴](../apps/parfait/src/brushes.rs), [검토와 드롭](../apps/parfait/src/brushes/tips/tests.rs) 등 36건 통과. 410×520 pt에서 24 pt 글꼴로 언어 전환, 파일 선택 취소와 다시 열기, 선택 유지, 혼합 드롭과 원본 보존을 확인했다. macOS 별도 프로필에서 `--screenshot-once`와 `--brush-formats`로 [Graphite 18 pt](images/formatguide-2026-12-28.png), [Plum 24 pt](images/formatguidelarge-2026-12-28.png)를 확인했다. 파일 대화상자와 드롭은 모의 입력으로 확인했고 Finder와 다른 운영체제의 실제 드롭은 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: file_opens:: manage_menu_keeps --test-threads=1
```

## 가져오기 전 이름과 간격

[검토 목록](images/edittipgrid-2026-12-28.png)의 연필 버튼이나 검색 결과에서 F2를 누르면 [개별 편집 창](images/tipspacing-2026-12-28.png)이 열린다. 새 이름은 32자까지 입력한다. 기존 도구의 한영 이름과 검토 중인 다른 이름은 검색으로 숨겨도 충돌을 검사한다. 원래 이름이 긴 PBRUSH는 이름을 유지하면서 간격만 조정할 수 있다.

간격은 팁 지름의 1~1000% 범위에서 입력하거나 끌어서 바꾼다. 연속 10%, 도장 100%, 넓게 150%로 바꿔 가며 획을 비교할 수 있다. 되돌리기 화살표는 처음 목록에 나타난 이름과 간격을 불러온다. 이름 칸에서 Enter 또는 **적용**으로 목록에 반영하고 Esc로 이번 편집을 취소한다. 처음 이름과 새 이름으로 검색할 수 있다. 선택 상태는 유지되며 **추가**를 눌러야 선택한 항목이 저장된다.

[편집 창](../apps/parfait/src/brushes/tips/edit.rs)과 [검토 흐름](../apps/parfait/src/brushes/tips/tests.rs) 등 관련 검사 34건 통과. 자체 제작 ABR를 중복으로 읽어 410×520 pt, 글꼴 24 pt에서 한글 조합 확정, 중복·길이 오류, F2와 화살표 이동, 간격 복원, 취소, 원본 파일 없이 재시작한 뒤 이름과 간격 유지를 확인했다. macOS 별도 프로필에서 자체 제작 ORA·KRA 견본을 사용해 Graphite 18 pt 목록과 Plum 24 pt 편집 창을 확인했다. 화면 재현 시 `--screenshot-once`와 `--preview-tip`에 `--edit-tip`을 더하면 첫 항목이 열린다. 실제 Photoshop·CSP 파일과 태블릿 입력 대조는 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::naming:: --test-threads=1
```

## 선택한 브러시 간격 일괄 변경

여러 팁을 검토할 때 원하는 항목을 체크하고 검색 옆 자 아이콘이나 **Shift+F2**로 연다. 현재 결과에 표시되는 선택만 다룬다. 숨긴 선택은 제외 수를 표시하며 간격이 바뀌지 않는다. **PBRUSH 포함**은 매번 직접 켠다. 기존에 등록한 브러시나 원본 파일은 수정하지 않는다.

첫 대상의 값을 기준으로 시작한다. 간격이 서로 다르면 바뀔 항목부터 보여 준다. 위아래 버튼이나 PgUp·PgDn으로 [연속 획](images/spacingresults-2026-12-28.png)과 [도장](images/spacingpreview-2026-12-28.png)의 변경 전후 수치와 예상 획을 확인한다. **각각 처음 간격으로 복원**은 개별 이름을 유지한다. 하단 버튼은 실제로 바뀌는 개수만 센다. Ctrl/Cmd+Enter로 검토 목록에 반영하거나 Esc로 취소한다. 목록의 **추가**를 눌러야 저장된다. 이때는 검색으로 숨긴 선택도 등록한다.

[일괄 편집](../apps/parfait/src/brushes/tips/spacing.rs)과 [검토 흐름](../apps/parfait/src/brushes/tips/tests.rs) 등 관련 검사 35건 통과. 자체 제작 ABR·GBR·PBRUSH로 410×520 pt, 글꼴 24 pt에서 미선택·검색 범위·취소, 개별 이름 보존, PBRUSH 포함 전환, 각 초기값 복원, 저장 후 재시작을 확인했다. macOS 별도 프로필에서 자체 제작 ORA·KRA·GBR 여덟 항목으로 Graphite 18 pt와 Plum 24 pt를 확인했다. `--screenshot-once`와 여러 `--preview-tip`에 `--batch-spacing`을 더하면 빈자리만큼 선택한 편집 창이 열린다. 실제 태블릿과 외부 프로그램의 획 대조는 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::naming:: --test-threads=1
```

## 단축키의 브러시 다시 연결

**단축키 설정 → 프리셋·파일**에서 저장한 키 배치를 선택하거나 PKEYS 파일을 가져온다. 현재 보조 도구에 없는 이름이나 같은 이름이 여러 개인 브러시마다 [기존 이름과 해당 키](images/linkbrushes-2026-12-28.png)가 표시된다. 목록에서 다른 이름과 겹치지 않는 브러시를 고른다. 한 브러시에 지정한 키는 함께 이동한다. 다른 항목에 이미 연결된 대상은 고를 수 없다. 연결 해제는 이번 선택을 지운다.

모든 연결을 마치면 전체 초안과 비교할 수 있다. 파일에서 빠진 명령은 키가 해제되므로 변경 목록을 먼저 확인한다. **돌아가기**는 이번 연결을 취소하고 **초안 교체**는 편집 중인 배치만 변경한다. **되돌리기**로 복원하거나 **적용 후 닫기**로 저장할 수 있다. 다음에 같은 연결을 쓰려면 교체한 초안을 새 이름으로 저장한다. 원본 프리셋이나 파일은 바뀌지 않는다. 이름이 정확히 하나 일치하면 기존처럼 자동으로 연결되므로 다른 붓에 같은 이름을 재사용할 때는 주의한다.

[해석과 검증](../apps/parfait/src/shortcuts/keymap/exchange.rs), [대상 선택](../apps/parfait/src/shortcuts/editor/exchange/links.rs), [작은 화면 검사](../apps/parfait/src/shortcuts/editor/tests/compact.rs) 등 33건 통과. 410×520 pt와 글꼴 24 pt에서 중복 이름 차단, 여러 키 연결, Esc, 연결 해제, 미리보기·되돌리기, 적용 후 재시작과 원본 보존을 확인했다. macOS 별도 프로필에서 자체 제작 PKEYS로 [Graphite 18 pt](images/linkbrushes-2026-12-28.png), [Plum 24 pt](images/linklarge-2026-12-28.png)를 확인했다. 화면 재현은 `--screenshot-once`에 `--shortcut-files --preview-pkeys <파일 경로>`를 더한다. Windows·Linux 실기와 실제 입력 장치 검증은 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::editor::tests shortcuts::keymap:: named_presets:: --test-threads=1
```

## 브러시 시트 분할

[직접 만든 예제 PNG](images/brush-sheet-sample-2026-12-28.png)를 보조 도구 팔레트에 놓고 **격자 분할…**을 누른다. 열 3, 행 2로 설정하고 **어두운 부분**을 고르면 [여섯 칸의 윤곽](images/sheetmasks-2026-12-28.png)을 볼 수 있다. 투명 배경에는 알파, 검은 배경에 흰 무늬가 있는 시트에는 밝은 부분을 쓸 수 있다. **분할 검토** 또는 Ctrl/Cmd+Enter를 누른 다음 등록할 팁만 선택한다. **원본으로…**에서 확인하면 분할 후 편집을 버리고 시트 한 장의 검토 상태로 돌아간다.

파일을 한 장만 열었을 때 지원하는 일반 이미지와 PSD·ORA·KRA의 저장된 통합 이미지를 사용한다. [가져오기 작업](../apps/parfait/src/brushes/tips/formats.rs)에서 방향을 반영한 이미지를 검토 중 보관한다. [분할 처리](../apps/parfait/src/brushes/tips/sheet.rs)는 원본 파일을 다시 열지 않고 각 칸을 먼저 자른 뒤 256px 이내로 줄인다. 칸은 왼쪽 위부터 가로 순서로 번호를 붙인다. 선택한 마스크에서 빈 칸은 번호를 건너뛰고 주의 목록에 표시한다. 이름과 간격은 시트 값에서 시작하고 각 팁을 별도로 편집할 수 있다. 폭과 높이가 나누어떨어지는 동일 크기 2~128칸을 지원한다. ZIP 내부나 여러 파일을 한꺼번에 연 경우, 임의 크기나 간격의 배치는 지원하지 않는다.

[관련 검사 36건](../apps/parfait/src/brushes/tips/tests.rs) 통과. 410×520 pt, 글꼴 24 pt에서 512×512 PNG를 읽고 원본 파일을 제거한 후 2×2로 나눠 한 픽셀 차이까지 확인했다. 분할 개수·나머지 오류, 취소, 빈 칸 번호, 원본 복원, 명암 반전과 재시작을 포함한다. 별도 macOS 프로필로 [Graphite 18 pt](images/sheetmasks-2026-12-28.png)와 [Plum 24 pt](images/sheetlarge-2026-12-28.png)를 확인했다. 화면 재현 시 `--screenshot-once`에 `--preview-tip docs/images/brush-sheet-sample-2026-12-28.png --sheet-grid 3x2`를 더한다. 실물 외부 앱 파일과 Windows·Linux의 분할 동작은 미검증이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::naming:: --test-threads=1
```

## 시트 여백과 칸 간격

[직접 만든 880 × 584 예제](images/brush-sheet-insets-2026-12-28.png)를 보조 도구에 놓고 **격자 분할… → 여백·간격**을 연다. 어두운 부분을 기준으로 3열 2행을 지정한다. 첫 줄 왼쪽·오른쪽·열 간격에 40, 24, 24를 넣고 둘째 줄 위·아래·행 간격에 20, 20, 32를 넣으면 점무늬를 제외한 256 × 256 여섯 칸이 남는다. 값을 접어도 적용하며 되돌림 아이콘은 여섯 값만 0으로 만든다. 한 줄인 축의 간격은 무시한다.

[치수 계산](../apps/parfait/src/brushes/tips/sheet/layout.rs)에서 픽셀이 남는 방향과 수를 알려 주고 잘못된 분할을 막는다. [미리보기와 추출](../apps/parfait/src/brushes/tips/sheet.rs)은 같은 원본 좌표를 사용한다. 단일 이미지의 균일한 격자만 지원하고 칸마다 다른 간격이나 불규칙한 윤곽을 자동으로 찾지는 않는다.

[관련 검사](../apps/parfait/src/brushes/tips/tests.rs) 포함 38건 통과. 410 × 520, 24pt에서 초기화 후 잘못된 치수 거부, 접은 상태의 추출, 네 칸 각각의 첫·끝 픽셀과 구분선 제외, 원본 파일 보존을 검사했다. Mac에서 별도 프로필로 [Graphite 18pt](images/sheetinsets-2026-12-28.png)와 [Plum 24pt](images/sheetinsetslarge-2026-12-28.png)의 분할선과 버튼을 확인했다. 두 실행 모두 정상 종료를 기록했다. 외부 앱에서 만든 시트와 Windows·Linux 실기 검증은 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::naming:: --test-threads=1
```

## 단축키 연결 대상 찾기

**단축키 설정 → 프리셋·파일**에서 이름이 달라진 브러시의 **브러시 선택…**을 누른다. [검색창](images/linkfinder-2026-12-28.png)에서 기본 브러시는 한글과 영문 이름, 사용자 브러시는 저장한 이름으로 찾는다. 대소문자와 공백은 무시한다. 팁 모양을 비교하고 ↑ ↓로 이동해 Enter로 연결한다. 다른 항목과 연결된 브러시나 이름이 중복된 후보는 건너뛴다. Esc는 검색창만 닫는다. 연결을 바꾼 뒤에도 **초안 교체 → 적용 후 닫기** 전까지 실제 키는 유지된다.

[검색 목록](../apps/parfait/src/shortcuts/editor/exchange/links.rs)은 한 번 그릴 때 화면에 보이는 팁 한 개까지만 새로 만들며 화면 밖의 텍스처는 목록을 갱신할 때 해제한다. [작은 창 검사](../apps/parfait/src/shortcuts/editor/tests/compact.rs) 등 34건 통과. 410 × 520, 24pt에서 한글 조합 확정 Enter와 실제 선택을 구분하고 결과 없음, 영문 검색, 선택·취소, 기존 연결 해제, 저장 후 다시 열기를 확인했다. macOS 별도 프로필의 Graphite 18pt와 [Plum 24pt](images/linkfinderlarge-2026-12-28.png)에서 후보와 키보드 안내를 확인했고 두 실행 모두 정상 종료했다. 팁 하나의 모양을 보여 주므로 간격과 필압에 따른 획 차이는 보조 도구에서 확인한다. 실제 IME와 화면 읽기 프로그램, 타 OS 실기는 미검증이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::editor::tests shortcuts::keymap:: named_presets:: --test-threads=1
```

## PNG 시트 내보내기

**브러시 묶음 내보내기…**에서 형식을 **PNG 시트**로 바꾼다. 검색 옆 소재 아이콘으로 이미지 팁만 표시하고 **결과 선택**을 누른다. 검색 밖의 선택도 유지하므로 이미지 팁이 없는 브러시를 이미 골랐다면 경고 옆 **해당 선택 해제**로 뺀다. **시트 배치…**에서 열 수와 투명·흰 배경을 고른다. [크기가 다른 팁 다섯 개](images/sheetsave-2026-12-28.png)와 [큰 글꼴의 기본 장식 팁](images/sheetsavelarge-2026-12-28.png)을 별도 macOS 프로필에서 확인했다. 두 실행 모두 정상 종료했다.

[시트 작성](../apps/parfait/src/brushes/tips/pack/sheet.rs)은 저장된 이미지 팁 1~64개를 목록 순으로 배치한다. 가장 큰 팁의 긴 변에 맞춰 정사각형 칸을 만들고 작은 팁은 확대하지 않는다. 양쪽 여백이 홀수 픽셀이면 오른쪽·아래가 한 픽셀 더 넓다. 한 변은 8192px 이내이며, 안내선과 체크무늬는 파일에 들어가지 않는다. 투명 배경은 검은색과 알파, 흰 배경은 명암으로 저장한다. 이름·간격·필압과 원래 팁별 크기를 유지하려면 ZIP에서 PBRUSH를 선택한다. PNG 시트를 다시 나누면 작은 팁에도 칸 크기만큼 여백이 남는다.

기본 파일명 `Parfait-sheet-3x2.png`에서 열과 행을 읽되 [크기 검증](../apps/parfait/src/brushes/tips/sheet.rs)을 통과한 정사각형 격자만 제안한다. 이름을 바꾸면 직접 지정할 수 있다. 축소 중 유일한 흐린 자국이 반올림으로 사라지더라도 [미리보기](../apps/parfait/src/brushes/tips/masks.rs)에 최소 농도를 남겨 분할을 열 수 있다. 분할에는 원본을 사용한다.

[앱 검사](../apps/parfait/src/brushes/tips/tests.rs) 포함 42건 통과. 410 × 520, 24pt에서 필터 선택과 배치, 뒤로 가기, 저장 취소·재시도, 5개 팁을 3열 2행으로 내보내고 두 배경 모두 재분할해 45개 마스크 픽셀과 빈 칸을 대조했다. 크기 제한과 빈 팁, 취소, 희미한 단일 픽셀과 완전 투명 입력도 확인했다. 외부 편집기에서 다시 저장한 이미지 및 Windows·Linux 실기는 미검증이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::export:: shortcuts::editor::tests::shortcut_search --test-threads=1
```

## GIH 내보내기

파일 → 브러시 묶음 내보내기… → GIMP · GIH에서 저장한 이미지 팁 1~64개를 고른다. GIH 설정…에서 이름과 순서·무작위·필압 중 하나를 고른다. 화살표로 순서를 바꾸면 맨 위에 표시되는 첫 팁의 간격도 바뀐다. [Graphite 18pt, 5개](images/gihexport-2026-12-28.png)와 [Plum 24pt, 2개](images/gihexportlarge-2026-12-28.png)는 macOS 별도 캐시에서 확인했다.

[GIH 파일 구조](https://developer.gimp.org/core/standards/gih/)와 [GBR v2](https://developer.gimp.org/core/standards/gbr/)에 맞춰 [1차원 파이프](../apps/parfait/src/brushes/tips/pack/pipe.rs)를 쓴다. GIMP의 [팁 전환](https://docs.gimp.org/3.0/en/gimp-using-animated-brushes.html), [sel0 매개변수](https://github.com/GNOME/gimp/blob/master/libgimpbase/gimpparasiteio.c)와 [첫 팁 간격 처리](https://github.com/GNOME/gimp/blob/master/app/core/gimpbrushpipe-load.c)를 참고했다. 각 GBR에는 원래 크기의 회색조 마스크와 이름, 너비 기준 정수 백분율로 환산한 기본 간격이 들어간다. 반올림에 따른 간격 차이가 생길 수 있다. 필압 옵션은 GIMP에서 팁을 고르는 방식이다. Parfait 필압 곡선과 동적 설정은 PBRUSH로 보관한다.

[다시 가져오기](../apps/parfait/src/brushes/tips/formats.rs)에서 묶음 이름과 전환 방식을 검색할 수 있다. 같은 이름이 반복되거나 비어 있으면 번호로 구별한다. Parfait에서는 개별 팁을 등록하며 한 획에서 자동 전환하지 않는다. 외부 GIMP에서의 실제 획과 Windows·Linux 실기는 미검증이다.

[앱 검사](../apps/parfait/src/brushes/tips/tests.rs) 포함 44건 통과. 410 × 520, 24pt에서 빈 이름 차단, 한글 이름, 필압 선택, 순서 교환, 저장 취소와 재시도를 확인했다. 헤더와 2 × 2 팁 두 개의 이름·순서·마스크·간격(43%, 18%)을 대조하고 새 프로필에 가져와 등록한 뒤 재시작했다. 잘못된 수량과 선택 순서, 취소도 검사했다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::export:: shortcuts::editor::tests::shortcut_search --test-threads=1
```

## Netpbm 마스크

[보조 도구 → 가져오기](images/netpbmtips-2026-12-28.png)에서 직접 고르거나 묶음 ZIP에 넣는다. Netpbm 파일은 캔버스에 놓아도 브러시로 연다. 일반 그림과 섞을 때는 보조 도구에 놓는다. 단일 파일은 격자 분할도 가능하다. [개별 마스크 메뉴](images/netpbmchannels-2026-12-28.png)에서 적용 전 모양을 비교한다. 흰 바탕의 먹선은 어두운 부분, 검은 바탕에 흰색으로 표시한 불투명 영역은 밝은 부분, 투명 배경은 알파를 고른다. 다른 형식의 이미지 팁에도 같은 [미리보기](../apps/parfait/src/brushes/tips/masks.rs)를 쓴다.

[PBM](https://netpbm.sourceforge.net/doc/pbm.html) P1·P4의 검은 비트와 행 끝 패딩, [PGM](https://netpbm.sourceforge.net/doc/pgm.html) P2·P5와 [PPM](https://netpbm.sourceforge.net/doc/ppm.html) P3·P6의 명암 범위와 상위 바이트 우선 순서, [PAM](https://netpbm.sourceforge.net/doc/pam.html) P7의 채널 구성을 [읽기 코드](../apps/parfait/src/brushes/tips/netpbm.rs)에 반영했다. PNM 확장자는 P1~P7 헤더로 구별한다. PAM은 흑백·회색조·RGB에 선택적으로 알파를 더한 표준 TUPLTYPE 한 줄이 필요하다.

파일당 한 장, 각 변 1~8192px, 단일 파일 16 MiB, 변환 후 최대 64 MiB, 작업당 PSD·ORA·KRA와 합산 256 MiB 제한이다. 최대 채널 값 1~65535를 8비트로 반올림한 뒤 기존 마스크 경로에서 최대 256px로 줄인다. 원본 색·감마·16비트 정밀도는 보존되지 않는다. 여러 장을 연결한 파일과 임의 PAM 채널은 지원하지 않는다.

[검사](../apps/parfait/src/brushes/tips/tests.rs) 포함 48건 통과. 직접 만든 P1~P7 데이터로 흑백 방향, 첫 픽셀이 공백 또는 #인 이진 입력, 16비트, 투명도, 잘못된 헤더·채널·크기·값, 잘린 파일과 취소를 확인했다. ZIP의 깨진 항목 하나와 유효한 네 항목을 구별했다. 410 × 520에서 PGM을 드롭한 뒤 밝은 부분을 골라 등록하고 원본 삭제 후 새로 열어 네 픽셀을 대조했다. macOS 별도 캐시에서 Graphite 18pt와 Plum 24pt를 확인했다. 외부 Netpbm 도구와 Windows·Linux의 실제 드롭은 미검증이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::export:: shortcuts::editor::tests::shortcut_search --test-threads=1
```

## GIMP VBR과 등록 전 크기

직접 작성한 [VBR 여섯 개](samples/vbr)를 보조 도구에 놓거나 ZIP으로 묶어 가져온다. [Graphite 18pt 검토 화면](images/vbrimport-2026-12-28.png)에서 한글 이름, 형식과 원·사각형·마름모의 한영 이름을 검색할 수 있다. 예를 들어 [별빛](samples/vbr/04.vbr)을 선택하고 연필 또는 F2를 누른 뒤 [원본 정보](images/vbrsize-2026-12-29.png)를 열면 원래 반지름, 각도, 종횡비, 경도, 간격과 변환한 초기 크기를 비교할 수 있다.

[GIMP VBR 사양](https://developer.gimp.org/core/standards/vbr/)과 [브러시 편집기](https://docs.gimp.org/3.0/en/gimp-brush-dialog.html), [반지름](https://developer.gimp.org/api/3.0/libgimp/method.Brush.set_radius.html), [꼭짓점](https://developer.gimp.org/api/3.0/libgimp/method.Brush.set_spikes.html), [회전](https://developer.gimp.org/api/3.0/libgimp/method.Brush.set_angle.html), [간격](https://developer.gimp.org/api/3.0/libgimp/method.Brush.set_spacing.html)의 범위를 참고했다. [변환 코드](../apps/parfait/src/brushes/tips/vbr.rs)는 1.0의 원형과 1.5의 세 모양을 독립적으로 계산한다. 4 KiB 이하의 UTF-8 파일만 받으며 한 작업에서 ZIP을 포함해 최대 128개를 생성한다. 반지름은 0.1~4000, 경도는 0~1, 종횡비는 1~20, 꼭짓점은 2~20으로 제한한다.

- 기본 크기는 지름에서 계산하며 회전한 사각형의 모서리가 잘리지 않게 여백과 간격을 보정한다. 적용 크기는 1~512px, 간격은 1~1000%다. 팁은 중심을 포함하는 65~255px 정사각형 마스크다. 32자를 넘는 이름은 줄이고 중복 이름은 구별한다.
- 경도·모양·비율·회전·꼭짓점은 마스크에 반영한다. 원본 매개변수의 재편집이나 VBR 내보내기는 지원하지 않는다. 필압은 Parfait 기본 설정을 쓴다. 실제 GIMP의 경계 농도·방향·별 모양·획 간격과 Windows·Linux 실기 비교는 남아 있다.
- 모든 형식의 [개별 편집](../apps/parfait/src/brushes/tips/edit.rs)에서 숫자 입력·드래그·절반·두 배로 등록 크기를 바꾼다. 처음은 크기만, 되돌리기 화살표는 이름·크기·간격을 복원한다. 획 예시는 최대 38px로 그리며 파일과 마스크 해상도는 바뀌지 않는다. 적용은 목록에만 반영된다. 체크한 브러시를 추가할 때 저장한다.

[관련 검사](../apps/parfait/src/brushes/tips/tests.rs) 51건 통과. 직접 만든 VBR로 회전, 반투명 경계, 크기·간격 제한, 잘린 필드와 잘못된 값, 취소, 손상된 ZIP 항목 분리, 한글 이름과 등록 후 원본 없이 다시 연 별 모양의 실제 도장 픽셀을 확인했다. 410 × 520 창에서 크기 편집·취소·초기화와 재시작도 확인했다. macOS에서 별도 캐시 프로필로 Graphite 18pt와 Plum 24pt를 확인했다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::export:: shortcuts::editor::tests::shortcut_search --test-threads=1
```

## 브러시 가져오기 키보드

기본 키 배치에서 **Ctrl/Cmd+Shift+B**로 파일을 선택한다. 기존에 저장한 키 배치는 그대로 둔다. 필요한 경우 단축키 설정에서 `Import brushes` 또는 `ABR`을 검색해 지정한다. 좁은 보조 도구 팔레트에서는 가져오기 이름을 우선 표시하고 공간이 더 줄면 커맨드 바와 같은 붓·화살표 아이콘으로 바뀐다.

[Classic 18pt](images/brushnav-2026-12-29.png)와 [Plum 24pt](images/brushnavlarge-2026-12-29.png)에서 [VBR 견본 여섯 개](samples/vbr)를 열었다. 검색란에 `GIMP 별빛`을 입력하면 형식과 이름을 함께 찾는다. 검토 창 하단의 키보드 아이콘은 단축키 안내를 연다. **EN**을 누르면 영어로 읽을 수 있다.

| 키 | 검토 창에서 하는 일 |
| --- | --- |
| Ctrl/Cmd+F | 여러 팁의 검색란으로 돌아가 검색어 전체 선택 |
| ↑ ↓, Page Up / Down | 검색 결과 한 항목 또는 한 줄 이동 |
| Enter | 검색 중 가리킨 팁 선택·해제. 여러 팁에서 이동 전에는 첫 결과에 적용 |
| F3, Shift+F3 | 선택한 항목만 표시하거나 현재 결과를 남은 자리만큼 선택·해제 |
| F4 | 이미지 팁의 비어 있지 않은 마스크 순환. 여러 팁은 검색란에서 이동 후 사용 |
| F6, Shift+F6 | 다음·이전 보조 도구 분류. 캔버스에서 브러시를 만들 때도 F4와 함께 사용 가능 |
| Ctrl/Cmd+Enter | 숨겨진 선택까지 포함해 등록 |
| Esc | 검색어, 필터를 차례로 지우고 검토 취소 |

기능 키가 시스템 동작에 연결된 키보드는 Fn을 함께 누른다. 실제 하드웨어의 기능 키 전달과 Windows·Linux 화면은 미확인이다. macOS 별도 프로필에서 실행 화면을 비교했다. [팔레트](../apps/parfait/src/brushes.rs)의 156~560pt 폭, [가져오기](../apps/parfait/src/brushes/tips/tests.rs)의 410×520pt 창에서 한글 조합, 선택만 보기 중 마지막 항목 해제, PGM 밝은 부분의 실제 픽셀과 연필 분류 등록을 검사했다. [모의 선택기](../apps/parfait/src/file_dialog/tests.rs)로 기본 키와 재지정한 키가 한 번만 열리고 취소 시 작품이 유지되는지 확인했다. 관련 검사 51건 통과.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: brushes::tests::import_footer file_dialog::tests::import_command shortcuts::keymap::tests::defaults_cache --test-threads=1
```

## 검토 중 파일 추가

브러시를 등록하기 전에 **파일 추가** 또는 **Ctrl/Cmd+O**로 다른 폴더의 브러시를 고르거나 검토 창에 파일을 놓는다. [Graphite 20pt](images/addfiles-2026-12-29.png)와 [Plum 24pt](images/addfileslarge-2026-12-29.png)는 물꽃 PGM을 먼저 열고 직접 작성한 VBR과 PBM·PNM 다섯 개를 더한 macOS 별도 프로필 실행 화면이다. 기존 선택 한 개는 체크된 채로 남는다. 흰 테두리는 새로 들어온 첫 팁을 가리킨다.

- **파일 추가**는 검토 목록만 늘린다. 새 항목은 체크하지 않는다. 이전 이름·간격·크기·마스크·선택·분류와 획 보기 상태는 유지한다. 이름 충돌 시 번호를 붙인다. [중복 검사](../apps/parfait/src/brushes/tips/duplicates.rs)는 선택하지 않은 채널까지 백그라운드에서 대조한다.
- 검색과 선택 필터는 새 팁을 볼 수 있도록 풀린다. 옆의 **N개 빼기**로 마지막에 추가한 팁들을 제거하면 이전 필터와 파일 한도가 복원된다. 기존 항목을 이후에 편집한 내용은 남는다. 되돌리기는 한 묶음까지다.
- **격자 분할**은 단일 이미지에서만 쓴다. 파일을 한 차례 더한 뒤 바로 빼면 디스크를 다시 읽지 않고 원본 분할 화면으로 들어갈 수 있다. 분할 결과, 개별 편집, 일괄 간격, 캔버스에서 만들기, 내보내기 창에서는 추가를 받지 않는다.
- [합산 한도](../apps/parfait/src/brushes/tips/formats.rs)는 검토당 64개 파일, 입력 128 MiB, 팁 128개다. 한 파일의 팁들이 남은 칸을 초과하면 해당 파일 전체를 제외하고 다음 파일을 시도한다. 일부만 성공한 경우 **주의**에서 이유를 본다. 등록은 기존 보관함 64개 중 남은 칸까지다.
- 파일 선택이나 읽기를 취소하면 [기존 검토](../apps/parfait/src/brushes/tips/append.rs)로 돌아간다. 등록할 때 로컬 저장이 실패하면 보관함을 되돌리고 검토 목록을 유지한다. 원인을 해결한 뒤 다시 등록할 수 있다. 미등록 목록은 앱을 종료하면 사라진다.

[관련 검사](../apps/parfait/src/brushes/tips/tests.rs) 등 52건 통과. 자체 제작 ABR·GIH·GBR·PNG·PGM과 손상 파일로 편집 보존, 원본 제거 후 마스크 변경과 저장 재시도, 읽기 완료 시점의 Esc, 128개 한도와 되돌리기를 확인했다. 파일 선택은 모의 대화상자, 드롭은 앱 입력 이벤트로 확인했다. 실제 Finder와 Windows·Linux 파일 관리자의 드래그는 미확인이다. 실행 화면은 별도 프로필에서 `--screenshot-once`와 `--preview-tip` 뒤에 `--append-tip`을 파일마다 지정해 재현한다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: file_dialog::tests::import_command file_opens::tests::drop --test-threads=1
```

## 환경 설정 파일 교환

그림을 연 뒤 [일러스트 작업 예제](samples/illustration.pprefs) 하나를 메인 창에 놓거나 **환경 설정 → 프리셋… → 파일 열기…**에서 고른다. 이름 입력 중이 아니면 Ctrl/Cmd+O도 쓸 수 있다. [변경 비교 화면](images/prefsfinal-2026-12-29.png)의 각 숫자는 달라지는 설정 수다. 맨 왼쪽 체크 표시로 전체를 선택하거나 해제할 수 있다. 파일 이름 왼쪽 ×는 로컬 목록으로 돌아간다.

**초안 반영** 또는 Ctrl/Cmd+Enter로 선택한 분류만 반영한다. 환경 설정에서 확인하기 전까지 취소할 수 있고, 다시 프리셋을 열어 **복원**하면 직전 초안으로 돌아간다. [초안 저장](images/prefsfinallarge-2026-12-29.png)은 이름을 붙여 이 기기에 보관한다. **초안 내보내기…**는 현재 초안의 네 분류를 모두 새 파일에 쓴다. 비교 중인 파일의 일부를 반영해 내보내려면 먼저 초안에 반영한 뒤 프리셋을 다시 연다.

[파일 처리](../apps/parfait/src/settings/preferences_ui/profiles/portable.rs)는 [허용 목록](../apps/parfait/src/settings/preferences_ui/profiles.rs)의 화면·도구·캔버스·레이어 설정만 담는다. 경로·개인정보·복구 설정·장치 필압·키 배치·팔레트 배치는 제외한다. v1 JSON 일반 파일, 16 KiB 이내이며 기존 파일을 덮어쓰지 않는다. 브러시 견본이 없는 이전 설정은 획으로 표시한다. 잘못된 버전, 알 수 없는 필드·값, 중복 도구 설정, 범위 초과는 거절한다.

macOS에서 단일 작업으로 관련 검사 9건 통과. [410×520 조작](../apps/parfait/src/settings/preferences_ui/tests/compact.rs), [단일·혼합 드롭](../apps/parfait/src/file_opens/tests.rs), 예제와 오류, 내보내기 제외 항목, 변경 선택·전체 해제, 취소·복원, 명령 검색을 확인했다. 별도 캐시의 Graphite 18pt와 Plum 24pt로 위 두 실행 화면을 확인했다. 파일 선택기는 모의 입력이다. Finder에서 실제 드롭과 Windows·Linux 실기 확인은 남았다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::preferences_ui::tests::compact::preference_profile settings::preferences_ui::profiles:: settings::tests::direct_preset settings::command_picker::tests::search::preset_command_search shortcuts::editor::tests::shortcut_search named_presets:: file_opens::tests::preference_file --test-threads=1
```

## 단축키 파일 놓기

그림이 열린 메인 창이나 단축키 설정 창에 .pkeys 한 개를 놓으면 [파일 이름과 변경 내용](images/shortcutdrop-2026-12-29.png)이 나타난다. **가져오기…** 또는 Ctrl/Cmd+O로 다른 파일을 고를 수 있다. 파일 이름 왼쪽 ×로 [로컬 프리셋](images/shortcutdroplarge-2026-12-29.png)에 돌아간다. **초안 내보내기…**는 현재 편집 중인 단축키를 저장한다.

누락된 브러시는 **브러시 선택…**에서 연결한다. **초안 교체** 또는 Ctrl/Cmd+Enter는 파일에서 빠진 단축키까지 해제하므로 변경 목록을 먼저 확인한다. **되돌리기**로 교체 직전 초안을 복원할 수 있다. **적용 후 닫기**를 눌러야 실제 단축키가 바뀐다. 파일을 읽지 못하면 직전 파일의 초안 교체도 비활성화한다.

[드롭 경로](../apps/parfait/src/file_opens/drops.rs)에서 혼합 드롭, 분리 팔레트, 키 입력·삭제 확인·브러시 수동 연결 중인 상태를 보호한다. [단축키](../apps/parfait/src/shortcuts/editor/exchange.rs)와 [환경 설정](../apps/parfait/src/settings/preferences_ui/profiles/portable.rs)의 파일 열기 키, 파일 이름과 닫기 UI를 [공유](../apps/parfait/src/settings_file.rs)한다.

macOS에서 관련 검사 27건 통과. [410×520, 24pt](../apps/parfait/src/shortcuts/editor/tests/compact.rs)에서 편집 중 드롭과 되돌리기, 파일 오류, 직접 연결한 브러시 보존, 키보드 열기·교체, 취소·재시작을 확인했다. [드롭 입력](../apps/parfait/src/file_opens/tests.rs)은 모의 OS 이벤트다. 별도 캐시에서 18pt Graphite와 24pt Plum의 실행 화면을 확인했다. 다른 운영체제와 실제 Finder 드롭은 미확인이다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::preferences_ui::tests::compact::preference_profile settings::preferences_ui::profiles:: settings::tests::direct_preset settings::command_picker::tests::search::preset_command_search shortcuts::editor::tests::shortcut_search named_presets:: file_opens::tests::preference_file shortcuts::editor::tests::compact:: shortcuts::keymap::exchange:: file_opens::tests::shortcut_drop --test-threads=1
```

## 스킨 파일 놓기와 비교

그림을 연 메인 창에 [바다 유리](samples/sea-glass.pskin) 파일을 하나 놓으면 **환경 설정 → 인터페이스 → UI 스킨**에서 색을 바로 확인한다. [이전과 파일 버튼](images/skindrop-2026-12-29.png)으로 직전 초안과 파일을 번갈아 본다. 점은 화면에서 쓰는 강조색이다. 마우스를 올리면 스킨 이름, 밝기와 지정 색을 확인할 수 있다. **가져오기 취소**는 마지막으로 연 파일 직전의 세 값만 되돌린다. **확인**은 현재 초안 전체를 저장하고 **취소**는 환경 설정을 열기 전으로 돌아간다.

[스킨 파일](../apps/parfait/src/settings/preferences_ui/exchange.rs)은 4 KiB 이하 JSON으로 v1은 기본 밝기, v2는 지정 밝기를 사용한다. 클래식은 고정 밝기를 쓴다. 다른 창을 편집하거나 잘못된 HEX를 입력한 동안 드롭을 차단한다. 여러 종류를 한 번에 놓거나 새 파일을 읽지 못해도 기존 초안과 비교 대상은 유지한다. [드롭 안내](../apps/parfait/src/file_opens/drops.rs)는 스킨·환경 설정·단축키·배치·브러시 아이콘을 구별한다.

macOS 별도 캐시에서 18pt와 [24pt](images/skindroplarge-2026-12-29.png) 화면을 확인했다. 24pt에서 밝기 조절이 밀려나던 문제는 좁을 때 파일 조작을 아이콘으로 줄여 해결했다. 글꼴에 따라 네모로 보이던 변경 목록 화살표도 직접 그린다. [410×520 설정](../apps/parfait/src/settings/preferences_ui/tests/compact.rs), [290px 폭 드롭 안내](../apps/parfait/src/file_opens/tests.rs), 손상 파일, 복원, 저장 후 재시작 등 17건 통과. 실제 OS에서 끌어놓기와 분리 팔레트의 실시간 색 동기화는 추가 확인이 필요하다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::preferences_ui::tests::compact::theme_skin settings::preferences_ui::tests::compact::brightness settings::preferences_ui::tests::compact::skin_ settings::preferences_ui::tests::compact::custom_accent settings::preferences_ui::tests::compact::compact_preferences_all settings::preferences_ui::tests::compact::preference_changes settings::preferences_ui::exchange:: file_opens::tests::preference_file file_opens::tests::shortcut_drop file_opens::tests::skin_drop file_opens::tests::raster_commands_and_narrow_drop --test-threads=1
```

## 등록 없이 브러시 변환

[가져오기 검토](images/convertreview-2026-12-29.png)에서 **변환**을 누르면 분류 자리에 [출력 형식](images/converttips-2026-12-29.png)이 나온다. 보관함 64칸이 꽉 차면 변환으로 시작한다. 검토 128개 중 숨겨진 선택을 포함해 한 번에 최대 64개를 저장한다. 파일 추가, 채널 선택, F2 이름·크기·간격 편집 후 Ctrl/Cmd+Enter로 진행한다. 기존 파일은 덮어쓰지 않는다. 저장 성공·취소·실패 후에도 선택이 남는다. **등록으로** 돌아가 남은 자리보다 많이 선택했으면 선택 수를 줄인 후 등록한다.

- PBRUSH ZIP은 Parfait에서 적용할 설정을 저장한다. 원본 ABR 동작, 즐겨찾기·단축키·분류는 포함하지 않는다.
- GBR ZIP은 이름과 기본 간격을, PNG ZIP은 검정색과 투명도로 팁 모양을 담는다. GIH는 순서와 전환 방식을 고를 수 있다. 원본 필압 곡선은 보존하지 않는다.
- PNG 시트와 GIH 배치에는 최대 256px로 축소된 마스크 크기를 쓴다. 직사각형 팁은 여백을 포함한다. 출력할 수 없는 항목은 선택에서 빼고 저장한다.

[변환 코드](../apps/parfait/src/brushes/tips/pack.rs)와 [회귀 검사](../apps/parfait/src/brushes/tips/tests.rs)를 확인했다. 관련 18건 통과. 1024×256 PNG에서 만든 256×256 시트의 모든 알파 값을 마스크와 대조했다. macOS 별도 프로필에서 직접 생성한 VBR 6개로 18pt 변환과 24pt 등록 화면을 확인했다. 타사 앱에서의 재사용과 Windows·Linux 실기는 미확인이다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips::tests::convert_ brushes::tips::tests::import_command brushes::tips::tests::canceled_read brushes::tips::tests::pack_ brushes::tips::tests::image_pack brushes::tips::tests::png_sheet_pack brushes::tips::tests::gih_exports brushes::tips::tests::append_ brushes::tips::tests::keyboard_filters brushes::tips::tests::guide_ brushes::tips::guide::tests:: brushes::tips::tests::sheet_split brushes::tips::tests::define_brush --test-threads=1
```

## 팁 하나를 단일 파일로 변환

[단일 GBR 변환](images/directstar-2026-12-29.png)처럼 **변환**을 열고 형식 목록의 **단일 · PBRUSH / GBR / PNG** 중 하나를 고른다. 검색에 가려진 팁을 포함해 정확히 1개를 선택해야 저장된다. 여러 개를 선택했다면 F3으로 선택한 항목만 보고 불필요한 체크를 해제한다. F2 편집창은 선택한 형식에서 남는 설정을 알려 준다. 새 파일 이름은 편집한 브러시 이름을 바탕으로 제안한다.

- F7로 등록과 변환을 오가면 마지막 출력 형식과 선택이 남는다. 보관함이 가득 차면 변환만 가능하다. F6과 Shift+F6은 등록할 때 분류를, 변환할 때 형식을 바꾼다. 한글 조합과 키 반복 중에는 전환하지 않는다.
- [파일 처리](../apps/parfait/src/brushes/tips/pack.rs)와 [관련 검사](../apps/parfait/src/brushes/tips/tests.rs) 24건 통과. 직접 만든 ABR의 두 번째 팁을 편집하고 세 파일을 각각 다시 열어 모양, GBR 이름·간격, PBRUSH 설정과 덮어쓰기 차단을 확인했다. macOS에서 직접 만든 별 모양 VBR로 Graphite 24pt 화면을 확인했다. 운영체제 저장창은 검사에서 모의했으며 GIMP에서의 재사용과 Windows·Linux 실기는 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::export::tests:: brushes::tips::tests::import_keys brushes::tips::tests::convert_ brushes::tips::tests::import_command brushes::tips::tests::canceled_read brushes::tips::tests::pack_ brushes::tips::tests::image_pack brushes::tips::tests::png_sheet_pack brushes::tips::tests::gih_exports brushes::tips::tests::append_ brushes::tips::tests::keyboard_filters brushes::tips::tests::guide_ brushes::tips::guide::tests:: brushes::tips::tests::sheet_split brushes::tips::tests::define_brush --test-threads=1
```

## APNG 프레임

[꽃잎 샘플](samples/Petals.apng)을 보조 도구에 놓으면 [8개의 모양](images/petaltips-2026-12-29.png)이 나온다. 프레임별로 알파나 명암을 고르고 등록하거나, F7로 변환해 GIH나 PNG 시트 등으로 저장할 수 있다. 브러시 검토에서는 .apng와 애니메이션을 포함하는 .png를 직접 또는 ZIP 안에서 읽는다. 캔버스의 .png 단독 드롭은 기존 그림 열기를 유지한다. .apng 단독 드롭은 브러시로 연다.

[W3C PNG 사양의 APNG 구조](https://www.w3.org/TR/png-3/#animated-png)를 참고해 [프레임 합성](../apps/parfait/src/brushes/tips/apng.rs)을 구현했다. 저장소에 이미 고정한 png 0.18.1로 픽셀을 읽고 부분 프레임 위치, 교체·겹치기, 유지·배경 지우기·이전 상태 복귀를 적용한다. 별도 표지와 완전히 투명한 프레임을 건너뛰며 원래 프레임 번호는 보존한다. 원본 색상 프로필, 재생 시간과 반복은 적용하지 않는다. 개별 팁으로 저장한다.

- 파일당 16 MiB, 1~128프레임, 각 변 2048 px, 채널당 최대 8비트. 표지를 포함한 전체 화면 RGBA 환산량은 파일당 64 MiB, 누적 256 MiB 예산을 적용한다. 메모리에는 한 장씩 합성하고 최대 256px 팁으로 축소한다.
- [합성·오류·저장 검사](../apps/parfait/src/brushes/tips/tests.rs) 포함 25건 통과. 직접 만든 RGBA 파일의 표지 유무, 반투명 겹침, 위치, 프레임 복원과 빈 칸 번호, 취소, 용량, 청크 손상, 잘린 파일, 혼합 ZIP, 등록 후 원본 없이 다시 열기를 확인했다. 별도 macOS 프로필에서 회색조·알파 꽃잎 샘플을 Lagoon 17pt로 확인했다. 외부 제작 앱과 Windows·Linux에서의 확인은 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips::tests::apng_ brushes::tips::tests::raster_tip brushes::tips::tests::drop_ brushes::tips::tests::sheet_split brushes::tips::tests::append_ brushes::tips::tests::convert_ brushes::tips::tests::netpbm_zip brushes::tips::tests::mixed_files brushes::tips::tests::guide_ brushes::tips::guide::tests:: brushes::tips::masks:: file_opens::tests::raster_commands_and_narrow_drop --test-threads=1
```

## 한 항목만 선택하고 복원

[꽃잎 8개 중 하나만 변환](images/solotips-2026-12-29.png)하려면 검색 결과에서 화살표로 이동한 뒤 F8을 누르거나 팁을 우클릭해 **이 항목만 선택**을 고른다. 검색 밖의 항목도 해제한다. F7로 변환을 열고 단일 형식을 골라 저장한다. 다른 팁도 같은 방식으로 저장한 뒤 **Shift+F8**이나 선택 수 옆의 화살표를 누르면 처음 체크가 돌아온다. 우클릭 메뉴에서 이름·크기·간격도 편집할 수 있다.

[선택 관리](../apps/parfait/src/brushes/tips/review.rs)는 마스크를 복제하지 않고 체크 상태만 한 단계 기억한다. 복원은 이름·간격·채널 변경을 되돌리지 않는다. 새로 추가한 팁은 추가 후 처음 한 항목만 선택할 때의 체크를 기억한다. 파일 추가를 취소하면 해당 팁의 기록도 제거한다.

[회귀 검사](../apps/parfait/src/brushes/tips/tests.rs) 포함 25건 통과. 410×520 화면에서 우클릭 메뉴, F8과 Shift+F8, 파일 추가와 취소, 24pt로 검색에 숨긴 체크를 포함한 선택 복원과 저장한 PNG의 알파 값을 확인했다. 별도 macOS 프로필에서 Plum 18pt로 선택과 복원 버튼을 확인했다. 실제 펜 보조 버튼과 Windows·Linux 실기 검증은 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips::tests::solo_ brushes::tips::tests::apng_drop brushes::tips::tests::drop_review brushes::tips::tests::import_keys brushes::tips::tests::convert_ brushes::tips::tests::import_command brushes::tips::tests::canceled_read brushes::tips::tests::pack_ brushes::tips::tests::image_pack brushes::tips::tests::png_sheet_pack brushes::tips::tests::gih_exports brushes::tips::tests::append_ brushes::tips::tests::keyboard_filters brushes::tips::tests::guide_ brushes::tips::guide::tests:: brushes::tips::tests::sheet_split brushes::tips::tests::define_brush --test-threads=1
```

## 큰 묶음을 나눠 변환

[83개 중 64개를 선택한 화면](images/brushranges-2026-12-29.png)에서 첫 파일을 저장하고 **65–83**을 눌러 나머지 19개를 다른 파일로 저장할 수 있다. **F5**는 다음 범위, **Shift+F5**는 이전 범위, **Shift+F8**은 원래 체크를 복원한다. 목록의 끝에서 다시 처음으로 돌아간다. 임의로 체크한 상태라면 첫 범위 또는 마지막 범위부터 시작한다. F3으로 선택만 볼 때는 범위 버튼을 숨긴다.

- 등록 화면에는 보관함 빈자리, 변환 화면에는 한 파일의 한도를 표시한다. [단일 파일](images/tipranges-2026-12-29.png)에서는 다른 팁을 누르거나 검색 결과에서 Enter를 눌러 한 개만 선택할 수 있다. 형식만 바꿀 때는 기존 체크가 사라지지 않는다.
- 검색 밖 체크는 **각 범위에 계속 포함**된다. 모든 팁을 중복 없이 나누려면 먼저 필터를 지운다. 결과마다 번호는 1부터 다시 매긴다. 용량이 다 차면 검색을 지우거나 F8로 한 개만 고른다.
- [범위 계산](../apps/parfait/src/brushes/tips/ranges.rs)과 [회귀 검사](../apps/parfait/src/brushes/tips/tests.rs) 포함 30건 통과. 직접 만든 GIH 128칸에서 64개씩 PBRUSH ZIP 두 개를 만들고 전부 다시 열어 각 알파 표식을 확인했다. 410×520에서 24pt 조작과 숨긴 체크, 남은 1개, 순환, 복원도 확인했다. macOS에서 Graphite 18pt와 Lagoon 24pt로 별도 프로필을 확인했다. Windows·Linux 실기와 외부 프로그램에서의 확인은 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips::tests::batch_pages brushes::tips::tests::filtering_ brushes::tips::tests::new_shapes brushes::tips::tests::solo_ brushes::tips::tests::apng_drop brushes::tips::tests::drop_review brushes::tips::tests::import_keys brushes::tips::tests::convert_ brushes::tips::tests::import_command brushes::tips::tests::canceled_read brushes::tips::tests::pack_ brushes::tips::tests::image_pack brushes::tips::tests::png_sheet_pack brushes::tips::tests::gih_exports brushes::tips::tests::append_ brushes::tips::tests::keyboard_filters brushes::tips::tests::guide_ brushes::tips::guide::tests:: brushes::tips::tests::sheet_split brushes::tips::tests::define_brush --test-threads=1
```

## 색상표 교환과 미리보기

문서가 열린 메인 창이나 색상 세트 편집 창에 [Dusk.hex](samples/Dusk.hex) 한 파일을 놓는다. 가져오기 버튼으로도 같은 미리보기가 열린다. 기존 편집 내용 뒤에 새 견본이 붙고 잘못된 파일을 열어도 편집 내용은 유지된다. **저장**은 세트만 확정하고 **색상 사용**은 선택한 색까지 적용한다. **취소**나 Esc로 편집을 버릴 수 있다. **내보내기**는 활성 세트 한 개를 즉시 기록하므로 이후 창을 취소해도 파일은 남는다.

- 기존 ACO v1·v2 RGB 및 GPL과 함께 아래 세 형식을 읽고 쓴다. 파일 하나당 최대 128 KiB, 기존 세트 포함 최대 16세트다. 24색을 채우거나 같은 색을 다시 만나면 다음 세트로 나누어 순서와 중복을 보존한다. 용량을 넘거나 여러 파일을 동시에 놓으면 부분 적용하지 않는다.
- ACT는 [Adobe 파일 형식 사양의 Color Table](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/)을 참고했다. 768바이트면 256색, 772바이트면 끝의 빅엔디언 색 수 1~256과 투명색 번호를 검사한다. 투명색 번호는 유효한 인덱스나 FFFF만 받는다. 투명색도 RGB로 읽는다. 쓰기는 772바이트, 투명색 없음으로 통일했다.
- PAL은 [Paint Shop Pro의 Jasc Palette File Format 부록](https://p2infohouse.org/ref/33/32014.pdf#page=330)을 참고했다. 텍스트 JASC-PAL 0100에서 색 수와 행 수가 맞고 각 성분이 0~255여야 한다. Parfait는 1~256색을 읽지만 구형 도구가 16색 또는 256색만 받으면 16색 세트를 내보낸다. RIFF PAL은 지원하지 않는다.
- HEX는 UTF-8 한 줄에 RRGGBB 또는 #RRGGBB 한 개를 받는다. 빈 줄과 첫 BOM은 허용한다. 내보낼 때는 # 없이 대문자 6자리로 쓴다.

[형식 구현](../apps/parfait/src/tools/recent_colors/palette.rs)과 [검사](../apps/parfait/src/tools/recent_colors/tests/palette.rs)를 확인했다. 아래 관련 검사 25건이 통과했다. 직접 만든 24색 샘플로 macOS 격리 프로필에서 [Plum 18](images/palettedusk-2026-12-29.png)과 [Graphite 24](images/palettedusklarge-2026-12-29.png)를 확인했다. 드롭은 합성 입력과 미리보기 경로로 확인했다. 실제 Finder 드롭과 외부 앱 간 왕복, Windows·Linux 실기는 남았다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- tools::recent_colors::tests::aco:: tools::recent_colors::tests::gpl:: tools::recent_colors::tests::palette:: tools::recent_colors::tests::sets:: tools::recent_colors::tests::swatch_editor file_opens::tests::swatch_drop file_opens::tests::preference_file file_opens::tests::skin_drop file_opens::tests::shortcut_drop file_opens::tests::raster_commands_and_narrow_drop --test-threads=1
```

## 마지막 색상표만 되돌리기

파일을 여러 번 추가한 뒤 미리보기 안내 줄의 **↶**를 누르면 마지막 파일로 생긴 세트들만 사라진다. 그 전에 고른 색과 세트, 내보내기 형식도 돌아온다. 세트를 둘러보거나 잘못된 파일을 다시 넣어도 취소할 수 있다. 견본이나 세트 내용을 직접 수정하면 이후 편집을 보호하기 위해 버튼이 사라진다. 이미 내보낸 파일은 유지된다.

[구현](../apps/parfait/src/tools/recent_colors/swatches/manager.rs)은 창이 열려 있는 동안 최근 한 파일의 전후 상태만 보관한다. 위 색상표 검사 명령으로 27건 통과. [잘못된 파일 이후 복원과 견본 편집 보호](../apps/parfait/src/tools/recent_colors/tests/palette.rs), [410×520에서 24pt 하단 버튼 상단선과 경계](../apps/parfait/src/tools/recent_colors/tests/sets.rs)를 확인했다. [macOS Graphite 24pt](images/paletteundo-2026-12-29.png)는 별도 캐시 프로필에서 같은 Dusk 파일로 촬영했다.

## 파일 형식과 가져오기 도구

**파일 → 가져오기 → 파일 형식·가져오기 도구** 또는 **보조 도구 → …**에서 연다. 단축키와 커맨드 바 설정에서 ‘파일 형식’ 또는 ‘Format Hub’를 찾아 등록할 수 있다. 기존 키 배치와 커맨드 바에는 자동으로 추가하지 않는다.

- 브러시와 이미지를 같이 놓거나 **브러시 파일 선택**을 누른다. 이 창과 보조 도구에서는 PNG·PSD도 브러시 팁으로 검토한다. 일반 캔버스에 문서용 이미지만 놓으면 그림으로 열린다. 애니메이션 PNG의 프레임을 분리하려면 보조 도구에 놓는다. 확장자가 .apng이거나 Netpbm인 파일은 캔버스에서도 팁으로 연다.
- 그림을 연 채 색상표, 키, 설정, 스킨, 배치 중 하나를 누른다. 예를 들어 .HEX를 검색하면 색상표로 이동할 수 있다. [견본](samples/Dusk.hex), [환경 설정](samples/illustration.pprefs), [스킨](samples/sea-glass.pskin), .pkeys 또는 .playout을 이 창에 하나만 놓으면 해당 편집기에서 미리 본다. 섞어서 놓으면 거절한다. 브러시 검토 도중 F1로 연 안내에서는 다른 편집기로 전환하지 않는다.
- [안내와 도구](../apps/parfait/src/brushes/tips/guide.rs), [드롭 판정](../apps/parfait/src/file_opens/drops.rs), [410×520 입력 검사](../apps/parfait/src/brushes/tips/tests.rs)를 함께 확인했다. macOS 격리 프로필에서 [Lagoon 18pt](images/filetools-2026-12-29.png), [Plum 24pt](images/formatsfinal-2026-12-29.png)를 확인했다. 아래 20건은 합성 입력을 포함한다. OS 파일 관리자 실제 드롭과 다른 OS에서의 표시·입력은 별도 확인이 필요하다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips::guide:: guide_picker_cancel format_hub import_command_ drop_on_visible_brush detached_brush_window native_palette_drag_blocks shortcut_search_uses_menu preset_command_search_adds static_menu_catalog manage_menu_keeps file_opens::tests::swatch_drop file_opens::tests::preference_file file_opens::tests::skin_drop file_opens::tests::shortcut_drop file_opens::tests::raster_commands_and_narrow_drop --test-threads=1
```
