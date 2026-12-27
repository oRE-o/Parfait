# Parfait UI와 기능 개발 기록

2026년 12월 27일 12시 29분부터 28일 0시 29분까지, 한국 시간 기준. [이전 인계](continuous-improvement-handoff-2026-12-27.md)와 [제품 방향](vision.md)을 바탕으로 작업한다. 작업표에서 먼저 할 일을 고르고 현재 코드와 대조한다. 기능을 마치면 사용 경로와 검사 결과를 기록하고 [다음 개선 과제](next-improvements.md)에서도 찾을 수 있게 연결한다. 실제 마우스·펜 및 OS 창 검사와 egui 모의 입력을 구분한다.

## 디자인 기준

- 그림 주변에서 가장 밝은 부분은 작품이 차지하게 한다. 도구와 레이어의 현재 선택, 키보드 초점, 적용 버튼에 강조색을 집중한다. 경고, 삭제, 드롭 경계와 사용자가 고른 레이어 색은 의미를 유지한다.
- 큰 장식과 불필요한 여백을 줄인다. 짧은 한국어 이름, 한영 검색, 아이콘 설명과 키보드 경로를 같이 제공한다. 작은 창에서 조절기를 줄이더라도 수치 입력과 확인·취소는 보이게 한다.
- 테마를 변경해도 문서, 캔버스 바탕, 브러시 잉크, 견본, 마스크 표시와 색 추출 값은 그대로 둔다. 저장소에는 앱 설정으로만 기록한다. 기존 사용자 단축키와 작업 배치는 유지한다.

## 작업표

- [x] **스킨 선택** — 네 가지 작업 화면 견본, 즉시 미리보기, 변경 전 복원과 기본값, 기존 프로필 호환, 한영 검색과 저장 후 재시작.
- [x] **작업 화면의 개성** — Parfait 로고와 제목줄, 활성 문서 탭, 커맨드 바와 팔레트 헤더의 우선순위를 다듬는다. 포인터를 올리거나 키보드로 이동할 때 상태가 구별되어야 한다. 좁은 열과 분리 창에서 드래그 영역을 지킨다.
- [ ] **스킨 사용자화** — 선택한 스킨과 별개로 강조색을 고르고 복원한다. 작은 배율에서도 글자가 읽히고 선택을 색 이외의 표시로도 구별할 수 있어야 한다.
- [ ] **설정 창** — 분류 목록 왼쪽 정렬, 섹션 간격과 버튼 우선순위, 검색 결과 없음, 변경 상태를 정리한다. 410×520 큰 글꼴과 넓은 화면에서 조합 입력·취소·저장 실패를 확인한다.
- [ ] **보조 도구** — 기본 브러시 이름의 한영 표시와 검색을 연결한다. 개인 이름과 파일 내 이름은 유지한다. 팔레트 너비에 따른 열 전환과 미리보기·텍스트 겹침도 살핀다.
- [ ] **브러시 등록** — 개별 브러시를 퀵 메뉴·커맨드 바에서 고른다. 복제·이동·앞 항목 삭제와 설정 취소 후 같은 브러시가 실행되고 잘못된 연결은 남지 않아야 한다.
- [ ] **이미지 배치** — 큰 이미지를 가져올 때 배율과 위치를 입력하고 보간 결과를 미리 본다. 원본 파일과 실행 취소, 투명 경계, 탭 전환과 메모리 상한을 확인한다.
- [ ] **색과 작업 공간** — 이름 있는 견본 세트, 색 도구의 도킹과 배치 전환을 살핀다. 다른 문서나 워크스페이스로 전환해도 잉크와 기록이 섞이지 않게 한다.
- [ ] **마감** — 남은 구현과 타블렛, 다중 모니터, PSD 왕복 등 별도 장비·앱 검증을 구분한다. 최종 코드와 원격 커밋을 확인하고 인계를 갱신한다.

## 검증 기록

### 스킨 선택

환경설정 → 인터페이스 → UI 스킨에서 그래파이트·라군·자두·클래식을 선택한다. 검색어로 ‘스킨’, ‘테마’, ‘UI Skin’, ‘Theme’와 각 스킨의 한영 이름을 사용할 수 있다. 선택한 작업 화면에 체크가 표시된다. 변경 전으로는 창을 열기 전의 스킨으로, 기본값으로는 그래파이트로 돌아간다. 확인 또는 Cmd/Ctrl+Enter로 저장한다. 취소하거나 창을 닫으면 저장된 색으로 돌아간다.

[스킨 정의](../apps/parfait/src/theme/skin.rs)와 [견본 선택기](../apps/parfait/src/settings/preferences_ui/skin.rs)는 그림 데이터와 독립적이다. [환경설정 버전 59](../apps/parfait/src/preferences.rs)는 버전 58 이하를 클래식으로 열고 새 프로필에는 그래파이트를 적용한다. 외부 스킨 파일과 밝은 테마는 후속 범위다.

