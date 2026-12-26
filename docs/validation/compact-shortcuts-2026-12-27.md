# 작은 창에서 단축키 편집 · 2026-12-27

[CLIP STUDIO PAINT의 단축키 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Shortcut_Settings.htm)에 나오는 명령 선택, 키 변경·추가와 입력 취소 흐름을 참고했다. [Photoshop의 단축키 편집](https://helpx.adobe.com/photoshop/using/customizing-keyboard-shortcuts.html)처럼 기존 사용 명령을 확인한 뒤 충돌을 해결하고 기본값으로 복원할 수 있다.

## 사용 방법

- 좁은 창에서는 분류와 키 지정 여부를 고르고 그 아래 검색란에 한글·영어 명령 이름이나 키 조합을 입력한다. [명령 목록 아래](../../apps/parfait/src/shortcuts/editor/ui/compact.rs)에 선택한 명령과 지정된 키를 표시한다. 긴 키는 이 목록에서 전체 조합을 읽을 수 있다.
- 명령을 고른 뒤 **키 변경**, **키 추가**, **키 삭제**를 사용한다. 키를 입력할 때는 선택 명령과 기존 키, 새 조합, 충돌 설명이 한 화면에 나온다. 기존 명령과 충돌하면 Enter로 덮어쓸 수 없다. **기존 지정 바꾸기**를 눌러야 교체된다. **키 입력 취소**나 Esc는 이번 입력만 취소한다.
- [하단 버튼](../../apps/parfait/src/shortcuts/editor/changes.rs)은 글자 크기와 너비에 따라 두 줄로 나뉜다. **선택 기본값**은 현재 명령만, **전체 기본값**은 모든 명령을 복원한다. **되돌리기**로 직전 교체나 초기화를 취소할 수 있다. **적용 후 닫기** 또는 Cmd/Ctrl+Enter로 저장한다. **취소**하면 편집 전 키를 유지한다.

## 확인한 범위

[작은 창 입력 검사](../../apps/parfait/src/shortcuts/editor/tests/compact.rs)에서 410×520, UI 글꼴 24로 분류와 필터 배치, 현재 행, 하단 버튼과 충돌 설명의 표시 영역을 확인했다. 처음 열 때 선택 행이 화면 끝에 걸리던 문제를 수정하고 해당 행이 목록 안에 보이는지 확인했다.

- 미지정 명령을 필터링하고 Image Size를 찾아 F8을 추가했다. 필터 결과에서 사라진 뒤 전체 목록에서 확인하고 전체 초기화와 되돌리기를 거쳐 저장했다. 재실행 후 같은 키를 읽었다.
- 실행 취소에 다시 실행의 키를 지정할 때 Enter로 교체되지 않는지 확인했다. 키 입력 취소, 명시적 교체, 되돌리기, 삭제와 선택 기본값 복원, 창 취소를 확인했다.
- 한 명령에 긴 키 조합 네 개를 지정하고 네 번째 조합으로 검색했다. 키 변경 중 960×640과 410×520을 오간 뒤 Esc로 입력을 취소하고 선택 슬롯이 유지되는지 확인했다. 확인 단축키로 저장했다.

기존 안내·편집·키맵 및 오류 처리 검사를 포함해 21개가 통과했다. egui에 입력 이벤트를 전달해 화면과 동작을 확인했다. 운영체제별 실제 입력기, 펜 더블클릭, 다중 모니터 배율 변경은 별도 확인이 필요하다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::guide shortcuts::editor::tests shortcuts::keymap::tests acknowledgement_suspends --test-threads=1
```
