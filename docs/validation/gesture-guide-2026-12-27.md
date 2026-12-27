# F1에서 캔버스 조작 찾기 · 2026-12-27

[CLIP STUDIO PAINT의 보조키 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Modifier_Key_Settings.htm) 중 공통 조작을 켜고 끄는 경로를 참고했다. Photoshop의 [손 도구와 보기 회전](https://helpx.adobe.com/photoshop/desktop/get-started/learn-the-basics/navigate-and-pan-images.html), [그리는 중 색 추출](https://helpx.adobe.com/photoshop/desktop/adjust-color/choose-colors/choose-a-color-while-painting.html)에 익숙한 사람도 평소 용어로 찾을 수 있다.

## 사용 방법

- F1을 열고 **Pan**, **Rotate View**, **색 추출**, **Alt 클릭** 등을 검색한다. **Space**로는 이동·회전·확대 조합 세 가지를 함께 볼 수 있다. Mac에서도 Alt로 검색하면 화면에 Option을 표시한다.
- **캔버스 조작**의 각 줄에는 동작 이름, 키, 현재 적용된 켬·끔 상태가 보인다. 클릭하거나 ↑ ↓로 선택하고 Enter를 누르면 해당 보조키 설정에 초점이 간다. Space로 체크를 바꾼 뒤 확인하거나 취소할 수 있다.
- 예를 들어 **Pan**의 캔버스 이동은 보조키 설정으로, 같은 검색 결과의 손 도구 명령은 단축키 편집기로 연결된다. 고정 조작인 마우스 휠은 설명만 보여 준다.
- 좁은 화면에서는 조작 이름 아래에 키를 표시한다. 글자가 커지면 두 설정 버튼 아래로 닫기 버튼을 옮긴다.

## 확인한 범위

[egui 입력 검사](../../apps/parfait/src/shortcuts/guide/tests/gestures.rs)에서 410×520, 글꼴 24로 검색 결과, 하단 세 버튼의 글자 영역과 목록 폭을 확인했다. 마지막 조작까지 키보드로 이동하고 설정을 취소한 뒤 꺼진 색 추출을 마우스로 찾아 켰다. 확인 전에는 적용값이 유지되며 다시 열었을 때 저장한 보조키만 달라지고 일반 단축키와 그림은 그대로인지 검사했다. 기존 한글 조합 이벤트와 명령 편집 검사도 함께 실행했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::guide shortcuts::editor::tests compact_preferences settings_drafts_cancel acknowledgement_suspends --test-threads=1
```

운영체제 한글 입력기와 펜 장치를 사용한 실창 검증은 남아 있다. 이 단계에서 확인했던 여섯 공통 조작은 아래의 분류별 설정과 함께 사용할 수 있다.

## 환경설정에서도 같은 조작 찾기

환경설정과 F1은 [보조키 이름과 기호](../../apps/parfait/src/settings/gesture_search.rs)를 공유한다. 환경설정의 도구 분류에서는 검색된 조작만 표시한다. **Space**로 찾은 세 조작만 초기화하거나 **Alt 클릭**으로 찾은 색 추출 하나만 기본값으로 돌릴 수 있다. 검색을 지우면 전체 여섯 조작을 다시 볼 수 있다. **Zoom**은 기존 캔버스 배율 설정과 도구 분류의 일시 확대·축소를 모두 찾는다.

[410×520, 글꼴 24 입력 검사](../../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서 Rotate View, ⌘⇧ 클릭, 스포이드, Spacebar + Shift, ⌃ Space, Alt 클릭을 차례로 검색했다. 색 추출을 껐다가 검색 결과만 초기화해도 숨겨진 가운데 버튼 설정과 다른 분류의 복구 지연 수정이 남았다. Esc로 검색을 지우고 취소하면 원래 설정이 유지됐다. 아래 검사 33개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::guide settings::preferences_ui::tests settings::tests --test-threads=1
```

## 도구 분류별 보조키

[CLIP STUDIO PAINT의 공통·도구별 수식 키](https://help.clip-studio.com/en-us/manual_en/720_preferences/Modifier_Key_Settings.htm)와 [Photoshop에서 키를 누르는 동안 도구를 전환하는 사용법](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/spring-loaded-shortcuts.html)을 참고했다. Parfait에서는 기존 여섯 가지 캔버스 조작을 도구 분류별로 켜거나 끌 수 있다. 임의의 다른 키 조합 지정이나 일반 도구 단축키를 길게 눌러 전환하는 기능은 남아 있다.

1. **보조키 설정** 또는 **환경설정 → 도구**에서 **공통**을 선택해 기본 동작을 정한다.
2. **현재 · 펜**처럼 현재 분류가 적힌 버튼을 누르거나 **도구별** 목록에서 다른 분류를 고른다. 별도 설정이 있는 분류에는 점이 표시된다. 예를 들어 펜에서만 가운데 버튼 이동을 끄고 다른 도구는 공통 설정을 따르게 할 수 있다.
3. 바꾼 항목 옆의 **공통으로**를 누르면 다시 공통 설정을 따른다. 환경설정에서 검색 중일 때는 표시된 항목만 한꺼번에 공통으로 돌릴 수 있다.
4. 확인하면 적용된다. 취소하면 공통·분류별 변경이 모두 취소된다. F1은 현재 도구에 적용되는 상태를 보여 준다. 현재 분류에 별도 설정이 있다면 F1에서 해당 조작을 눌렀을 때 그 분류의 설정으로 이동한다.

[설정 버전 54](../../apps/parfait/src/settings/gestures.rs)는 이전 여섯 개 공통 설정을 유지하며 분류별로 별도 지정한 항목만 우선한다. 설정은 보조 도구를 넣어 둔 분류를 기준으로 적용한다. Alt 또는 Option을 누른 채 색 추출은 브러시 입력에서만 동작한다. 선택 도구 등의 기존 보조키 동작은 유지한다.

[분류별 설정 검사](../../apps/parfait/src/settings/gestures/tests.rs)와 [F1 입력 검사](../../apps/parfait/src/shortcuts/guide/tests/gestures.rs)로 분류 전환, 개별 공통값 복원, 취소, 저장 후 재열기, 임시 스포이드, 이전 설정과 중복 분류 검증을 확인했다. 폭 410, 높이 520, 글꼴 24의 egui 입력 검사에서 펜 분류의 이동 설정을 바꿔 F1에서 다시 열고 공통으로 복원했다. 다음 검사 12개가 통과했다. 실제 OS 입력기와 타블렛 검증은 남아 있다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::gestures::tests settings_drafts_cancel compact_preferences_guide compact_preferences_gesture compact_preferences_all_categories shortcuts::guide::tests::gestures applied_keys_and_gestures canvas_picker_and_temporary_alt hand_drag_moves_view unused_control_pointer_combinations --test-threads=1
```