[스킨 입력 검사](../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서 410×520 창에 UI 글꼴을 24로 설정했다. 한영 검색, 네 견본 클릭, 변경 전 복원, 기본값, 취소, 단축키 저장과 재실행, 글꼴·문서·배경·잉크 보존을 확인했다. 버전 58 프로필은 기존 글꼴과 클래식으로 복원되고 알 수 없는 스킨이 있는 설정은 덮어쓰지 않는다. macOS에서 관련 검사 34건이 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  theme::tests settings::preferences_ui::tests settings_apply_failure settings_drafts_cancel \
  theme_skin brush_editor_search_conflicts compact_shortcuts_filter registered_color_command \
  controller_ legacy_cache_upgrades preferences::tests::keymap_restart_ \
  every_menu_opens toolbar_dividers_follow compact_library painted_labels_follow --test-threads=1
```

[그래파이트 실행 화면](images/graphite-2026-12-27.png)은 `e1f5146`을 별도 프로필로 실행한 macOS 1440×920 창의 2배 해상도 캡처다. 네 견본과 현재 선택 체크, 표시 설정, 팔레트 여덟 개의 불투명도, 확인·취소가 한 창에 보인다. [이전 화면](images/preferences-2026-12-27.png)과 비교하면 빈 공간이 줄었다. 라군·자두·클래식은 모의 입력으로 검사했다. 좁은 단축키 입력 창에서 브러시 이름도 실제 프리셋 이름으로 표시하도록 고쳤다.

### 작업 화면의 개성

- [펜촉 모양의 P 로고](../apps/parfait/src/chrome/mark.rs)를 누르면 설정 메뉴가 열린다. 긴 문서 이름은 제목줄 폭에 맞춰 줄이고 마우스를 올리면 전체를 표시한다. 현재 문서 탭과 커맨드 바의 선택 항목에는 밑줄을 그린다.
- [팔레트 제목줄](../apps/parfait/src/workspace/header.rs)에 종류별 아이콘과 이동 손잡이를 표시한다. 제목을 두 번 클릭하거나 키보드로 제목에 초점을 두고 Enter를 누르면 접고 펼친다. 한 번 클릭하고 끌면 이동한다. 폭이 좁은 도구 아이콘 열에서는 손잡이 전체를 이동에 쓴다.
- 도구는 선택 표시를 왼쪽에 둔다. 레이어 목록에서는 다중 선택 중에도 현재 편집 중인 행에 펜촉과 밑줄을 표시한다. 레이어의 사용자 지정 라벨 색은 유지한다.

macOS에서 관련 검사 29건이 통과했다. [로고 메뉴와 Esc](../apps/parfait/src/menus/tests.rs), [도구 전환과 보기 반전](../apps/parfait/src/settings/command_bar/tests.rs), 팔레트 분리·복귀·크기 변경과 복원, 문서 탭 이동과 레이어 편집을 egui 입력으로 확인했다. [문서 탭 위치](../apps/parfait/src/document_tabs/tests.rs)는 실제 커맨드 바 하단과 캔버스 상단 사이에 있어야 하고 [분리 직후 높이](../apps/parfait/src/workspace.rs)는 창 크기에 맞춰 배분됐던 팔레트 높이와 같아야 한다. 이 두 검사의 고정 수치를 실제 배치에 맞춰 교체했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  workspace::header:: shared_header_ batched_tool_rail_drag native_header_input \
  header_context_menu drag_detaches solid_dock_scrollbars window_actions_ \
  settings::command_bar::tests eight_korean_menus every_menu_opens application_mark_ \
  parent_color_and_canvas_color tab_drag_reorders full_workspace_places_tabs \
  canvas_commands_follow double_click_renames check_shift_and_group compact_library --test-threads=1
```

[작업 화면 캡처](images/workspace-identity-2026-12-27.png)는 `8aa3a84`을 macOS에서 별도 프로필로 실행한 결과다. 환경설정을 닫은 1440×920 창을 2배 해상도로 확인했다. 제목줄, 활성 탭, 접힌 브러시 크기, 펜 도구와 현재 레이어 표시가 보인다. 분리된 OS 창을 다른 모니터로 옮기는 동작과 실물 타블렛은 별도 검증이 필요하다.

다음에는 스킨별 강조색을 독립적으로 바꿀 수 있게 하고, 클래식을 모서리 반경으로 판별하는 코드와 확인 버튼을 문구로 판별하는 코드를 개선한다. 캡처에서 기본 브러시 이름이 영어로 표시되고 도구 속성의 이름표가 획 일부를 덮는다. 보조 도구 작업에서 한영 이름과 긴 이름의 배치를 함께 살핀다.
