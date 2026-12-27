# 2026년 12월 27일 UI 개선 인계

이번 작업의 기준은 `60d09d7`부터 `9ac1484`까지다. 기능별로 로컬 브랜치에서 검증하고 main에 48번 병합했다. [진행 기록](next-improvements.md)에서 각 변경의 검증 범위와 관련 코드를 찾을 수 있다. 이전의 [12월 17일 인계](continuous-improvement-handoff-2026-12-17.md)는 당시 실행본에 대한 기록이다.

## 사용자가 먼저 시도할 흐름

| 하고 싶은 일 | 시작 위치와 동작 | 확인할 점 |
| --- | --- | --- |
| 익숙한 도구 키 쓰기 | **단축키 설정 → 도구 키…**에서 Parfait, CSP, Photoshop 중 하나를 골라 필요한 키만 추가한다. | [도구 키 묶음](validation/tool-key-presets-2026-12-27.md)은 일부 도구에 대응한다. 사용 중인 키는 기존 명령을 확인하고, 공유할 도구 키만 순환에 넣는다. |
| 명령 찾기 | **F1**에서 ‘자동 선택’, ‘Magic Wand’, ‘Image Size’ 또는 현재 키를 검색한다. Enter로 편집하고 지원하는 명령은 Shift+Enter로 퀵 메뉴에 등록한다. | [안내와 검색](validation/live-shortcut-guide-2026-12-26.md), [퀵 메뉴와 등록](validation/command-list-reorder-2026-12-27.md). [예정 메뉴](validation/menu-discovery-2026-12-26.md)는 환경설정 → 인터페이스에서 다시 볼 수 있다. |
| 펜과 지우개 전환 | **보조 도구 → 브러시 우클릭 → 단축키 설정…**에서 같은 키를 여러 브러시에 지정한다. 짧게 누르면 순환하고 길게 누르면 일시 전환한다. | [브러시별 단축키](validation/native-tool-shortcuts-2026-12-27.md#브러시별-단축키)는 로컬 설정에만 저장한다. [길게 누르기](validation/tool-shift-2026-12-27.md)는 새 프로필에서 300 ms다. 버전 54 이하에서 옮기면 꺼져 있으므로 환경설정에서 ‘툴 시프트’를 찾는다. |
| 작업 공간 정리 | **창 → 워크스페이스**에서 ‘선화’와 ‘채색’을 나눠 등록한다. 상단 명령은 Cmd/Ctrl을 누르고 끌어 정렬한다. | [배치 전환과 복귀](validation/named-workspaces-2026-12-27.md), [커맨드 바](validation/command-bar-drag-2026-12-27.md), [독립 팔레트 불투명도](validation/preference-sections-2026-12-26.md). |
| 색 비교하기 | **창 → 색 혼합 팔레트**에서 섞고 메인·서브 색을 지정한다. 캔버스에서는 스포이드를 드래그해 원래 색과 비교한다. | [혼합판](validation/color-mixing-2026-12-27.md)은 앱을 종료할 때까지 유지한다. [최근 색·고정 견본](validation/recent-drawing-colors-2026-12-27.md)은 재시작 후에도 남는다. [스포이드](validation/eyedropper-2026-12-27.md)는 놓을 때 확정한다. |
| 레이어 찾기 | **창 → 레이어 검색**에서 이름, 종류, 색과 마스크 조건을 조합하고 결과를 선택한다. | [검색과 다중 선택](validation/layer-search-2026-12-27.md) 후에도 [레이어 기본 설정](validation/layer-properties-2026-12-27.md)은 활성 레이어 하나를 편집한다. [마스크 표시 색](validation/mask-display-2026-12-27.md)은 그림에 찍히지 않는다. |
| 원본을 계속 편집하면서 사본 만들기 | **파일 → 복제 저장**에서 편집 정보를 유지할 때는 Parfait 프로젝트를, 한 장의 이미지로 보낼 때는 PNG·JPEG·BMP·TIFF·Targa·WebP를 고른다. | [작업 파일 사본](validation/save-image-copy-2026-12-27.md#편집-가능한-작업-파일-사본)은 새 파일로 저장한다. [추가한 네 형식](validation/flat-exports-2026-12-27.md)은 8비트 정지 이미지다. 레이어로 가져올 때 큰 이미지는 캔버스에 맞춰 줄이거나 원본 크기로 새 탭에 연다. |

## 검증과 한계

macOS에서 `9ac1484`의 개발용 실행 파일을 빌드하고 별도 데이터 폴더와 빈 문서로 환경설정을 열었다. [실행 화면 원본](images/preferences-2026-12-27.png)은 1440×920 창의 2배 해상도다. 검색창, 11개 분류, 분리 팔레트 8개의 상태·불투명도, 확인과 취소가 잘리지 않았다. [작은 창 검사](validation/compact-preferences-2026-12-27.md)는 410×520, 글꼴 크기 24에서 egui 입력을 모의했다. Windows와 Linux의 실제 표시, 여러 모니터를 넘는 도킹, 펜 입력은 검증이 남아 있다.

다음 디자인 검토에서는 환경설정 본문 아래의 넓은 빈 공간, 도구 속성과 보조 도구 사이의 높이 배분, ‘Round pen’ 등 기본 브러시의 한영 표시를 먼저 본다. 표시 이름을 번역할 때는 저장된 브러시 이름과 사용자가 바꾼 이름, 키 연결을 유지한다.

[브러시 단축키 관련 검사 56건](validation/native-tool-shortcuts-2026-12-27.md#브러시별-단축키)에 이어 최종 코드에서 아래 교차 검사 26건이 통과했다. [설정 버전 58](../apps/parfait/src/preferences.rs)과 이전 키 배정, 좁은 설정 창의 입력·초기화·취소, 작업 공간 복원, 마스크의 늦은 미리보기, 스포이드와 색상, 이미지 삽입·실행 취소, 프로젝트 사본과 원본 복구를 확인했다. 전체 테스트 수나 제품 간 호환율로 환산하지 않는다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  compact_preferences_ localized_picker_search_order toolbar_dividers_follow compact_picker_category \
  disabled_actions_cannot_fire register_switch_return legacy_upgrade_invalid brush_in_move_category previous_keymap_ownership \
  previous_preferences_keep mask_display_rejects_late ring_tracks_drag sliders_change_two_drafts \
  flat_exports_open_with_alpha file_exports::project::tests preferences::tests::legacy_cache \
  preferences::tests::unchanged_preferences version_32_control_tab_upgrade command_catalog_and_preferences \
  old_keymaps_keep_delete mask_menu_keys_and_preferences --test-threads=1
```

## 다음 작업

1. **독립 팔레트 입력을 먼저 확인한다.** 실제 한글 입력기로 검색어를 조합하고 Enter로 확정한다. 설정이 먼저 저장되지 않아야 한다. 분리 창에서 펜을 누른 채 지우개 키를 놓고 획을 마친 후 원래 도구가 복원되는지 본다. 다른 모니터에 옮긴 뒤 좌우 열 전체와 위아래 행의 삽입선, Esc 취소, 포인터 진입·이탈 시 불투명도를 비교한다.
2. **개별 브러시 등록을 확장한다.** 현재 [키맵](../apps/parfait/src/shortcuts/keymap.rs)은 보관함 순번으로 브러시를 참조하고 [목록 설정](../apps/parfait/src/settings.rs)은 정적 명령만 허용한다. 퀵 메뉴·커맨드 바 등록을 추가할 때는 앞 항목 삭제, 복제, 내보내기 후 재가져오기, 설정 취소와 재시작을 함께 다룬다. 다른 브러시로 키나 아이콘이 넘어가지 않아야 한다.
3. **가져오기와 교환을 검증한다.** [큰 이미지 배치](validation/flat-exports-2026-12-27.md#큰-이미지의-레이어-배치)에 자유 위치와 배율 입력, 보간 결과 미리보기가 남았다. [PSD 지원 범위](psd-interoperability.md)에 맞는 로컬 견본으로 CSP와 Photoshop에서 열기·편집·재저장 후 픽셀, 마스크, 폴더와 선택 채널을 대조한다. 고급 개체·CMYK·ICC·고비트 심도·PSB는 별도 과제다.
4. **반응성은 따로 측정한다.** 큰 문서에서 전체 선택과 불투명도 연속 변경, 큰 브러시·실행 취소·자동 저장을 겹쳐 [성능 기록](performance.md)과 같은 조건의 릴리스 측정을 남긴다. 프레임 지연과 메모리, 픽셀 일치, 복구 성공을 함께 보고한다. 이번 UI 검사에서 물리 펜 지연이나 다른 앱 대비 성능은 측정하지 않았다.
