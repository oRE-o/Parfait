# 상단 커맨드 바에서 명령 이동 · 2026-12-27

[CLIP STUDIO PAINT의 커맨드 바 안내](https://help.clip-studio.com/en-us/manual_en/690_interface/Command_Bar.htm)에서 보조키를 누른 채 아이콘을 끌어 순서를 바꾸는 방법을, [Photoshop 도구 모음 안내](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/customize-the-toolbar.html)에서 목록 정렬과 기본값 복원 흐름을 참고했다. [설정창의 목록 편집](command-list-reorder-2026-12-27.md)과 상단 바에서 같은 명령 순서를 사용한다.

- macOS는 ⌘, Windows·Linux는 Ctrl을 누른 채 상단 명령을 끈다. 비활성 버튼도 이동할 수 있다. 원래 위치와 삽입선을 보면서 원하는 행에 놓는다. 톱니바퀴와 문서 크기 표시는 고정이다.
- 명령을 놓아 순서가 바뀌었을 때만 저장한다. Esc, 바 밖에서 놓기, 포인터 이탈, 포커스 상실 시 이동을 취소한다. 저장할 수 없으면 원래 순서를 복구한다.
- 설정창에서 순서를 바꾸거나 기본값을 복원할 수도 있다. 설정창에서는 확인을 눌렀을 때 적용한다.

## 검증

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::command_picker settings::tests settings::command_bar shortcuts::palette polyline_tests navigator_footer_commands --test-threads=1
```

macOS에서 위 범위의 검사 28개가 통과했다. 변경한 Rust 파일의 형식과 Git 공백 검사도 통과했다.

[상단 바 입력 검사](../../apps/parfait/src/settings/command_bar/tests.rs)에서 비활성 버튼 이동, 삽입 위치, 일반 클릭, 취소, 재시작과 설정창 순서, 188 폭의 여러 줄 배치와 읽기 보호·저장 실패를 다룬다. 1340×860 전체 UI에서 꺾은선 선택 중 드래그를 캔버스 위에서 끝냈을 때 문서와 선택 초안이 보존되는지도 확인한다.

실제 OS 펜 입력과 Windows·Linux의 보조키 조합, 사용자 지정 그룹과 구분선은 후속 범위다.
