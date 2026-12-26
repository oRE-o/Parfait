# 실제 설정과 단축키 안내 연결 — 2026-12-26

[CLIP STUDIO PAINT의 보조키 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Modifier_Key_Settings.htm)과 [작업 중 일시 전환](https://help.clip-studio.com/en-us/manual_en/780_shortcuts/Shortcuts_usable_during_operation.htm)을 참고해 캔버스 조작을 별도 영역에 모았다. [Photoshop의 단축키 편집](https://helpx.adobe.com/photoshop/using/customizing-keyboard-shortcuts.html)을 참고해 키가 지정된 명령을 분류별로 찾고 바로 편집하도록 했다.

## 사용 흐름

- 도움말 → 키보드 단축키 안내, 기본 F1, 또는 하단에 표시되는 조작 안내를 클릭해 연다. 알림과 빠른 마스크 안내가 우선한다.
- 캔버스 조작 6개는 적용된 설정을 따른다. 해제된 동작에는 ‘끔’을 표시하고 상태 표시줄과 손바닥·스포이드 도구 설명에서는 해당 조작을 생략한다. macOS에서는 Option과 Cmd를 쓴다.
- 명령 행을 누르면 해당 명령을 선택하고 검색어를 채워 단축키 설정을 연다. 미지정 명령도 검색하면 표시한다.
- 보조키 설정과 환경설정 → 도구 / 수식 키에서 같은 항목을 편집한다. ‘보조키만 기본값으로’는 여섯 항목만 초깃값으로 되돌린다. 확인 전에는 취소할 수 있다. 조합 자체를 바꾸거나 도구마다 독립적으로 지정하는 기능은 남아 있다.

## 확인한 범위

macOS에서 Ondo를 거쳐 한 번에 한 작업으로 실행했다. 아래 8개 검사가 통과했다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- shortcuts::guide settings_drafts_cancel options_roundtrip_without localized_menu_commands preference_search_navigates status_notice:: view_shortcuts_respect_repeat --test-threads=1
```

[960×640 egui 검사](../../apps/parfait/src/shortcuts/guide/tests.rs)는 화면에 그려진 문자열과 클리핑 범위를 읽고 포인터 입력을 보냈다. 새 그림을 F6으로 바꾼 뒤 해당 행에서 단축키 편집으로 이동하고 취소했다. Space 이동과 Option 색 추출을 끈 상태에서 안내와 도구 설명을 확인하고 보조키 초기화 후 취소와 확인을 각각 실행했다. 복구 지연 900ms와 F6 설정이 유지됐다. 기존 알림·설정·메뉴·입력 소유권 검사도 포함했다.

## 안내 검색과 큰 글꼴 — 2026-12-27

[CLIP STUDIO PAINT의 단축키 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Shortcut_Settings.htm)과 [Photoshop의 단축키 편집](https://helpx.adobe.com/photoshop/using/customizing-keyboard-shortcuts.html)을 참고했다. Parfait에서는 분류를 몰라도 안내에서 이름이나 현재 키로 명령을 찾아 편집할 수 있다.

- F1을 누르면 검색창에 포커스가 간다. 빈 검색창에서는 현재 캔버스 조작과 지정된 키를 보여 준다. 검색 중에는 키가 없는 명령도 ‘미지정’으로 표시한다.
- ‘이미지 크기’와 ‘Image Size’가 같은 명령을 찾는다. 보조키 순서와 띄어쓰기를 무시하며 macOS의 Command와 물리 Control은 구분한다. Cmd+F 또는 Ctrl+F로 검색어 전체를 다시 선택한다.
- ↑ ↓로 명령을 선택하고 Enter로 편집한다. 찾은 키가 여러 지정 중 하나면 그 키를 바로 선택한다. Esc로 검색을 지우고 한 번 더 누르면 창이 닫힌다. 편집 창에서 취소하면 실제 키 설정이 유지된다.
- 상태 표시줄은 남은 폭에 따라 조작 설명, ‘단축키 안내’, ‘?’ 순으로 줄어든다. 알림이나 빠른 마스크가 있으면 해당 안내가 우선한다.

[단축키 안내 검사](../../apps/parfait/src/shortcuts/guide/tests.rs)와 [상태 표시줄 검사](../../apps/parfait/src/status_notice/tests.rs)에서 egui가 그린 글자와 클리핑 영역을 확인하고 포인터·키 입력을 보냈다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- shortcuts::guide shortcuts::editor::tests status_notice:: localized_menu_commands acknowledgement_suspends view_shortcuts_respect_repeat --test-threads=1
```

macOS에서 Ondo를 통해 위 14개 검사가 통과했다. 960×640과 1440×920에서 하단 안내를 눌러도 그림·확대율·캔버스 위치가 유지됐다. 960×640, UI 글꼴 24에서 ‘Image Size’로 미지정 명령을 찾고, 네 가지 복합 키를 하나씩 표시한 뒤 네 번째 키로 검색해 편집 창의 해당 키 선택과 취소까지 확인했다. 후보 선택 중 Enter, 조합 확정, 방향키 이동, 결과가 없을 때의 Enter는 합성 이벤트로 검사했다.

실제 OS 한글 입력기, 시스템 단축키 충돌, Windows와 Linux, 사용자 지정 글꼴과 짧은 화면에서의 키 충돌 안내는 추가 확인이 필요하다.

## 단축키 편집과 복원 — 2026-12-27

[CLIP STUDIO PAINT 단축키 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Shortcut_Settings.htm)의 변경·추가·삭제와 키 입력 중 확인·취소 흐름, [Photoshop 단축키 편집](https://helpx.adobe.com/photoshop/using/customizing-keyboard-shortcuts.html)의 충돌 처리와 기본값 복원 방식을 참고했다. Parfait에서는 다음과 같이 조작한다.

| 위치 | 조작 | 결과 |
| --- | --- | --- |
| 검색창 | Cmd/Ctrl+F | 기존 검색어를 전체 선택한다. 정확한 조합을 검색하면 여러 키 중 일치하는 키가 선택된다. |
| 검색창과 목록 | ↑ ↓, Enter, Shift+Enter | 명령 이동, 선택 키 편집, 새 키 추가. 미지정 명령은 Enter로 첫 키를 추가한다. |
| 검색창 | Tab | 선택한 결과로 포커스를 옮긴다. 검색창의 Delete와 Backspace는 계속 글자를 지운다. |
| 목록 | Home, End, ← →, Delete 또는 Backspace | 처음·끝 명령 이동, 지정된 키 선택, 선택한 키 삭제. 선택한 행이 보이도록 스크롤한다. |
| 키 입력 중 | Enter, Esc | 충돌이 없으면 지정하거나 입력을 취소한다. 다른 명령의 키를 가져올 때는 ‘기존 지정 바꾸기’를 직접 선택한다. |
| 편집 창 | 선택 기본값, 전체 기본값, 되돌리기 | 한 명령 또는 전체를 초기화하고 직전 변경 한 번을 취소할 수 있다. 다른 명령과 충돌하는 선택 초기화는 양쪽을 그대로 두고 해당 명령을 알려준다. |
| 편집 창 | Cmd/Ctrl+Enter, Esc | 키 입력과 팝업을 마친 상태에서 적용 후 닫거나 저장 없이 취소한다. |

큰 글꼴이나 짧은 창에서는 키 목록만 스크롤하고 변경·추가·삭제 버튼은 한 줄에 유지한다. [편집 창 검사](../../apps/parfait/src/shortcuts/editor/tests.rs)는 egui 화면의 실제 문자 영역, 선택 위치와 입력 처리, 취소 후 단축키와 그림 보존을 확인한다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- shortcuts::guide shortcuts::editor::tests shortcuts::keymap::tests acknowledgement_suspends --test-threads=1
```

macOS에서 Ondo로 위 18개 검사가 통과했다. 첫 실행에서 큰 글꼴의 네 번째 지정 아래 ‘키 삭제’가 잘리는 문제를 발견해 버튼을 스크롤 밖으로 옮겼다. 960×640에서 네 키와 편집 버튼을 확인했고, 960×520에서 UI 글꼴 24로 충돌 설명과 교체·취소·초기화·되돌리기·적용 버튼의 글자 영역이 화면 안에 들어오는지 검사했다. 선택 초기화가 다른 키를 보존하는지, 충돌 시 중단하는지, 교체 뒤 되돌리기가 두 명령을 모두 복원하는지도 확인했다.

실제 OS 한글 후보 창과 더블클릭, 운영체제가 가로채는 키, Cmd/Ctrl+Enter를 이용한 저장과 재시작은 추가 확인이 필요하다. 저장·재시작 및 저장 실패 시 기존 키 복원 검사는 ‘적용 후 닫기’ 버튼 경로로 통과했다.
