# 이름을 붙인 워크스페이스 — 2026-12-27

[CLIP STUDIO PAINT의 워크스페이스 등록과 관리](https://help.clip-studio.com/en-us/manual_en/690_interface/Register_and_manage_your_workspace.htm)와 [Photoshop의 사용자 작업 영역 저장](https://helpx.adobe.com/photoshop/desktop/get-started/learn-the-basics/save-custom-workspaces.html)을 참고했다. Parfait에서는 팔레트 배치를 전환해도 그림과 단축키, 브러시는 유지한다.

## 사용 흐름

1. 팔레트를 원하는 위치에 놓고 창 → 워크스페이스 → 워크스페이스 등록에서 ‘선화’처럼 이름을 붙인다. Enter 또는 등록을 누른다. 마찬가지로 ‘채색’ 배치를 만든다.
2. 같은 메뉴의 저장된 이름을 눌러 바로 전환한다. 직전 팔레트 배치로 전환을 누르면 전환이나 초기화 전의 배치로 돌아간다. 이 기록 하나는 현재 실행 중에만 유지한다.
3. 워크스페이스 관리에서 기존 항목을 골라 이름을 바꾸거나 현재 배치로 교체하거나 삭제한다. 교체와 삭제는 확인을 거친다. 저장은 목록 변경을 반영하고 전환은 편집한 목록을 저장하면서 선택한 배치를 적용한다. 취소는 목록과 화면을 유지한다.
4. 단축키 설정에서 Save Workspace, Switch Workspace, Previous Workspace 또는 작업 영역, 작업 공간, 배치 복원으로 검색해 명령에 키를 지정할 수 있다.

## 저장과 보호

- 로컬 환경설정 버전 44에 최대 16개를 기록한다. 이전 버전은 기존 배치를 유지하고 빈 목록에서 시작한다. 이름은 공백 정리와 유니코드 정규화 후 최대 40자이며 영문 대소문자나 한글 조합 방식만 다른 중복 이름을 막는다.
- 열 너비, 팔레트 순서와 도킹 위치, 행과 열 구성, 크기, 접힘과 표시, 독립 창의 위치와 마우스 밖 불투명도를 저장한다. 일시적인 전체 숨김, 드래그·리사이즈 상태, 스크롤 위치와 입력 캐시는 제외한다.
- 목록과 현재 배치를 같은 설정에 저장한다. 쓰기가 실패하면 이전 화면과 목록을 유지하며 설정 창에서 다시 시도할 수 있다. 유효하지 않은 배치가 있는 설정 파일은 덮어쓰지 않는다.

## 검사

macOS에서 Ondo와 단일 작업으로 다음 10개 검사를 실행해 통과했다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- workspace::saved static_menu_catalog palette_shortcuts_route display_settings_roundtrip legacy_cache_upgrades cached_preferences_cover eight_korean_menus side_docking_preview named_workspace_submenu --test-threads=1
```

- [메뉴 검사](../../apps/parfait/src/menus/tests.rs)에서 960×640 egui 화면의 창 → 워크스페이스 → 등록을 누르고 Enter로 저장했다. 저장된 이름을 눌러 전환하고 직전 배치, 초기화, 직전 배치 순으로 열 너비를 확인했다.
- [등록·복원 검사](../../apps/parfait/src/workspace/saved/tests.rs)에서 선화와 채색을 등록하고 관리 창에서 전환했다. 삭제 후 취소와 삭제 후 저장을 각각 확인했다. 다시 열어 목록과 독립 창 배치 데이터를 비교하고, 그림과 키 설정 보존 및 한글 중복 이름 처리를 확인했다.
- 버전 43 설정에서 배치 유지, 손상된 배치 보호, 설정 파일 쓰기 실패 시 목록·현재 배치 복구와 재시도를 확인했다.

## 관리 창과 독립 팔레트 복원 후속 검사

[Photoshop의 저장된 작업 영역 복원](https://helpx.adobe.com/au/photoshop/desktop/get-started/learn-the-basics/restore-workspaces.html)과 [CLIP STUDIO PAINT의 워크스페이스 관리](https://help.clip-studio.com/en-us/manual_en/690_interface/Register_and_manage_your_workspace.htm)를 참고했다. Parfait에서 배치 이름을 다시 선택하면 명시적으로 등록하거나 교체했을 때의 팔레트 구성을 불러온다.

- 관리 창을 열면 현재 배치와 일치하는 행까지 스크롤한다. ↑와 ↓로 선택하고 Home과 End로 처음과 마지막에 이동한다. 선택 행에서 Enter를 누르거나 행을 두 번 클릭하면 전환된다.
- F2로 이름 전체를 선택하고 Enter로 변경한다. 편집 중인 이름은 다른 행을 눌러도 사라지지 않는다. Esc는 편집 중인 이름이나 교체·삭제 확인부터 취소한다. 교체와 삭제 확인에는 대상 이름도 표시한다.
- [독립 팔레트 위치 복원](../../apps/parfait/src/workspace/restore.rs)은 운영체제가 이전 위치나 크기를 늦게 보고할 때 저장한 배치가 곧바로 바뀌지 않게 한다. 목표 위치와 크기를 한 번 요청하고 최대 350ms 동안 응답을 기다린다. 사용자가 포인터로 조작하거나 운영체제가 위치를 조정하면 실제 위치를 다시 따른다. 접힌 팔레트의 펼친 높이도 보존한다.

macOS에서 단일 작업으로 다음 검사 9개가 통과했다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- workspace::saved workspace::restore named_workspace_submenu native_header_input preference_comparison_covers side_docking_preview --test-threads=1
```

[960×640 화면 입력 검사](../../apps/parfait/src/workspace/saved/tests.rs)에서 16개 목록의 마지막 행과 첫 행이 표시 범위에 들어오는지 확인했다. 이름 편집과 취소, 배치 교체 취소와 확인, 재시작 후 저장값, 키보드 전환과 더블클릭 전환을 검사했다. 독립 창은 egui 자식 창 입력으로 이전 좌표와 새 좌표, 크기만 늦게 바뀌는 경우, 음수 좌표, 운영체제 위치 보정과 사용자 개입을 재현했다.

실제 다중 모니터에서 창의 위치가 다른 두 배치를 번갈아 전환하는 검사, 한글 입력기 후보 확정, Windows와 Linux는 남아 있다.
