# 독립 팔레트 크기와 도킹 높이 보존 — 2026-12-17

macOS 별도 QA 앱의 컬러 휠을 독립 창으로 열고 마우스 밖 불투명도를 35%로 실제 지정했다. 처음 마우스가 밖인 화면의 낮은 불투명도와 제목 영역을 클릭한 뒤 100% 표시, 창 높이를 되돌려 마우스가 밖인 화면의 낮은 불투명도를 확인했다. 단순 바깥 드래그/OS 창 전환 시도는 관찰이 불명확해 focus-only 동작이나 모든 이탈 경로를 확인했다고 하지 않는다. 전환 시간/물리 장치·다른 OS를 측정하지 않는다.

## 발견과 변경

초기 own preferences에서 컬러의 도킹 높이는 190, 독립 창은 `[705, 227, 270, 219]`였다. 실제 아래 경계를 100 화면 px(50 논리 px) 키우자 독립 창 높이 269와 함께 도킹 높이까지 240으로 바뀌었다. 창 높이를 되돌려 원래 219/190으로 복원했다. 실제 resize와 preferences를 대조한 재현이며 추측으로 결함을 분류하지 않는다.

Native viewport의 매 프레임 geometry 기록이 `window_rect`뿐 아니라 `Placement.height`/`rect[2]`도 덮어쓰던 경로를 고쳤다. 이제 독립 OS 창의 위치/너비/높이는 `window_rect`에만 기록하며 도킹 선호 높이와 앱 안 floating rectangle은 유지한다. 본문 높이는 window_rect의 실제 펼친 높이를 따라 채워 별도 창을 키워도 빈 고정 본문을 남기지 않는다. 접은 창이나 일시적인 작은 viewport에서는 기존 window_rect의 유효한 펼친 높이(89 px 이상)를 보관한다. 처음 위치 기록이 없는 경우만 선호 높이+29를 fallback으로 쓴다. 기존 데이터 필드를 재사용하므로 preferences v36/그림·브러시 형식을 바꾸지 않는다. 이전에 이미 덮어쓴 도킹 높이를 자동 추정해 되돌리는 기능은 아니다. 앱 안 floating resize와 도킹 높이의 기존 관계는 이번 수정 범위가 아니다.

그림/입력/렌더 코어는 바꾸지 않아 전체 코어·그림 벤치마크/동일 setter 기대값 검사를 추가하지 않는다. 첫 Clippy/빌드는 6.28/37.89초, 본문 높이와 legacy collapsed rectangle fallback 보완은 6.16/37.75초에 통과했다. 접기·펼치기·원상 복원·재도킹/저장 상태는 아래에서 실제 관찰과 미검증을 구분한다.

## macOS 가장자리 resize 경로

현재 `chrome::resize_edges`는 `BeginResize`를 요청하지만, 설치한 winit 0.30.13의 [공개 API](https://docs.rs/winit/0.30.13/winit/window/struct.Window.html#method.drag_resize_window)와 로컬 공개 소스는 macOS `drag_resize_window`가 미지원임을 명시한다. 실제 경계 drag가 일정하게 적용되지 않은 관찰과 함께 확인했다. 우연히 OS 가장자리에서 된 resize를 앱의 custom handle 지원으로 세지 않는다.

macOS는 창의 여덟 방향에서 raw press/move/release를 추적해 위치/크기를 요청한다. 한 프레임에 끝난 drag도 처리하고 북/서쪽 resize 중 창 원점이 바뀌어도 OS 전역 좌표로 delta를 계산한다. 최소·최대 크기는 실제 viewport builder와 공유하며, 움직이지 않은 반대쪽 경계를 유지한다. Escape/포커스 이탈/최대화·전체 화면은 소유를 종료한다. 포인터가 창 밖으로 나가는 것만으로 진행 중인 resize를 버리지는 않는다. viewport별 작은 임시 상태와 layout pass별 결과만 보관한다. Windows/Linux는 기존 OS resize 요청을 유지한다.

이 경로에는 독립 수기 기대값의 여덟 방향/최소·최대/접힌 높이와 실제 egui batched event·원점 변경·release·Escape/focus·바깥 포인터 소유 검사 두 개를 추가했다. 단순 setter 테스트와 구분한다. 두 검사는 컴파일 58.50초, 실행 0.00초에 통과했다. Clippy 2.91초와 실행 빌드 37.80초도 통과했다. 이후 실제 chrome edge/central panel을 통과한 단일 프레임 drag가 올바른 위치·크기 viewport 명령을 내는 macOS 통합 검사 하나를 추가했다. 최종 세 검사·all-target Clippy·실행 빌드를 순서대로 확인한다.

## 실행 관찰과 한계

수정 실행본에서 팔레트 `−`/`+`를 눌러 실제 창이 540×438 화면 px → 540×46 → 540×438로 접혔다가 원래 높이로 펼쳐짐을 확인했다. 마우스 밖 35%를 100%로 되돌리고 왼쪽 재도킹했다. own QA preferences 전체 workspace가 시작 전 JSON과 정확히 일치했다: 컬러 height 190/rect `[372,192,270,340]`, window_rect `[705,227,270,219]`, 좌/우 열 260/250, 모든 위치·표시·접힘·불투명도 포함. 네 원래 탭과 활성 128×96 그림·선택 런처, 펜 12/100%, 래스터·숨김/잠긴 용지, 빈 Undo/Redo를 유지했다.

좌표를 지정한 CUA native drag/click은 이 독립 창에서 여러 번 무반응이었다. 임시 진단 빌드(41.09/38.65초)를 써서 확인하니 올바른 native bounds/포커스와 최대화·전체 화면 꺼짐은 관찰됐으나, 해당 drag의 primary pointer event는 팔레트에 도착하지 않았다. 접근성 헤더 요소를 지정한 오른쪽 클릭은 실제 secondary pointer event/문맥 메뉴를 만들었다. 앱 재선택/도구 세션 재연결로도 좌표 입력을 안정적으로 전달하지 못했다. 따라서 실패를 모두 제품 결함으로 추정하거나 macOS의 실제 테두리 drag를 통과했다고 하지 않는다. 확대된 창의 본문 채움, 북/서쪽 실제 OS 이동, 다중 모니터와 Windows/Linux 동작은 추가 실행 확인 대상이다. 임시 입력 진단은 소스에서 제거했다. QA 로그의 기존 AccessKit 초안 오류 이력은 이번 새 오류로 세지 않는다.

최종 대상 세 검사: 컴파일 1분 03초/실행 0.00초, 앱 all-target Clippy: 7.45초, 실행 빌드: 40.65초에 통과했다. `cargo fmt --all -- --check`와 diff 공백 검사도 통과했다. 임시 진단이 없는 최종 실행 바이너리 SHA-256은 `6339dc29c1dcfdff5d1adc2485268c2230e91ffc03a53aad583cf2e407135c80`이다. 정상 종료→재시작 뒤 같은 네 탭/원래 그림·선택·펜/레이어와 빈 Undo/Redo, 경고 없는 복구 저장 상태를 확인했다. 전체 workspace와 키맵 50개가 기존 baseline과 정확히 일치했다. QA 로그의 panic은 이전 초안의 한 건을 유지하며 새 panic은 없었다.
