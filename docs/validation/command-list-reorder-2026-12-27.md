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

실물 펜과 OS 창에서의 조작 감도는 별도 확인이 필요하다. [상단 바 직접 재배치와 구분선](command-bar-drag-2026-12-27.md)을 이후 추가했다. 명령 그룹은 남아 있다.

## 좁은 창과 등록 위치 찾기

등록 목록과 추가 목록이 창 안에 남은 높이를 나눠 쓴다. 글씨가 크거나 창이 짧을 때 안내를 줄이고 긴 단축키는 도구 설명으로 확인할 수 있다. 검색 결과 수가 달라져도 두 목록과 확인·취소 버튼 위치가 유지된다.

검색한 명령이 이미 한 번 등록되어 있고 추가할 결과가 없으면 **등록 위치 보기**를 누른다. 해당 행으로 이동한 뒤 Shift + ↑ ↓로 순서를 변경한다. 위치 확인만으로는 되돌리기 기록이 바뀌지 않는다.

[410×520, 글꼴 24 입력 검사](../../apps/parfait/src/settings/command_picker/tests/compact.rs)로 네 곳의 편집기에서 실제 버튼과 표시 영역을 확인했다. Image Size와 Eyedropper를 검색하고 추가, 위치 찾기, Shift + Home, 구분선, 아래로 이동, 등록 해제, 되돌리기, 기본값, 취소를 확인했다. 곡선을 검색한 뒤 Enter를 두 번 눌러도 한 번만 등록됐고 Cmd/Ctrl+Enter로 저장한 구성을 다시 열었다. 아래 egui 검사 16개가 통과했다. 실제 펜과 운영체제 창에서는 별도 확인이 필요하다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::command_picker::tests compact_preferences settings_drafts_cancel acknowledgement_suspends --test-threads=1
```

## 분류와 명령 검색

[CLIP STUDIO PAINT 커맨드 바 설정의 분류 선택](https://help.clip-studio.com/en-us/manual_en/690_interface/Command_Bar.htm)을 참고해 Parfait의 단축키 편집과 같은 8개 분류를 사용한다. 커맨드 바, 퀵 메뉴, 환경설정의 커맨드 바에서 **모든 분류**를 열어 파일이나 편집 등을 선택한다. 도구 순환은 원래 도구만 보여 주므로 이 선택기를 생략한다.

예를 들어 파일 분류에서 Image Size를 검색하면 **모든 분류에서 찾기** 버튼이 나타난다. 눌러서 검색어를 유지한 채 분류만 해제하면 이미지 해상도 변경을 추가할 수 있다. 이미 등록한 항목을 찾을 때도 지정한 분류 안에서만 일치 여부를 확인한다. 분류와 검색은 설정을 닫을 때까지 유지하며 등록 내용이나 되돌리기 이력에 포함되지 않는다.

[작은 화면 검사](../../apps/parfait/src/settings/command_picker/tests/compact.rs)에서 세 편집기의 분류 팝업 선택, 결과가 없을 때 Enter 처리, 분류 해제와 재선택, 추가와 위치 찾기, 되돌리기, 검색어 유지와 취소를 확인했다. 도구 순환에서는 분류가 숨겨지고 도구만 표시됐다. 위와 같은 명령으로 총 17개 검사가 통과했다.

## 퀵 메뉴 실행

[CLIP STUDIO PAINT의 퀵 액세스 팔레트](https://help.clip-studio.com/en-us/manual_en/690_interface/Quick_Access_Palette.htm)에서 자주 쓰는 명령을 등록하고 표시 크기를 조절하는 흐름을 참고했다. Parfait에서 기본 단축키 Q로 [퀵 메뉴](../../apps/parfait/src/settings/quick_menu.rs)를 연다. 창 너비와 글꼴 크기에 맞춰 1~3열로 정렬한다. 선택한 명령 이름과 현재 단축키를 아래에 표시하고 긴 이름은 마우스를 올려 확인할 수 있다.

- 방향키나 Tab과 Shift+Tab으로 이동한다. Home으로 첫 번째 사용 가능한 항목, End로 닫기를 선택한다. Enter나 Space로 실행하고 Esc로 취소한다.
- 지금 실행할 수 없는 항목은 건너뛰며 마우스를 올리면 이유가 표시된다. 목록이 길면 명령 부분만 스크롤된다. 설정과 닫기는 하단에 남는다.
- 등록 목록이 비었을 때도 **퀵 메뉴 설정**으로 들어가 명령을 추가할 수 있다. 기존에 퀵 메뉴 열기를 퀵 메뉴 자체에 등록했다면 해당 버튼이 비활성화된다.

[egui 입력 검사](../../apps/parfait/src/settings/quick_menu/tests.rs)로 410×520, 글꼴 24의 빈 메뉴와 명령 16개, 비활성 버튼과 키보드 실행, 960×640 세 열에서 긴 이름의 버튼 너비를 확인했다. 처음에는 마지막 선택 항목이 화면 밖에 남아 행 높이로 스크롤 위치를 계산하도록 수정했다. 빈 커맨드 바에서 설정을 열자마자 취소할 때 하단 버튼이 움직이는 문제도 고쳤다. 운영체제 창과 실물 펜은 별도 확인이 필요하다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::quick_menu settings::command_picker::tests compact_preferences settings::tests acknowledgement_suspends --test-threads=1
```

위 명령으로 31개 검사가 통과했다.

## F1에서 퀵 메뉴에 추가

[CLIP STUDIO PAINT 퀵 액세스의 검색 결과 등록](https://help.clip-studio.com/en-us/manual_en/690_interface/Quick_Access_Palette.htm)을 참고했다. F1에서 Image Size처럼 명령 이름을 검색해 **＋** 버튼을 누르거나 명령을 우클릭한다. 검색란에서 ↑ ↓로 선택한 뒤 Shift+Enter로도 같은 확인 창을 연다. Enter로 확인하고 Esc로 취소한다. 이미 등록한 명령의 **✓** 버튼은 해제 여부를 묻는다. 명령 이름을 일반 클릭하면 기존처럼 단축키 편집기로 이동한다.

확인 창에서 한 번에 하나씩 저장한다. 실패하면 원래 목록을 유지하고 재시도할 수 있다. 최대 16개이며 퀵 메뉴 열기 자체는 새로 등록할 수 없다. 이전 버전에 등록한 항목은 사용자가 해제할 때까지 유지한다.

[410×520, 글꼴 24의 입력 검사](../../apps/parfait/src/shortcuts/guide/tests/quick.rs)로 검색 결과 버튼과 명령 이름이 겹치지 않는지, 취소 후 검색어와 입력 초점이 유지되는지 확인했다. 등록과 해제 후 재실행, 한글 조합과 반복 입력, 문서 보존, 설정 저장 실패와 재시도를 검사했다. 실제 운영체제 입력기와 펜의 보조 클릭 확인은 남았다. 아래 egui 검사 24개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- shortcuts::guide settings::quick_menu settings::command_picker::tests acknowledgement_suspends --test-threads=1
```
