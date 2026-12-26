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

## 구분선과 버튼 너비

위 CLIP STUDIO PAINT 안내의 구분선과 Photoshop의 도구 그룹 정리 및 복원 흐름을 참고했다. Parfait에서는 **커맨드 바 설정** 또는 **환경설정 → 커맨드**에서 등록한 명령 오른쪽의 `│` 버튼을 누른다. 명령 이름에 키보드 포커스가 있으면 Space로도 전환할 수 있다.

- 구분선은 명령과 함께 이동한다. 상단 바에서 다음 명령이 다른 줄에 있거나 마지막 명령이면 선을 그리지 않는다. 등록을 해제하면 해당 구분선도 지운다. 되돌리기·기본값·취소는 순서와 구분선에 함께 적용된다.
- 도구와 레이어 조작 등 자주 쓰는 명령은 아이콘으로 표시한다. 텍스트 버튼은 글꼴과 가용 폭에 맞게 말줄임 처리한다. 비활성 명령도 포인터를 올리면 명령명과 사용할 수 없는 이유를 확인할 수 있다.
- 설정 버전 45에 구분선을 추가했다. 기존 설정은 명령 순서를 유지하고 저장과 다시 실행 뒤에 구분선을 둔다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::command_picker settings::tests settings::command_bar legacy_cache_upgrades cached_preferences_cover --test-threads=1
```

macOS에서 27개 통과. [설정창 입력 검사](../../apps/parfait/src/settings/command_picker/tests.rs)에서 클릭·Space·순서 변경·삭제·복원·취소와 다시 열기를 확인했다. [상단 바 검사](../../apps/parfait/src/settings/command_bar/tests.rs)에서 드래그 전후 구분선 좌표, 폭 188과 글꼴 24의 버튼 경계 및 겹침, 버전 44의 사용자 순서와 중복 구분선이 있는 설정 파일의 쓰기 보호를 확인했다. 변경한 Rust 파일의 형식과 Git 공백 검사도 통과했다.

이번 검증은 egui 프레임에 입력을 전달해 수행했다. 실제 OS 펜 입력과 Windows·Linux의 보조키 조합은 확인이 남았다. 여러 명령을 하나의 팝업으로 묶는 기능은 후속 범위다.
