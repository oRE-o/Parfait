# 단축키로 도구 일시 전환

[CLIP STUDIO PAINT의 Tool shift](https://help.clip-studio.com/en-us/manual_en/720_preferences/Preferences.htm)와 [Photoshop의 Spring-loaded tool shortcuts](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/spring-loaded-shortcuts.html)는 도구 키를 길게 눌러 잠시 사용하고 누르는 시간을 조절할 수 있다. Parfait에서는 도구를 누르는 즉시 바꾸고, 놓을 때 경과 시간으로 복귀 여부를 정한다. 손을 빠르게 움직여도 새 도구로 바로 그리기 위한 선택이다.

## 사용 방법

1. 환경설정 → 도구 / 수식 키 → **도구 단축키 길게 누르기**에서 켜거나 끈다. 설정 검색에 `길게 누르기`, `툴 시프트`, `Tool Shift`, `Spring-loaded Tool Shortcuts`를 입력해도 된다.
2. 메인 창에서 펜을 쓰다가 E를 짧게 눌러 지우개를 선택한다. 펜으로 돌아온 뒤 E를 길게 누른 상태로 지우고 키를 떼면 펜으로 돌아간다. 설정창의 예시와 F1 목록의 툴팁은 변경한 단축키와 설정을 반영한다.
3. I로 색을 골라 키를 떼면 새 색을 가지고 원래 도구로 돌아간다. 마우스나 펜이 눌린 채로 키를 먼저 떼면 현재 획이나 색 추출을 마칠 때까지 기다린다. 직접 다른 도구를 고르면 그 선택을 유지한다.
4. 새 프로필에서는 300 ms로 켠다. 설정 버전 54 이하의 프로필은 기존 사용 습관을 보존해 꺼 둔다. 100~2000 ms 사이에서 조절할 수 있다. **기본값으로**는 이 항목만 켜고 300 ms로 되돌린다. 취소하면 적용되지 않는다.

[입력 처리](../../apps/parfait/src/shortcuts/spring.rs)는 도구 명령에 할당된 키를 따른다. 독립 팔레트도 같은 설정을 사용한다. 분리 창에서 키를 누른 채 다른 창으로 포커스를 옮기는 경우, 실물 펜과 한글 입력기, 지연 시간의 체감은 별도 확인이 필요하다.

## 검증

[단축키와 캔버스 입력 검사](../../apps/parfait/src/shortcuts/spring/tests.rs)로 같은 키를 여러 도구에 지정한 경우, 반복 입력, 직접 선택 우선, 펜 설정과 검색 복원, 지우개 획 완료, 색 추출, 강제 설정 저장, 포커스 이탈과 탭 이동을 확인했다. [410×520, 글꼴 24의 egui 화면 검사](../../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서 한영 검색 결과, 초기화와 취소, 구버전 설정 전환을 확인했다. 연관 검사 20개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- spring shortcuts::tests shortcuts::guide::tests::quick compact_preferences_all_categories compact_preferences_gesture settings::gestures::tests shared_tools_cycle cached_preferences_cover palette_shortcuts_ --test-threads=1
```

## 독립 팔레트의 키 입력

환경설정에서 ‘독립 팔레트 단축키’, ‘분리 창 단축키’, ‘Palette Shortcuts’로 찾을 수 있다. 분리한 컬러 휠 등에서 도구 키를 눌러도 메인 창과 같은 시간 기준으로 탭과 길게 누르기를 구분한다. 입력을 받은 창의 시각으로 판정하므로 다음 메인 화면 갱신이 늦어져도 짧은 누름은 선택으로 남는다.

원래 창이 포커스를 잃거나 닫히고 다시 도킹되면 임시 선택을 취소한다. Esc와 탭 변경으로도 이전 도구로 돌아간다. 도구 명령은 팔레트에서 대기열에 넣고 메인 창에서 대상 문서와 창 상태를 확인한 뒤 실행한다.

[두 창 입력 검사](../../apps/parfait/src/shortcuts/palette/tests.rs)와 관련 검사 19개가 macOS에서 통과했다. egui 창 두 개를 모의 실행해 메인 창에 포커스가 없을 때의 임시 지우개, 400 ms 설정, 지연된 메인 창의 키 해제, 한 프레임 탭, 비활성화, 포커스 상실과 재도킹, Esc, 탭 변경을 확인했다. 410×520에서 설정 검색과 초기화·취소도 확인했다. 실제 OS 창 간 포커스 전달과 타블렛 동시 입력은 추가 검증이 필요하다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::palette shortcuts::spring shortcuts::tests native_palette_drag_blocks compact_spring_tools shared_tools_cycle --test-threads=1
```
