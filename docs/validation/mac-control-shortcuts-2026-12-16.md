# Mac Control/Cmd 독립 지정 — 2026-12-16

## 동작

이전 Chord는 `command || ctrl`을 primary로 저장해 Mac Control/Cmd를 구분하지 못했다. 기본 문서 전환은 실제 Control+Tab인데 힌트가 Cmd+Tab이었고 검색도 두 수식 키를 합쳤다.

Mac physical Control을 별도로 보존한다. primary는 Mac Cmd, Windows/Linux Ctrl이다. Mac Control·Cmd·동시 조합은 다른 키 지정/충돌/검색/표시를 갖는다. 다음/이전 문서는 Control+Tab/Control+Shift+Tab이며 bare Tab 팔레트 숨김은 다른 modifier Tab의 fallback이 아니다. Mac OS가 쓰는 Cmd+Tab은 예약 처리한다. 입력/캡처/독립 창 전달의 기존 소유권·클립보드 단일 처리 경로를 재사용한다.

## 설정 보존

Preferences v33. 새 Control 필드가 없는 기존 조합은 primary/shift/alt와 명령을 유지한다. v32 이하의 primary Tab은 Mac에서 사용 가능한 Control Tab으로 이전하며 사용자 지정 소유자도 유지한다. 삭제한 기본 키를 다시 넣지 않는다. 예전 비-Tab primary는 Mac의 Cmd로 해석한다. 과거 자료는 물리 Control 구분 자체가 없었으므로 종전의 우연한 Control 별칭을 사용자 지정으로 복원할 수 없다. 필요한 Control 조합은 이제 별도로 추가한다.

Mac physical Control을 넣은 v33 설정은 이전 앱이 덮어쓰지 못하도록 버전 검사를 사용한다. 이 Mac 전용 modifier를 가진 설정 파일의 Windows/Linux 직접 복사는 지원하지 않으며 유효성 검사에서 보호한다. `.parfait` 문서/그림/브러시 형식과 별개다. 다른 OS의 기존 primary Ctrl 경로는 유지한다.

## 확인

- 첫 관련 검사 23개 중 21개 통과(컴파일 1분 07초/실행 2.00초). 기본 캐시·직렬화/충돌/제한, 설정 저장·실패·복원, 검색/IME, TextEdit·clipboard·palette·slider·팝업·획 소유권, Reselect/zoom 경로를 포함한다. 기존 test의 양쪽 OS modifier를 동시에 켠 표본은 실제 플랫폼 primary 형태로 수정했다.
- 두 실패는 modified Tab이 bare HidePalettes로 fallback하는 실제 정책 문제를 드러냈다. fallback에서 HidePalettes를 제거하고 OS Cmd+Tab 예약을 추가했다. 해당 키 검사/실행 경로/버전 변환 세 검사가 통과했다(컴파일 1분 00초/실행 0.44초).
- 기존 창 메뉴/키/visibility/기록 검사도 통과했다(캐시 빌드 0.60초/실행 0.63초). bare Tab 네 번 숨김/복원·캔버스 포커스/Redo 보존 검사도 통과했다(캐시 빌드 0.34초/실행 0.10초). 위 23개와 합해 관련 고유 검사 25개를 확인했다. 전체 앱/코어 검사를 반복하지 않았다.
- 최종 all-target Clippy 통과(5.92초), native 빌드 통과(44.56초). 모든 고부하 명령은 Ondo/-j 1로 순차 실행했고 두 native 재시작 전 Ondo wait를 마쳤다.

실제 Windows/Linux, 물리 타블렛/IME, OS가 가로채 전달하지 않는 조합을 이 Mac의 검증으로 대체하지 않는다.

## 실제 macOS QA

- 기존 v32 QA 설정은 키 지정 50개였다. 별도 로컬 baseline을 보관해 의도한 Tab 이전만 반영한 예상 자료와 비교했다. 자체 생성한 네 문서·128×96 선택 fixture·두 레이어·펜 12/100%·왼쪽 도킹이 대상이며 사용자 그림은 사용하지 않았다.
- 새 래스터 레이어에 실제 Ctrl+Shift+L, Undo에 Cmd+Shift+L을 서로 다른 키로 캡처/추가/적용했다. Ctrl 조합으로 새 레이어가 생기고 Cmd 조합으로 그 추가만 되돌아감을 확인했다. 저장 자료도 v33/52개 지정이며 Control에는 `control:true, primary:false`, Cmd에는 `primary:true`가 별도로 남았다.
- 정상 종료/재시작에서 두 조합의 힌트와 원래 문서/레이어·빈 Undo/Redo가 복원되었다. 검색 `Ctrl+Shift+L`은 새 레이어만, `Cmd+Shift+L`은 Undo만 찾았다. 두 임시 지정을 각각 제거하고 전체 기본값을 쓰지 않은 채 적용했다.
- UI의 다음/이전 문서는 `Ctrl+Tab`/`Ctrl+Shift+Tab`으로 표시·검색되었다. `Cmd+Tab` 검색은 결과 없음이며 OS 앱 전환 자체를 실행해 검증했다고 세지 않는다. 실제 Ctrl+Tab으로 4×3 문서로 이동하고 Ctrl+Shift+Tab으로 원래 128×96 문서에 복귀했다. bare Tab 두 번으로 팔레트 숨김/복원도 확인했다.
- 마지막 SQLite 읽기에서 v33의 50개 지정이 앞의 예상 baseline과 **정확히 일치**하고 임시 키 둘이 제거된 것을 확인했다. 원래 네 탭·두 레이어·선택/런처·도구/도킹·빈 Undo/Redo를 유지했다.
- 초반 native 자동 조작에서 일부 AX/화면 관찰이 뒤늦게 반영되었다. 포커스/후속 상태를 나눠 읽고 앱을 다시 선택해 실제 결과를 확인했다. 원인을 modifier 코드의 성능 문제나 개선으로 확정하지 않는다. 이후 정상 재시작의 검색/문서 전환/Tab 결과는 바로 관찰되었다. 한 CUA 호출의 변수 선언 순서 오류는 실행 전에 거부되었고 올바른 기존 바인딩 대입으로 수정했다.
- QA 로그는 5,142→5,253 bytes, 이전 미커밋 AccessKit draft panic은 한 건 그대로이며 새 panic/복구 경고는 없다. IMK mach-port 메시지가 한 건 추가되어 총 네 건이다. 오류 없는 로그나 물리 IME 검증이라고 표현하지 않는다.

Mac Control+Cmd 동시 조합은 이벤트/직렬화/소유자 검사에서 확인했으며 이 native 표본에서는 Control과 Cmd 두 조합을 실행했다. 실제 키보드/다른 OS·타블렛/멀티모니터 검증과 입력 지연 측정은 별도다.
