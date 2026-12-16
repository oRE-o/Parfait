# 기록 이동 뒤 레이어 선택 유지 — 2026-12-17

42회차의 실제 색상 변경 확인에서 여러 레이어에 적용한 값은 Undo/Redo로 복원되지만 선택은 활성 한 개로 줄었다. 기존 `app.rs::undo/redo`의 사전 초기화와 기록 행 선택의 사후 전체 초기화를 공통 승인 경로로 옮긴다.

공개 [CSP 레이어 안내](https://help.clip-studio.com/en-us/manual_en/180_layers/Using_layers.htm)는 활성 레이어와 추가 선택, 그룹 이동을 설명하고 [Undo/Redo 안내](https://help.clip-studio.com/en-us/manual_en/270_canvas/Undo__47_Redo.htm)는 명령과 기록 행 복원을 구분한다. 이 문서만으로 CSP의 모든 선택 복원 세부 규칙이 확인되는 것은 아니다. Parfait의 실제 반복 조작 불편을 고치는 독립 구현이다.

## 규칙

- 복원 전후 활성 레이어 ID가 같으면 기존에 선택한 살아 있는 ID를 새 순서에 맞춰 유지한다. Shift 범위 선택 기준점도 선택에 남은 같은 ID를 유지한다.
- 활성 ID가 바뀌면 복원된 활성 레이어 하나를 선택한다. 삭제된 레이어를 인덱스로 잘못 선택하거나 새 레이어 ID에 이전 선택을 덮어씌우지 않는다. 선택 그룹 자체를 그림 기록에 저장해 과거 그룹을 재생하는 기능은 아니다.
- 존재하는 폴더의 접힘은 유지하고 활성 레이어의 부모는 드러낸다. 오래된 드래그/인라인 이름 입력/solo 임시 상태는 실제 기록 이동이 승인된 뒤 정리한다. 빈 Undo/Redo·같은/없는 기록 행·메모리 예산 거부는 선택/기준점을 바꾸지 않는다.
- root/문서별 공통 기록 이동 경로이며 비활성 문서를 대상으로 한 이동도 해당 문서에만 적용한다. 선택 ID는 문서 상한 64개 이내, 픽셀 버퍼나 새 기록 스냅샷을 만들지 않는다. 저장 형식/설정 버전/코어 기록/합성기는 바꾸지 않는다. 선택 그룹은 기존처럼 실행 중 UI 상태이며 저장/재시작 복원 기능으로 세지 않는다.

## 검증

- `ondo run cargo-run test --offline --locked -j 1 -p parfait --bin parfait -- history_layer_selection check_shift_and_group_actions rows_and_commands_restore layer_palette_group_edit multi_document_captured_target_edit_and_history multi_document_baseline_history_failure --test-threads=1`: 최종 일곱 검사 통과(컴파일 1분 06초/실행 0.67초).
- 새 두 시나리오는 단일/다중 문서의 비연속 그룹·Shift 기준점·접힘, 빈 Undo/Redo·없는/같은 기록 행, 실제 잠금 명령/Undo/Redo/기록 행 왕복, RGBA·원본 버퍼 공유·마스크/선택, 64층 상위 비트와 재정렬/미선택 삭제·활성 변경, 예산 거부 시 문서/기록/선택 유지·복구 후 새 이동을 확인한다. 기존 색상/실제 그룹 조작과 문서 소유 대상 검사에도 그룹 유지 조건을 추가했다. 나머지 기존 기록/저장 실패·Redo 검사는 그대로 통과했다.
- 첫 실행은 여섯 검사 통과/64층 경계 한 곳 실패였다. 새 레이어가 끝이 아닌 활성 레이어 위에 삽입되는 기존 규칙을 fixture에 반영했고, 실제 활성 ID/인덱스를 사용해 엄격한 선택 비교를 유지했다. 사용하지 않는 test import도 제거했다. 제품 조건을 완화하지 않고 같은 일곱 검사가 통과했다.
- app all-target Clippy 6.83초·전체 fmt 검사 통과. 코어 기록/합성기/저장 자료를 바꾸지 않아 release 렌더링 workload를 반복하지 않았다. 최종 native 빌드는 41.67초에 통과했다. 고부하 단계는 한 번에 하나씩 실행하고 GUI 재시작 전 ondo wait를 확인했다.
- macOS 최종 앱에서 두 레이어 구분 색상 변경→Cmd+Z→Cmd+Shift+Z, 작업 내역 팔레트의 Initial state/변경 행 왕복을 확인했다. 각 단계에 `2개 선택`과 두 행의 실제 선택 표시가 유지됐다. 시험 문서만 저장하지 않고 닫고 내역 팔레트를 숨겼다. 원래 네 문서·128×96 선택 문서/두 레이어·펜 12/100%·빈 Undo/Redo를 확인했으며 정상 종료 뒤 preferences 전체 JSON은 baseline과 정확히 같았다. native 로그 panic은 기존 두 건으로 증가하지 않았다. 원래 작업으로 재시작한 QA 앱은 열어 두었다. 다른 OS/실제 펜은 이번 검증 범위가 아니다.
- 최종 binary SHA-256: `cdfabb9a2a8800950a4f81e963942a72e4955ac3bcd92e1c5e6f6c41be7a3e17`.
