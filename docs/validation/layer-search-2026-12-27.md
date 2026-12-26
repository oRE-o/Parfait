# 레이어 검색 · 2026-12-27

[CLIP STUDIO PAINT의 레이어 검색](https://help.clip-studio.com/en-us/manual_en/180_layers/Search_Layer_palette.htm)에서 이름 및 종류 필터와 조건 포함·제외 방식을 참고했다. [Photoshop의 레이어 정리](https://helpx.adobe.com/sk/photoshop/desktop/create-manage-layers/get-started-layers/organize-layers-in-the-layers-panel.html)에서 구분 색상을 표시하는 방식을 참고했다. 결과 행은 기존 Parfait 레이어 팔레트와 같은 순서로 표시하고 이름 옆에 종류 아이콘을 배치했다.

## 사용 방법

- **창 → 레이어 검색** 또는 레이어 팔레트의 더보기 메뉴에서 연다. F1과 단축키 설정에서 ‘레이어 찾기’, ‘Find Layer’, ‘Layer Filter’로도 찾을 수 있다.
- 레이어 이름의 일부나 ‘벡터’, ‘type’, ‘group’과 같은 종류명을 입력한다. 이름을 비교할 때는 한글 정규화, 영문 대소문자와 공백을 처리한다. 이름에 종류명이 들어간 레이어를 제외하고 싶다면 종류 목록에서 직접 고른다.
- 구분 색상 목록에는 문서에서 사용한 색과 ‘없음’이 나온다. 사용자 지정 색상은 HEX로 표시한다. 표시와 잠금은 상위 폴더 상태를 포함하고 마스크는 해당 레이어의 마스크 유무를 검사한다. 폴더 접기는 숨김에 포함되지 않는다.
- **추가 조건**에서 참조, 밑그림, 투명 픽셀 잠금, 클리핑을 각각 포함하거나 제외한다. 폴더 또는 그 안의 레이어에서 열었다면 해당 폴더 아래로 검색을 제한할 수 있다.
- 같은 이름은 행 번호와 상위 폴더 경로로 구분한다. 검색칸에서 ↑ ↓로 이동하고 Enter, 더블클릭 또는 **선택**으로 확정한다. **결과 모두 선택**은 표시된 조건에 맞는 모든 레이어를 선택한다. 선택한 행의 상위 폴더가 펼쳐지고 레이어 목록이 해당 위치로 이동한다. 숨긴 레이어의 표시나 잠금은 그대로 유지된다.
- Cmd/Ctrl+F로 검색어를 교체한다. 검색칸에서 Esc는 입력한 검색어를 먼저 지우고 빈 칸에서 다시 누르면 닫는다. **초기화**는 조건까지 지운다. 취소하면 원래 선택과 접힌 폴더를 유지한다.

## 검사

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- layers::search layers::tests::folder_disclosure layers::tests::modifier_row layer_controls::palette_color settings::tests::command static_menu_catalog numeric_tracks_use cached_preferences_cover eight_korean_menus --test-threads=1
```

[검색 검사](../../apps/parfait/src/layers/search/tests.rs)는 한글 조합 중 방향키와 Enter, 분해형 한글, 영문 대소문자, 같은 이름의 레이어, 빈 결과, 조건 초기화, 폴더 범위, 사용자 색상, 편집 가능한 텍스트·벡터, 퀵 마스크를 다룬다. 960×640 전체 UI에 입력을 보내고 글꼴 24에서 긴 목록의 맨 아래 행으로 이동하는지, 960×512와 410×520 화면에서 버튼이 겹치지 않는지 검사한다.

[검색 창](../../apps/parfait/src/layers/search.rs)은 열 때 현재 문서의 레이어 정보만 읽는다. 픽셀과 마스크 버퍼는 복사하지 않는다. 선택 후 [레이어 목록](../../apps/parfait/src/layers.rs)에서 한 번만 스크롤한다. 전체 팔레트 숨김 모드에서는 모드를 유지한다. 별도 도킹과 여러 종류 동시 필터, 실제 OS 한글 입력기·독립 레이어 창·Windows·Linux 화면 확인은 남아 있다.

macOS의 egui 검사 13개와 Rust 형식, Git 공백 검사를 통과했다. 다른 버튼을 누른 직후 결과를 더블클릭하면 세 번 클릭으로 처리돼 확정되지 않는 상황을 재현했다. 같은 레이어를 연속 클릭한 경우에만 해당 입력을 받아들이게 수정하고 재검사했다.
