# 단축키로 도구 일시 전환

[CLIP STUDIO PAINT의 Tool shift](https://help.clip-studio.com/en-us/manual_en/720_preferences/Preferences.htm)와 [Photoshop의 Spring-loaded tool shortcuts](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/spring-loaded-shortcuts.html)는 도구 키를 길게 눌러 잠시 사용하고 누르는 시간을 조절할 수 있다. Parfait에서는 도구를 누르는 즉시 바꾸고, 놓을 때 경과 시간으로 복귀 여부를 정한다. 손을 빠르게 움직여도 새 도구로 바로 그리기 위한 선택이다.

## 사용 방법

1. 환경설정 → 도구 / 수식 키 → **도구 단축키 길게 누르기**에서 켜거나 끈다. 설정 검색에 `길게 누르기`, `툴 시프트`, `Tool Shift`, `Spring-loaded Tool Shortcuts`를 입력해도 된다.
2. 메인 창에서 펜을 쓰다가 E를 짧게 눌러 지우개를 선택한다. 펜으로 돌아온 뒤 E를 길게 누른 상태로 지우고 키를 떼면 펜으로 돌아간다. 설정창의 예시와 F1 목록의 툴팁은 변경한 단축키와 설정을 반영한다.
3. I로 색을 골라 키를 떼면 새 색을 가지고 원래 도구로 돌아간다. 마우스나 펜이 눌린 채로 키를 먼저 떼면 현재 획이나 색 추출을 마칠 때까지 기다린다. 직접 다른 도구를 고르면 그 선택을 유지한다.
4. 새 프로필에서는 300 ms로 켠다. 설정 버전 54 이하의 프로필은 기존 사용 습관을 보존해 꺼 둔다. 100~2000 ms 사이에서 조절할 수 있다. **기본값으로**는 이 항목만 켜고 300 ms로 되돌린다. 취소하면 적용되지 않는다.

[입력 처리](../../apps/parfait/src/shortcuts/spring.rs)는 도구 명령에 할당된 키를 따른다. 독립 팔레트에서 시작한 키 입력은 기존 단발 명령으로 처리한다. 분리 창에서 키를 누른 채 다른 창으로 포커스를 옮기는 경우, 실물 펜과 한글 입력기, 지연 시간의 체감은 별도 확인이 필요하다.

## 검증

[단축키와 캔버스 입력 검사](../../apps/parfait/src/shortcuts/spring/tests.rs)로 같은 키를 여러 도구에 지정한 경우, 반복 입력, 직접 선택 우선, 펜 설정과 검색 복원, 지우개 획 완료, 색 추출, 강제 설정 저장, 포커스 이탈과 탭 이동을 확인했다. [410×520, 글꼴 24의 egui 화면 검사](../../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서 한영 검색 결과, 초기화와 취소, 구버전 설정 전환을 확인했다. 연관 검사 20개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- spring shortcuts::tests shortcuts::guide::tests::quick compact_preferences_all_categories compact_preferences_gesture settings::gestures::tests shared_tools_cycle cached_preferences_cover palette_shortcuts_ --test-threads=1
```
