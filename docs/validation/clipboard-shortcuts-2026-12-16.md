# 클립보드 단축키 입력 검증 — 2026-12-16

## 문제와 범위

고정된 egui-winit 0.36.2가 기본 Copy/Cut/Paste 키 누름을 semantic 이벤트로 바꾸고 원래 키 전달 전에 반환했다. 단축키 설정은 키를 캡처할 수 없고, 수식 키가 다른 조합/Windows Insert 별칭도 정확한 지정이 아니라 canonical 조합으로만 해석되었다. text가 없는 OS 클립보드의 Paste는 이벤트 자체가 없어 그림 붙여넣기에 도달하지 못했다. 기존 앱은 모든 clipboard 이벤트를 일반 키보다 먼저 실행해 같은 프레임의 명령 순서도 바꿀 수 있었다.

공개 egui-winit 크레이트를 같은 버전으로 vendor 고정하고 원래 raw 키를 semantic 바로 뒤에 보존한다. SHA-256·라이선스·변경 diff는 [패치 기록](../../vendor/egui-winit/PARFAIT-PATCH.md)에 있다. 공유 registry는 수정하지 않았고 Cargo.lock의 다른 패키지/버전은 바꾸지 않았다.

앱은 인접한 semantic/raw를 한 입력으로 묶고 정확한 지정 조합을 우선 실행한다. semantic-only 입력은 기존 canonical 해석을 유지한다. 입력 순서·repeat·슬라이더/텍스트/팝업/모달·독립 팔레트의 root 대기열 소유권은 같은 경로를 사용한다. 텍스트 필드와 이후 UI에는 paired raw를 남기지 않아 Shift+Delete가 한 번 더 삭제하지 않는다. 설정 캡처에서는 semantic을 소비하고 키만 받는다. Paste 문자열을 별도로 복사하거나 기록하지 않는다. 외부 서비스/그림 업로드는 없다.

## 검사

- 완료: Ondo를 거친 egui-winit pure 검사 1개, 컴파일 2.69초/실행 0.00초. C/X의 semantic→raw 순서, 원래 physical key/수식 키, V의 CRLF/빈 text/없음, key-up/일반 키, 불필요한 clipboard 조회가 없음을 mock closure로 확인했다.
- 첫 앱 대상 다섯 검사에서 네 개 통과(컴파일 1분 11초/실행 0.42초): C/X/V 설정 캡처, 실제 TextEdit의 Cut/Paste/Copy 단일 처리 및 원본 보존, 기존 독립 팔레트 root 전달, 슬라이더의 전역/지역 키 소유권. 명령 순서 검사는 앞부분을 통과했으나 held-key fixture에서 실패했다. 매 키 뒤 key-up을 넣던 helper가 repeat 표본도 해제해 egui가 새 누름으로 다시 분류한 것이 원인이었다. 실제 눌린 상태를 유지하는 표본으로 고쳐 해당 검사만 재실행해 통과했다(컴파일 1분 09초/실행 0.09초). 프로덕션 입력 코드는 이 fixture 보완 때문에 변경하지 않았다.
- 첫 all-target Clippy 통과(8.94초), 첫 native 빌드 통과(37.43초). 이후 vendor 전체 fmt로 생긴 무관한 포맷 변경을 원문으로 복원하고 기존 파일 중 lib.rs의 의도한 분기만 달라짐을 확인했다. 후속 검토에서 미지정 semantic/raw 조합도 모두 소비하도록 보완하고, raw-only Paste가 뒤의 semantic Paste를 먼저 소비하지 않도록 구분했다. 최종 소스의 동일한 앱 대상 다섯 검사가 모두 통과했다(컴파일 1분 07초/실행 0.43초). 무관한 포맷 복원과 최종 입력 보완을 포함한 native 빌드도 통과했다(55.26초). 최종 all-target Clippy도 통과했다(7.55초).
- 두 초기 앱 검사 호출은 Cargo의 필터 인자 위치와 존재하지 않는 lib target에서 즉시 거부되었다. 작업을 중복 실행하지 않고 `--bin parfait -- <filters>`로 바로잡았다.

## 실제 macOS 앱

Ondo wait 완료 후 별도 QA 앱을 정상 종료/재시작했다. 자체 생성된 네 문서·128×96 active 캔버스·선택/런처·두 레이어·Round pen 12/불투명도 100%·왼쪽 도킹을 보존했다.

1. 검색에 `실행 취소`를 한 번 붙여넣어 한 번만 표시되고 해당 명령이 선택됨을 확인했다.
2. 키 추가에서 실제 Cmd+C는 `Cmd+C`와 ‘사용 중: 복사’, Cmd+X는 `Cmd+X`와 ‘사용 중: 잘라내기’를 표시했다. 각 Esc는 키 캡처만 취소했다. search의 `실행 취소`는 그대로였다.
3. CUA의 클립보드 보존 paste로 자체 probe 문자열을 보내 Cmd+V 후보가 나타나고 search에는 삽입되지 않음을 확인했다. Cmd+Option+Shift+C도 모든 수식 키를 유지해 표시했다.
4. 임시 Cmd+V를 Undo에 추가/Enter 확정/적용했다. 기본 Cmd+Shift+N으로 새 빈 레이어를 하나 추가한 뒤, CUA paste를 보내 해당 레이어가 사라지고 Undo가 비활성/Redo가 활성으로 바뀌는 실제 사용자 지정 경로를 확인했다. OS의 기존 클립보드는 CUA paste가 복원했다.
5. 설정에서 임시 Cmd+V만 제거하고 기존 Cmd+Z를 유지해 적용했다. 정상 종료/재시작으로 원래 네 문서·두 레이어·선택/런처·펜 12/100%·도킹과 빈 Undo/Redo를 확인했다. 설정 전체 기본값으로 기존 키를 덮지 않았다.

QA 로그는 시작 5,031→종료 5,142 bytes, 이전 미커밋 AccessKit draft의 panic 한 건은 그대로 한 건이다. macOS IMK mach-port 메시지 한 건이 추가되어 총 세 건이며 UI 입력/정상 종료는 계속 동작했다. 새 panic/복구 경고는 없지만 오류 없는 로그라고 표현하지 않는다. 실제 타블렛/물리 한글 IME 및 이미지-only OS Paste는 이 native 표본으로 통과했다고 세지 않는다.

## 지원 한계

Windows/Linux의 실제 키보드와 물리 IME는 이 Mac 검사로 검증했다고 세지 않는다. Windows Insert/Shift+Delete는 portable 이벤트 표본과 플랫폼 분기를 구분한다. OS가 가로채는 키는 전달할 수 없으며, Chord의 Ctrl/Command primary 통합 및 macOS 문서 전환 힌트는 별도 후속 과제다. clipboard 내용 인식/이미지 크기·메모리/읽기·쓰기 설정은 기존 명령의 제한을 유지한다. 렌더링·저장 형식/필압 경로를 바꾸지 않아 렌더링 성능 향상이나 장치 지연 수치를 주장하지 않는다.

Subsequent modifier work: [Mac Control/Cmd validation](mac-control-shortcuts-2026-12-16.md) records independent Mac modifiers, exact search, Control+Tab hints, preferences v33 migration and native execution/restart. Earlier model limitations above describe the preceding round.
