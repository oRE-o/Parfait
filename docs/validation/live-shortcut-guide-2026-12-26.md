# 실제 설정과 단축키 안내 연결 — 2026-12-26

[CLIP STUDIO PAINT의 보조키 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Modifier_Key_Settings.htm)과 [작업 중 일시 전환](https://help.clip-studio.com/en-us/manual_en/780_shortcuts/Shortcuts_usable_during_operation.htm)을 참고해 캔버스 조작을 별도 영역에 모았다. [Photoshop의 단축키 편집](https://helpx.adobe.com/photoshop/using/customizing-keyboard-shortcuts.html)을 참고해 키가 지정된 명령을 분류별로 찾고 바로 편집하도록 했다.

## 사용 흐름

- 도움말 → 키보드 단축키 안내, 기본 F1, 또는 하단에 표시되는 조작 안내를 클릭해 연다. 알림과 빠른 마스크 안내가 우선한다.
- 캔버스 조작 6개는 적용된 설정을 따른다. 해제된 동작에는 ‘끔’을 표시하고 상태 표시줄과 손바닥·스포이드 도구 설명에서는 해당 조작을 생략한다. macOS에서는 Option과 Cmd를 쓴다.
- 명령 행을 누르면 해당 명령을 선택하고 검색어를 채워 단축키 설정을 연다. 미지정 명령은 하단의 단축키 설정에서 찾는다.
- 보조키 설정과 환경설정 → 도구 / 수식 키에서 같은 항목을 편집한다. ‘보조키만 기본값으로’는 여섯 항목만 초깃값으로 되돌린다. 확인 전에는 취소할 수 있다. 조합 자체를 바꾸거나 도구마다 독립적으로 지정하는 기능은 남아 있다.

## 확인한 범위

macOS에서 Ondo를 거쳐 한 번에 한 작업으로 실행했다. 아래 8개 검사가 통과했다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- shortcuts::guide settings_drafts_cancel options_roundtrip_without localized_menu_commands preference_search_navigates status_notice:: view_shortcuts_respect_repeat --test-threads=1
```

[960×640 egui 검사](../../apps/parfait/src/shortcuts/guide.rs)는 화면에 그려진 문자열과 클리핑 범위를 읽고 포인터 입력을 보냈다. 새 그림을 F6으로 바꾼 뒤 해당 행에서 단축키 편집으로 이동하고 취소했다. Space 이동과 Option 색 추출을 끈 상태에서 안내와 도구 설명을 확인하고 보조키 초기화 후 취소와 확인을 각각 실행했다. 복구 지연 900ms와 F6 설정이 유지됐다. 기존 알림·설정·메뉴·입력 소유권 검사도 포함했다.

실제 OS 창에서의 하단 안내 클릭, 큰 글꼴에서 긴 복수 단축키 표시, 시스템 단축키와의 충돌, Windows와 Linux는 추가 확인이 필요하다.
