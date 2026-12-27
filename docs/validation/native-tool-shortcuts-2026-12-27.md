# 보조 도구 단축키와 검색

[CLIP STUDIO PAINT 단축키 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Shortcut_Settings.htm)의 도구 선택과 [Photoshop의 선택 윤곽 도구](https://helpx.adobe.com/photoshop/desktop/make-selections/get-started-selections/make-selections-with-marquee-tools.html)의 M 키 순환을 참고했다.

## 사용 방법

보조 도구 목록에서 선택·도형·문자 등의 행을 우클릭해 **도구 단축키 설정…**을 연다. F1에서 `Magic Wand`, `다각형 올가미`, `Paint Bucket`, `문자 도구` 등으로 검색해도 된다. Enter로 단축키 설정을 열거나 Shift+Enter로 퀵 메뉴 등록을 연다. 도구를 선택한 뒤 캔버스에서 조작을 시작한다.

새 설정의 기본 배치는 다음과 같다. 각 키를 짧게 다시 눌러 순환하고 길게 누르면 [도구 일시 전환](tool-shift-2026-12-27.md)을 적용한다.

| 키 | 도구 |
|---|---|
| M | 직사각형 선택 → 타원 선택 |
| L | 올가미 → 꺾은선 선택 |
| W | 다른 레이어를 참조하는 자동 선택 |
| G | 다른 레이어를 참조하는 채우기 → 선형 그라데이션 |
| U | 직사각형 → 타원 |

기존 키맵에는 새 기본키를 자동으로 추가하지 않는다. 원하는 명령만 지정하거나 단축키 설정에서 해당 명령의 기본 키를 복원한다. 텍스트는 기존 도구 순환 키 T와 충돌하지 않도록 미지정으로 뒀다.

24개 명령은 보조 도구 종류를 기준으로 선택한다. 같은 종류의 복제본은 명령을 공유하며 현재 선택한 항목, 현재 분류, 분류에서 마지막으로 쓴 이름 순으로 우선한다. 해당 종류가 전부 삭제된 상태면 안내를 표시한다. 기존 H와 I는 이동과 스포이드 분류에서 사용하던 항목을 불러오는 기존 동작을 유지한다. 복제본 개별 단축키와 사용자 브러시별 지정은 후속 작업이다.

## 검증

[도구 명령 검사](../../apps/parfait/src/shortcuts/spring/tests.rs)에서 24개 종류별 선택, 키 순환과 길게 누른 후 복귀, 다른 분류에 옮긴 복제본과 삭제 시 처리, 사용자 키 제거·다시 지정과 퀵 메뉴·커맨드 바 저장 후 재열기를 확인했다. [F1 화면 검사](../../apps/parfait/src/shortcuts/guide/tests/gestures.rs)에서는 410×520, 글꼴 24에서 한영 검색 결과와 키가 두 줄로 표시될 때의 경계, Enter 편집을 확인했다. 관련 검사 26개가 통과했다. 실물 컨트롤러와 독립 팔레트 우클릭은 추가 검증이 필요하다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::spring shortcuts::guide::tests::gestures shortcuts::keymap::tests shortcut_search_uses compact_picker cycle_search_ tool_cycle_changes options_roundtrip_without selection_and_shape_gestures compact_spring_tools brush_in_move_category --test-threads=1
```
