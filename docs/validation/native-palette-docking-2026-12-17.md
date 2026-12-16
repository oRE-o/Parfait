# macOS 독립 팔레트 드래그 도킹 — 2026-12-17

기존 OS `StartDrag`는 창 이동만 하고 Parfait 도킹 입력/삽입선과 연결되지 않았다. 공개 [CSP 팔레트 안내](https://help.clip-studio.com/en-us/manual_en/690_interface/Palettes.htm)의 제목 막대 이동·붉은 삽입선·옆 새 열과 위아래 배치 흐름을 비교 기준으로 삼는다. 내부 코드나 비재배포 자산은 사용하지 않는다.

## 변경 범위

- macOS의 독립 팔레트 제목 영역에서 primary press/move/release를 추적한다. 4 논리 px를 넘는 이동부터 시작하고 잡은 점/원래 창 크기를 유지한다. 모서리 resize와 제목 버튼은 시작 영역에서 제외한다. 한 프레임 안에 끝난 드래그와 반복 layout pass도 처리한다.
- 매 event를 보고된 OS 창 원점으로 화면 좌표에 옮겨, 창 자체가 이동한 후에도 포인터 anchor가 튀지 않게 한다. 진행 중 PointerGone만으로 소유를 버리지 않고 release·Esc·포커스 이탈로 종료한다. Esc/포커스 이탈은 처음 위치로 되돌리며 도킹하지 않는다.
- 메인 창의 화면 원점을 빼 기존 도킹 hit test/삽입선/확정을 공유한다. 좌우는 열 전체 높이의 삽입선·새 열, 위아래는 해당 행 경계다. 드래그 중 잠시 50% 표시를 목표로 전환하고 캔버스 그리기를 차단한다. 놓은 뒤 정상 hover 불투명도로 돌아간다.
- 메인 창 밖/도킹 대상 없는 영역에서 놓으면 독립 창을 유지한다. 메인 창이 최소화됐거나 화면 원점을 알 수 없으면 도킹하지 않는다. 팔레트 숨김/다른 배치로 전환은 남은 제스처 소유를 비운다. 별도 창 geometry와 도킹 선호 높이는 계속 분리한다.
- 자식 창의 재도킹·숨김·닫기는 그 창의 UI 콜백 안에서 제거하지 않는다. 팔레트당 최신 요청 하나(최대 8개)를 보관하고 다음 메인 프레임에서 확정한다. 현재 OpenGL view를 그리는 도중 폐기하지 않도록 원래 배치를 해당 프레임 끝까지 유지한다. release 다음의 focus loss는 이미 끝난 드롭을 지우지 않으며, release 전 focus loss는 이동을 취소한다.
- Windows/Linux는 기존 OS 이동 요청을 유지한다. 화면 원점을 제공하지 않는 macOS 경로도 기존 요청으로 돌아간다. preferences/그림 형식을 바꾸지 않는다. 다중 DPI 모니터·다른 OS의 교차 창 도킹까지 지원/검증했다고 세지 않는다.

## 검증

M1 MacBook Air/macOS 15.7.5/Rust 1.99.1에서 `ondo run .../cargo-run test --offline --locked -j 1 -p parfait --bin parfait -- native_drag_ native_palette_drop_ native_header_input_ side_docking_ escape_restores_original_dock_order docking_feedback_tracks --test-threads=1`를 사용했다. 선행 일곱 검사는 1분 09초/0.58초에 통과했다. 자식 창 수명/이벤트 순서를 보완한 최종 아홉 검사는 1분 04초/0.58초에 통과했다. 전체 앱 suite는 반복하지 않았다.

새 입력 검사는 batched release·클릭 임계값·버튼/resize 경계 제외, 보고된 원점 변경 뒤 anchor 유지·PointerGone·Esc/focus를 확인한다. 실제 자식 viewport ID의 공유 제목 UI를 통과한 raw 입력에서 root 좌표/열 배치까지 연결하고, 같은 프레임에는 자식 배치를 보존하며 다음 root 프레임에만 도킹/숨김을 적용하는 것을 확인했다. root 검사에서는 음수 화면 원점의 기존 열 전체 marker와 대상 없는 종료를 확인했다. 기존 옆 도킹/삽입선·Escape 복원 검사도 포함한다. 이들은 OS 마우스 이벤트 전달이나 OpenGL 화면 검증을 대체하지 않는다.

최종 app all-target Clippy는 중첩 if 표기 정리 후 5.64초에 통과했고 fmt/diff check와 native 빌드 40.76초도 통과했다(선행 Clippy/native 6.93/40.24초). 최종 QA 실행 파일 SHA-256은 `e072300e352b2b247c1f2c3f0a20c7ed43e8ebc33563656656862cc6b9ab0fae`다. 그림 렌더링/합성기는 바꾸지 않아 그림 benchmark를 반복하지 않았다. 프레임/물리 펜 지연 개선 수치도 주장하지 않는다.

## 실제 macOS 관찰과 미검증

자체 64×64 시험 탭에서 컬러 팔레트를 분리했다. 창 위치가 `[705,227]`에서 여러 작은 이동 뒤 `[1138,267]`로 바뀌고 독립 크기 270×219·도킹 선호 높이 190·앱 안 floating rectangle은 유지됐다. 그러나 좌표 드래그가 새 raw 추적기를 실제로 통과했다는 증거는 얻지 못했으므로 이를 교차 창 드롭 성공으로 세지 않는다.

임시 진단 빌드(41.12/41.01초)에서 접근성 제목 클릭의 primary press/release와 오른쪽 클릭은 해당 자식 viewport에 도착했다. 반면 여러 좌표 드래그는 raw primary 이벤트가 없었고 일부는 제어 서버의 `windowNotFoundAtPosition`으로 거부됐다. 세션 재연결/창 선택 뒤에도 전체 드롭을 안정적으로 전달하지 못했다. 실제 창 원점은 메인 `[120,52]`·컬러 `[1138,267]`이었으며, headless 검사와 실제 OS 전달을 구분한다. 물리 마우스의 창 사이 드롭·Esc/hover 중간 프레임·다중 DPI/다른 OS는 후속 확인이다. 임시 진단 코드는 최종 소스/실행본에서 제거했다.

진단 중 기존 문맥 메뉴의 왼쪽 재도킹에서 glutin CGL의 `context to have a current view` panic으로 앱이 종료되는 실제 문제를 재현했다. 자식 콜백에서 배치를 즉시 제거하면 eframe이 root 그리기로 GL context를 돌리기 전에 해당 view를 정리할 수 있었다. 다음 root 프레임까지 배치를 유지하도록 고친 뒤, 실제 문맥 메뉴 재도킹→독립 창 재생성→×로 숨김→창 메뉴로 다시 표시→재도킹을 모두 앱 종료 없이 확인했다. 재실행의 복구 안내와 다섯 시험 문서도 확인했다. QA 로그의 panic은 이 재현에서 기존 1건→2건이 됐으며 수정 후에는 늘지 않았다.

시험 탭만 저장 없이 닫아 원래 네 탭·128×96 선택 문서·두 레이어·펜 12/100%·빈 Undo/Redo를 복원했다. 정상 종료 뒤 preferences 전체 JSON은 컬러의 마지막 독립 창 위치 외에는 baseline과 같았다. 닫힌 격리 QA 프로필의 해당 `window_rect` 한 필드만 시험 전 값으로 복원해 전체 JSON 일치를 확인했다. 사용자 앱/프로필/그림을 바꾼 조치가 아니다. 최종 QA 앱은 `ondo wait` 후 다시 열어 원래 네 탭/레이어/선택을 확인하고 열어 두었다. 온도/다른 고부하 작업 대기에서는 같은 세션을 보존하고 중복 작업이나 다른 앱 강제 종료를 하지 않았다.
