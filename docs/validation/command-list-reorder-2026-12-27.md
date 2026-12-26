# 등록한 명령 순서 편집 · 2026-12-27

[CLIP STUDIO PAINT 커맨드 바 안내](https://help.clip-studio.com/en-us/manual_en/690_interface/Command_Bar.htm)의 위치 지정과 초기화, [Photoshop 도구 모음 사용자 지정](https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/customize-the-toolbar.html)의 드래그 정렬과 변경 취소 흐름을 참고했다.

## 조작

커맨드 바 설정, 환경설정의 커맨드 바, 퀵 메뉴 설정, 도구 순환 설정에 같은 편집기를 적용했다.

- 등록한 명령의 손잡이나 이름을 잡고 옮긴다. 삽입선을 보면서 위치를 고르고 놓으면 중간 항목이 한 칸씩 밀린다. 목록 끝에 머물면 스크롤한다. 목록 밖에 놓거나 드래그 중 Esc를 누르면 이동을 취소한다.
- 행을 선택한 뒤 ↑ ↓ 또는 Home과 End로 다른 행을 선택한다. Shift와 함께 누르면 그 위치로 명령을 옮긴다. Delete나 Backspace로 등록을 해제한다. 도구 순환은 하나 이상 남겨 둔다.
- **기본값**은 현재 목록만 복원한다. **되돌리기**는 추가, 이동, 해제, 기본값 복원 중 직전 변경 한 번을 취소한다. 창의 확인을 눌러야 사용 중인 구성에 적용된다.

## 검증

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::command_picker settings::tests settings::preferences_ui --test-threads=1
```

macOS에서 위 명령으로 선택된 19개 검사가 통과했다. 첫 실행에서는 드래그 후 키보드 이동이 실패했다. 행 순서에 관계없이 같은 명령을 추적할 수 있도록 포커스 ID를 수정한 뒤 통과했다.

[960×640 화면 입력 검사](../../apps/parfait/src/settings/command_picker/tests.rs)에서 세 번째 위치의 삽입선, Esc 취소와 실제 이동, 선택과 순서 변경, 삭제·기본값·되돌리기, 확인 후 재열기를 확인한다. 편집하는 동안 그림이 유지되고 재시작 뒤 옮긴 새 그림 버튼을 클릭하면 명령이 실행되는지 확인한다. 퀵 메뉴의 16개 항목은 끝에서 자동 스크롤하고 목록 밖에 놓으면 원래 순서를 유지한다. 도구 순환 목록은 키보드로도 마지막 하나를 삭제할 수 없다.

실물 펜과 OS 창에서의 조작 감도는 별도 확인이 필요하다. 이번 범위는 설정창의 등록 목록이며 캔버스 상단 바 자체의 직접 재배치, 그룹과 구분선 설정은 남아 있다.
