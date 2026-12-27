# 도구 키 묶음

[CLIP STUDIO PAINT 도구 단축키](https://help.clip-studio.com/en-us/manual_en/780_shortcuts/Tool_Shortcuts.htm)와 [Photoshop 기본 단축키의 도구 선택 표](https://helpx.adobe.com/content/dam/help/en/photoshop/using/default-keyboard-shortcuts/photoshop-keyboard-shortcuts.pdf#page=4)를 참고했다. Parfait에서 지원하는 도구의 대응 키를 골라 추가한다. 제품별 전체 키맵이나 외부 설정 파일을 가져오는 기능은 별도 과제다.

## 사용 방법

1. **단축키 설정 → 도구 키…**를 연다. 기존 프로필에서 최근 추가된 선택·채우기·도형 단축키만 보충하려면 Parfait를 선택한다. CSP와 Photoshop은 해당 제품에서 쓰던 도구 키를 찾을 때 사용한다.
2. 비어 있는 키는 미리 체크한다. 이미 다른 도구가 쓰는 키는 **순환** 옆의 도구 이름을 확인하고 원하는 경우에만 체크한다. 예를 들어 CSP 탭의 P에 연필을 추가하면 펜과 연필을 번갈아 선택할 수 있고 기존 K도 유지된다.
3. 일반 명령이 차지한 키나 네 개가 모두 지정된 명령은 건너뛴다. **사용 중**을 누르면 현재 키 주인의 편집 화면으로 이동한다. 예를 들어 T는 기본적으로 다음 도구로 순환하는 키다. 텍스트에 쓰려면 먼저 이 키를 옮기거나 해제한다.
4. **선택 추가**로 편집 중인 목록에 반영한다. **되돌리기** 한 번으로 묶음 전체를 되돌릴 수 있다. **적용 후 닫기**로 저장하며 **취소**하면 이전 설정을 유지한다. 묶음 화면에서 Esc 또는 **돌아가기**를 누르면 기존 편집 내역은 유지된다.

## 검증

[묶음 편집 검사](../../apps/parfait/src/shortcuts/editor/presets.rs)와 [410×520, 글꼴 24의 egui 입력 검사](../../apps/parfait/src/shortcuts/editor/tests/compact.rs)를 포함한 관련 검사 19개가 통과했다. Cmd/Ctrl+Enter로 선택을 편집 목록에 추가하고, 순환 키·충돌 항목 이동·되돌리기·창 취소·저장 후 재열기를 확인했다. V를 이동에 연결해도 Cmd/Ctrl+V 붙여넣기가 가로채지지 않도록 했다. 실제 OS의 다른 키보드 배열과 입력기는 추가 확인이 필요하다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- presets::tests compact_shortcuts_ large_type_conflict_and_footer selected_reset_preserves keyboard_search_row_actions apply_cancel_and_failed_save shortcuts::keymap::tests shortcuts::input::tests unused_control_combinations --test-threads=1
```
