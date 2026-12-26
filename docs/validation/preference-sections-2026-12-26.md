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
