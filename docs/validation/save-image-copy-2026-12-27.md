# 작업 파일과 이미지 복제 저장 · 2026-12-27

[CLIP STUDIO PAINT 복제 저장](https://help.clip-studio.com/en-us/manual_en/210_file/Save_file.htm)과 [Photoshop의 Save a Copy](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-your-work.html)를 참고했다. 레이어를 편집하던 원본을 그대로 열어 둔 채 전달용 이미지 한 장을 저장한다.

## 사용 방법

- **파일 → 복제 저장**에서 PNG 또는 JPEG를 고른다. F1이나 단축키 설정에서도 Save a Copy PNG, Save Duplicate JPEG, 사본 저장 JPEG 등으로 찾을 수 있다.
- [저장 옵션](../../apps/parfait/src/file_exports/options.rs)에서 크기와 제안 파일명을 확인한다. 예를 들어 시안.02.PNG의 JPEG 사본은 시안.02 복사본.jpg로 제안한다. 밑그림은 기본으로 제외하며 필요하면 **밑그림 포함**을 켠다.
- PNG는 투명도를 유지하고 JPEG는 투명한 영역을 지정한 배경에 합성한다. JPEG 품질은 1~100에서 고른다. 두 형식 모두 편집용 레이어 구조를 담지 않는다. 레이어를 유지할 작업 파일은 별도로 저장해야 한다.
- **저장 위치…**로 로컬 파일을 지정한다. 복제 저장은 작업 파일 경로나 수정 상태를 바꾸지 않는다. 기존 PNG 내보내기 단축키는 그대로 위치 선택 창을 연다. PSD 복제 저장에도 파일명에 복사본을 붙이는 제안을 적용했다.

## 확인한 범위

[복제 저장 검사](../../apps/parfait/src/file_exports/copy_tests.rs)에서는 임시 폴더에 작업 파일을 먼저 저장하고 반투명 밑그림을 추가했다. 밑그림을 뺀 PNG와 포함한 PNG를 다시 읽어 각각 합성 결과와 픽셀을 비교했다. JPEG는 흰 배경에 합성한 색과 비교했다. 원본 파일의 바이트, 경로, 수정 상태, 실행 취소 이력 위치, 현재 그림과 최근 파일 목록을 확인했다.

410×520, 글꼴 24에서 복제 저장 세 형식과 JPEG 통합 내보내기의 버튼 영역 및 Esc 취소를 egui로 확인했다. 본문이 길면 옵션만 스크롤된다. [기존 내보내기 검사](../../apps/parfait/src/file_exports.rs)에 새 명령도 추가해 다른 편집 창, 획 입력, 팔레트 조절, 처리 중인 내보내기를 방해하지 않는지 확인했다. 아래 검사 19개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- file_exports:: static_menu_catalog shortcuts::keymap::tests settings::command_picker::tests::compact --test-threads=1
```

운영체제의 실제 파일 선택 창과 다른 편집기에서 열기는 아직 확인하지 않았다. 복구 저장 코드와 프로젝트 형식은 변경하지 않았다.

## 저장과 취소 순서

[작업 상태 표시](../../apps/parfait/src/file_exports.rs)에서 PNG·JPEG·PSD의 복제 저장과 일반 내보내기를 구분한다. 파일 저장을 끝낸 직후 앱이 완료 결과를 읽기 전에 취소 버튼을 눌러도 저장된 파일의 경로를 안내한다.

[입력 순서 검사](../../apps/parfait/src/file_exports/copy_tests.rs)에서 저장 스레드가 끝난 뒤 취소 요청을 넣었다. PNG 사본을 다시 읽고 완료 메시지를 확인했다. 아래 명령으로 파일 출력 검사만 실행했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- file_exports:: --test-threads=1
```

## 편집 가능한 작업 파일 사본

**파일 → 복제 저장 → Parfait 프로젝트로 복제 저장**을 열거나 F1에서 ‘작업 파일 사본’, ‘Save a Copy Parfait’, ‘Save Duplicate Project’를 찾는다. [CLIP STUDIO PAINT의 Save Duplicate와 Save As](https://help.clip-studio.com/en-us/manual_en/210_file/Save_file.htm) 및 [Photoshop의 Save a Copy](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-your-work.html)처럼 사본을 만든 후에도 원래 탭에서 편집하도록 했다. 새 파일로 작업을 이어가려면 다른 이름으로 저장을 쓴다.

- [사본 저장](../../apps/parfait/src/file_exports/project.rs)은 저장 위치를 정한 시점의 문서를 사용한다. 밑그림, 숨긴 레이어, 마스크 등 작업 파일의 편집 정보를 포함한다. 퀵 마스크를 편집 중이면 사본에서만 선택 범위로 기록한다. 원본의 실행 취소 기록은 원본 탭에 남는다.
- 새 이름만 허용한다. 작업 파일이 이미 있거나 같은 이름의 SQLite 임시 파일이 남아 있으면 중단한다. 원본과 복구 영역을 보호하고, 저장하는 경로에 열기나 다른 저장이 겹치지 않도록 한다.
- 기존 비동기 출력 작업과 저장소 인코더를 사용한다. 같은 파일 시스템의 임시 폴더에 기록하고 체크포인트를 마친 단일 파일을 새 경로에 게시한다. 취소 시 인코딩이 끝나기까지 걸릴 수 있다.

[검사 코드](../../apps/parfait/src/file_exports/project.rs)에서 사본을 새 탭으로 열어 숨긴 밑그림의 픽셀과 이름까지 비교했다. 사본 저장을 시작한 뒤 원본을 다시 편집하고 실행 취소·다시 실행을 거쳐 비정상 종료 상태로 복구했다. 원본 파일의 바이트, 경로와 이후 수정 내용이 유지됐다. 이름 없는 그림에서 퀵 마스크 처리, 기존 파일·복구 경로·저널 충돌과 취소, 410×520 글꼴 24의 옵션 창과 Esc도 확인했다. 다음 검사 20개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- file_exports:: source_saves::tests::stage4_abnormal_and_clean_unsaved_restart static_menu_catalog shortcuts::keymap::tests --test-threads=1
```

실제 운영체제의 저장 창, 외부 드라이브와 Windows·Linux의 파일 시스템 동작은 확인이 남아 있다.

## 옵션 초기화와 키보드 확인

[복제 저장 및 통합 내보내기 창](../../apps/parfait/src/file_exports/options.rs)에서 **Cmd+Enter**(macOS) 또는 **Ctrl+Enter**(Windows·Linux)로 저장 위치 선택을 연다. 버튼을 가리키면 키가 표시된다. 운영체제 선택 창을 취소하면 작성 중인 출력 옵션으로 돌아온다. 옵션 창 자체는 Esc로 닫는다.

이미지 출력의 **초기화**는 밑그림 포함을 끄고 JPEG 품질은 90, 투명 영역의 배경은 흰색으로 돌린다. PSD의 레이어 유지 여부는 처음 고른 명령을 따른다. 편집 가능한 Parfait 사본은 선택 옵션이 없어 초기화 버튼을 표시하지 않는다.

[공통 키 처리](../../apps/parfait/src/widgets/dialog_keys.rs)를 환경설정과 공유한다. [창 입력 검사](../../apps/parfait/src/file_dialog/tests.rs)에서 조합 확정·추가 보조키·길게 누른 Enter를 건너뛰고 연속 입력과 선택 창 복귀 시 중복 호출을 막는지 확인했다. 선택 창 응답을 모의해 취소 후 옵션 유지와 다시 확인한 PNG를 검사했다. [작은 창 검사](../../apps/parfait/src/file_exports/copy_tests.rs)에서는 410×520, 글꼴 24로 초기화를 클릭해 버튼 위치, 밑그림, PSD 형식과 JPEG 옵션을 확인했다. 다음 검사 11개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- file_dialog::tests file_exports::copy_tests settings::preferences_ui::tests::compact --test-threads=1
```
