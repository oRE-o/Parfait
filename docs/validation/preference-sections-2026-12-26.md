# 환경설정 항목 검색과 분리 팔레트 입력 — 2026-12-26

[CLIP STUDIO PAINT 환경설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Preferences.htm)과 사용자가 제공한 레이어/컷 화면처럼 왼쪽에 분류, 오른쪽에 관련 항목 묶음을 배치한다. [Photoshop 환경설정](https://helpx.adobe.com/photoshop/desktop/get-started/settings-and-preferences/adjust-preferences.html)의 분류 선택과 확인 흐름을 유지하면서 영어 이름으로도 찾을 수 있게 했다.

## 검색

- 분류명을 검색하면 해당 분류 전체를 보여준다. 항목 이름이나 별칭으로 찾으면 관련 묶음만 표시한다. 예를 들어 Navigator는 캔버스의 내비게이터 설정으로, Palette Opacity는 인터페이스의 분리 팔레트 설정으로 연결된다.
- Cmd/Ctrl+F를 다시 누르면 현재 검색어를 선택한다. 검색란에서 ↑와 ↓로 일치하는 분류를 순환하며 다른 페이지로 이동해도 편집 중인 값은 남는다. Esc는 검색어를 지우고, 빈 검색란에서 다시 누르면 설정을 취소한다.
- 입력기 조합 중에는 직전 결과를 유지한다. 검색 결과는 확정된 텍스트로 갱신한다.
- 분리 팔레트 설정과 팔레트 메뉴가 같은 불투명도 입력을 사용한다. 35와 35%를 모두 35%로 해석하고 20~100% 범위에서 한 번에 1%씩 조절한다.

## 검증

macOS에서 Ondo를 거쳐 관련 검사 9개를 한 번에 하나씩 실행해 통과했다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- preferences_ui::tests preference_search_navigates settings_drafts_cancel settings_apply_failure localized_picker_search palette_opacity header_context_menu_opens --test-threads=1
```

[egui 입력 검사](../../apps/parfait/src/settings/preferences_ui/tests.rs)에서 처음에는 한글 조합 중 아래 화살표가 입력란의 조합 범위를 바꿔 ‘필압’을 확정해도 태블릿 설정을 찾지 못했다. 입력기가 사용하는 방향키와 Enter를 조합 중에 편집기가 다시 처리하지 않도록 수정했다. 조합 중 Esc 이후 ‘필압’이 정확히 남고 설정 창도 유지되는 것을 확인했다.

960×640에서 UI 글꼴 크기 24로 한영 검색, 결과 없음, 같은 분류 내 검색어 교체, 검색란 초점과 방향키 순환, 초안 보존, 두 단계 취소를 확인했다. 그려진 문자열과 잘림 범위, 확인·취소의 클릭 영역을 검사했다. 불투명도는 숫자 해석과 기존 전환·독립 창 검사를 실행했다. 실제 macOS 한글 입력기의 후보 창, 독립 창에서 직접 숫자 입력, 다른 OS, 모든 분류의 큰 글꼴 배치는 추가 확인이 필요하다.

## 분리 팔레트 미리보기와 복원 — 2026-12-27

[CLIP STUDIO PAINT의 팔레트](https://help.clip-studio.com/en-us/manual_en/690_interface/Palettes.htm)와 [Photoshop의 플로팅 패널](https://helpx.adobe.com/photoshop/desktop/get-started/learn-the-basics/stack-floating-panels.html)은 도킹과 분리를 오가며 작업 공간을 구성한다. Parfait에서는 배치를 바꾸지 않고도 각 팔레트의 상태와 마우스를 밖으로 옮겼을 때의 불투명도를 한 화면에서 확인할 수 있다.

- 환경설정 → 인터페이스 → 분리 팔레트에 도킹, 앱 안, 독립 창, 숨김 상태를 표시한다. ‘독립 창’, ‘Floating Panel’, ‘Panel Opacity’로도 찾을 수 있다.
- 백분율을 클릭해 숫자를 입력하거나 슬라이더로 조절한다. 분리된 팔레트는 확인 전에도 바뀐 값을 미리 보여 준다. 마우스를 올리면 다시 100%가 된다. 도킹된 팔레트는 분리한 뒤에만 해당 값을 사용한다.
- 복사 아이콘은 한 팔레트의 값을 모두에 적용한다. 화살표 아이콘은 해당 팔레트만, ‘모두 100%’는 전체를 기본값으로 되돌린다. ‘불투명도 되돌리기’는 다른 설정 초안을 유지한 채 불투명도 변경을 취소한다.
- ‘확인’은 최신 배치에서 팔레트 이름별로 불투명도만 갱신한다. ‘취소’는 미리보기를 종료한다. 팔레트 제목줄의 우클릭 메뉴에서는 숫자를 바로 편집한다. 이 메뉴는 환경설정 초안을 거치지 않고 즉시 적용한다.

[환경설정 입력 검사](../../apps/parfait/src/settings/preferences_ui/tests/palette_opacity.rs)와 [독립 창 메뉴 검사](../../apps/parfait/src/workspace/opacity.rs)를 포함한 관련 검사 명령은 다음과 같다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- preferences_ui::tests settings_drafts_cancel settings_apply_failure palette_opacity detached_surface_alpha native_header_input header_context_menu_opens batched_tool_rail_drag tall_floating_palette version_23_adds_detachable_tools --test-threads=1
```

macOS에서 Ondo로 위 16개 검사를 통과했다. 960×640, UI 글꼴 24에서 숫자 칸을 눌러 3과 5를 차례로 입력하고 35% 표기와 버튼 잘림을 확인했다. 확인 직전에 창 좌표와 팔레트 순서를 바꾼 뒤 임시 설정 DB에서 앱 상태를 다시 열었다. 보조 도구는 35%와 새 창 좌표를, 편집하지 않은 도구 속성은 기존 55.7% 값을 유지했다. 별도로 35% 입력, 일괄 복사·개별 복원·전체 초기화·초안 취소, 미리보기 중 저장값 유지, 취소 후 표시 복귀를 확인했다.

독립 창은 240×320 egui 자식 뷰포트에 우클릭·숫자 입력·Enter 이벤트를 보내 35% 적용을 확인했다. 실제 OS 창과 다중 모니터, 좁은 도구 창 메뉴, Windows·Linux의 합성 결과는 추가 확인이 필요하다.
