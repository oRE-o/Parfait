# Parfait UI와 기능 개발 기록

2026년 12월 27일 12시 29분부터 28일 0시 29분까지, 한국 시간 기준. [이전 인계](continuous-improvement-handoff-2026-12-27.md)와 [제품 방향](vision.md)을 바탕으로 작업한다. 작업표에서 먼저 할 일을 고르고 현재 코드와 대조한다. 기능을 마치면 사용 경로와 검사 결과를 기록하고 [다음 개선 과제](next-improvements.md)에서도 찾을 수 있게 연결한다. 실제 마우스·펜 및 OS 창 검사와 egui 모의 입력을 구분한다.

## 디자인 기준

- 그림 주변에서 가장 밝은 부분은 작품이 차지하게 한다. 도구와 레이어의 현재 선택, 키보드 초점, 적용 버튼에 강조색을 집중한다. 경고, 삭제, 드롭 경계와 사용자가 고른 레이어 색은 의미를 유지한다.
- 큰 장식과 불필요한 여백을 줄인다. 짧은 한국어 이름, 한영 검색, 아이콘 설명과 키보드 경로를 같이 제공한다. 작은 창에서 조절기를 줄이더라도 수치 입력과 확인·취소는 보이게 한다.
- 테마를 변경해도 문서, 캔버스 바탕, 브러시 잉크, 견본, 마스크 표시와 색 추출 값은 그대로 둔다. 저장소에는 앱 설정으로만 기록한다. 기존 사용자 단축키와 작업 배치는 유지한다.

## 작업표

- [x] **스킨 선택** — 네 가지 작업 화면 견본, 즉시 미리보기, 변경 전 복원과 기본값, 기존 프로필 호환, 한영 검색과 저장 후 재시작.
- [x] **작업 화면의 개성** — Parfait 로고와 제목줄, 활성 문서 탭, 커맨드 바와 팔레트 헤더의 우선순위를 다듬는다. 포인터를 올리거나 키보드로 이동할 때 상태가 구별되어야 한다. 좁은 열과 분리 창에서 드래그 영역을 지킨다.
- [x] **스킨 사용자화** — 선택한 스킨과 별개로 강조색을 고르고 복원한다. 작은 배율에서도 글자가 읽히고 선택을 색 이외의 표시로도 구별할 수 있어야 한다.
- [x] **설정 창** — 분류 목록 왼쪽 정렬, 섹션 간격과 버튼 우선순위, 검색 결과 없음, 변경 상태를 정리한다. 410×520 큰 글꼴과 넓은 화면에서 조합 입력·취소·저장 실패를 확인한다.
- [x] **보조 도구** — 기본 브러시 이름의 한영 표시와 검색을 연결한다. 개인 이름과 파일 내 이름은 유지한다. 팔레트 너비에 따른 열 전환과 미리보기·텍스트 겹침도 살핀다.
- [x] **브러시 등록** — 개별 브러시를 퀵 메뉴·커맨드 바에서 고른다. 복제·이동·앞 항목 삭제와 설정 취소 후 같은 브러시가 실행되고 잘못된 연결은 남지 않아야 한다.
- [x] **이미지 배치** — 큰 이미지를 가져올 때 배율과 위치를 입력하고 보간 결과를 미리 본다. 원본 파일과 실행 취소, 투명 경계, 탭 전환과 메모리 상한을 확인한다.
- [x] **컬러 세트** — 고정 견본을 여러 세트로 저장하고 컬러 휠에서 전환한다. 기존 프로필의 견본과 최근 색을 유지한다.
- [x] **색과 작업 공간** — 견본 팔레트 도킹과 배치 전환을 살핀다. 다른 문서나 워크스페이스로 전환해도 잉크와 기록이 섞이지 않게 한다.
- [x] **견본 파일 교환** — 로컬 GIMP Palette 파일에서 RGB 순서를 보존해 새 세트로 가져오고 선택한 세트를 내보낸다. 기존 견본 보호, 큰 파일 제한과 취소를 확인한다.
- [x] **Photoshop 견본** — 로컬 RGB ACO 파일을 읽고 내보낸다. 지원하는 색 공간과 정밀도를 명시하고 이름과 버전 정보가 손상된 파일의 부분 적용을 막는다.
- [x] **색상 조절** — 컬러 슬라이더를 작업 화면에 고정하고 메인·서브 전환, 컬러 휠과 수치 동기화, 좁은 창의 가독성을 확인한다.
- [x] **커맨드 바** — 자주 쓰는 명령을 한 버튼에 묶어 팝업으로 열 수 있게 한다. 설정 취소, 단축키와 기존 등록 순서를 지킨다.
- [x] **작업 화면 미리 설정** — 도구·색상·레이어 배치를 처음부터 일일이 옮기지 않고 고르게 한다. 현재 배치로 돌아오는 경로와 저장된 배치 보존을 확인한다.
- [x] **팔레트 도크 고정** — 폭과 높이 고정, 헤더를 끌어 이동하는 동작의 잠금을 각각 전환한다. 잠금 후에도 일반 버튼, 스크롤과 접기를 쓸 수 있게 한다.
- [x] **작은 이미지 배치** — 가운데에 바로 넣는 기존 동작을 유지하며 작은 그림도 배치 창에서 위치를 고를 수 있게 한다. 확대와 잘라내기 범위도 검토한다.
- [x] **합성 미리보기** — 이미지 배치 창에서 투명한 영역 아래로 기존 그림을 볼 수 있게 한다. 실제 레이어 순서, 마스크, 확대 배율과 메모리 상한을 확인한다.
- [x] **설정 안내** — 첫 실행과 도움말에서 추천 배치, 다른 앱의 도구 키, 스킨과 필압 조절 화면으로 바로 갈 수 있는 경로를 살핀다.
- [x] **강조색 직접 지정** — 인터페이스에서 HEX 색을 입력하고 명도 대비를 확인한다. 선택 배경과 아이콘 가독성, 초기화·취소, 기존 8가지 선택지와 설정 호환을 지킨다.
- [x] **스킨 파일** — 스킨과 강조색만 로컬 파일로 내보내고 다시 불러온다. 글꼴·작업 공간·브러시·작품은 포함하지 않는다. 크기 제한, 알 수 없는 버전, 읽기 실패와 덮어쓰기 방지를 확인한다.
- [x] **레이어 목록의 밀도** — 행 높이와 미리보기 크기를 조절할 때 선택·마스크·드래그 영역을 확인한다. 보조 도구의 크기 조절도 함께 살핀다.
- [x] **필압 보정** — `--calibrate-pressure`에서 곡선과 시험 영역을 보여 준다. 한글 안내, 작은 창과 큰 글꼴, 닫기·단축키, 저장 실패 시 원래 곡선 복구와 재시도를 점검한다. 마우스의 100% 입력은 자동 보정에 포함하지 않는다.
- [x] **내 배치 미리보기** — 등록과 관리에서 실제 구성의 축소도와 팔레트 수를 보여 준다. 취소·순서 변경·저장과 화면 전환을 분리한다.
- [x] **설정 창의 일관성** — 단축키·워크스페이스·필압 설정을 스킨별로 열어 창 제목, 버튼 순서, 키보드 조작, 좁은 창과 큰 글꼴을 점검한다.
- [x] **브러시 찾기** — 검색 결과를 ↑ ↓로 이동하고 보이는 항목을 Enter로 선택한다. 조합 중인 한글, 즐겨찾기, 검색어 초기화와 Esc 취소를 확인한다. 좁은 창에서도 현재 선택과 이동할 후보를 구별한다.
- [x] **브러시 시험 그리기** — 보조 도구 상세에서 실제 브러시와 필압으로 별도 시험 영역에 그려 보고 곧바로 지운다. 원본 문서, 기록, 잉크, 복구 데이터를 유지한다. 시험용 버퍼와 작업량에 상한을 두고 실제 캔버스와의 차이를 표시한다.
- [x] **단축키 파일 교환** — 기기별 키와 브러시 이름 연결을 검증한다. 저장 전 초안을 미리 보고 취소하거나 새 파일로 내보낸다.
- [x] **작업 공간 파일** — 작업 공간 하나를 미리 보고 새 개인 배치로 추가한다. 분리 창과 모니터 좌표, 중복 이름, 파일 덮어쓰기 방지와 취소를 확인한다.
- [x] **그리드와 눈금자** — 표시 메뉴의 예정 항목을 단계별로 연결한다. 기존 800% 픽셀 격자와 별도로 간격·분할 수를 정하고 미리 본다. 회전·반전·확대·스크롤 후 문서 좌표와 맞추고, 화면에 그리는 선 수를 제한한다. 캔버스 픽셀과 출력 파일에 포함하지 않는다.
- [x] **스냅** — 도형·선택의 시작점과 끝점을 그리드 교차점에 맞춘다. 자유 그리기, 필압과 임시 도구는 그대로 유지한다. 화면에 스냅 지점과 잠시 해제하는 방법을 알려 준다.
- [x] **선택 경계 표시** — 선택을 유지한 채 외곽선만 잠시 숨긴다. 탭마다 상태를 구별하고 사용자에게 선택이 남아 있음을 알린다.
- [x] **브러시 관리** — 프리셋 이름을 변경해도 즐겨찾기·도구 분류·단축키·퀵 메뉴를 유지한다. 다른 이름으로 저장과 이름 변경을 구분한다. 같은 이름, 길이, 취소, 재시작을 검증한다.
- [x] **커맨드 바 표시** — 창 메뉴에서 커맨드 바를 숨기고 되돌린다. 아이콘과 그룹·구분선, 기존 키 설정을 그대로 두고, 숨긴 상태에서도 설정에 들어갈 경로를 남긴다. 캔버스 중심과 드래그 중 입력을 확인한다.
- [x] **회전 프리셋** — 표시 → 회전 / 반전의 90°·180°·270°를 실제 보기 명령에 연결한다. 화면 중심, 반전, 탭 상태와 원본 픽셀을 보존하며 문서 자체를 돌리는 명령과 구분한다.
- [x] **안내선** — 캔버스 가장자리·중심선 스냅과 표식을 독립적으로 켤 수 있게 한다. 그리드와 우선순위가 충돌하지 않도록 가까운 후보를 미리 보여 주고 도형·선택·임시 해제를 검증한다.
- [x] **도움말과 앱 정보** — 첫 실행 안내와 중복되는지 확인하고 로고·도움말의 경로를 정리한다. 버전·플랫폼과 로컬 설정 경로를 구분하고, 개인 파일 경로 없이 문제 보고용 기본 정보만 복사할 수 있게 한다.
- [x] **화면 명도** — 그래파이트·라군·자두의 바탕과 패널 밝기를 바꾸고 스킨별로 글자와 강조색 대비를 확인한다. 클래식 원색과 캔버스는 보존한다. 미리보기·기본값·취소, 이전 설정과 .pskin 호환을 확인한다.
- [x] **퀵 액세스** — 창 메뉴에서 고정하거나 분리한 팔레트로 자주 쓰는 명령을 실행한다. 기존 퀵 메뉴의 순서·편집과 공유하고, 브러시·단축키, 실행 불가 사유, 다른 문서와 독립 창의 입력을 확인한다.
- [x] **정렬과 분포** — 기존 정렬 명령을 한 곳에서 고르는 팔레트를 검토한다. 정렬 기준과 선택 개수를 보여 주고 실행 조건, 유효하지 않은 선택, 실행 취소를 확인한다.
- [x] **작업 정보** — 캔버스 좌표와 크기·확대율, 선택 영역을 읽을 수 있게 한다. 매 프레임 합성하거나 원본 픽셀을 복사하지 않는다. 회전·반전과 문서 전환을 점검한다.
- [x] **공통 아이콘** — 팔레트 머리글, 커맨드 바와 퀵 액세스에서 동일한 기능을 같은 아이콘으로 표시한다. 설정·내보내기·선택 명령 등 자주 쓰는 글자 버튼을 점검하고 접근성 이름, 도구 설명과 작은 크기에서의 구별을 확인한다.
- [x] **아이콘과 설정 목록** — 커맨드 바와 퀵 메뉴 설정에서 등록 전후 같은 아이콘을 보여 주고 좁은 창·큰 글꼴에서 이름과 단축키가 충돌하지 않게 한다. 색상 슬라이더와 정렬, 팔레트와 동작이 비슷하게 보이는 경우를 검토한다.
- [x] **참조 그림** — 서브 뷰에서 로컬 이미지를 열고 확대·이동·색 추출을 할 수 있게 한다. 작업물이나 최근 파일과 분리하고 이미지 크기와 메모리 사용을 제한한다.
- [x] **보기와 변형 아이콘** — 확대율, 회전, 좌우 반전과 도구 크기 명령에 일관된 기호를 붙인다. 화면만 바꾸는 동작과 픽셀을 편집하는 동작, 묶음과 단일 명령을 구별하고 설정 목록에서도 확인한다.
- [x] **도구 슬라이더** — 창 메뉴의 미구현 항목을 실제 팔레트로 연결한다. 펜 크기와 불투명도를 빠르게 바꾸고 세로·가로 배치와 도구 전환, 키보드와 숫자 입력, 분리 창을 점검한다.
- [x] **작업 공간 시작 배치** — 선화·채색 등 목적별 배치를 검토하고 사용자 배치 보존, 미리보기·취소와 이전 배치 복원을 확인한다.
- [x] **레이어 속성 접근** — 선택 레이어의 편집 가능한 설정을 찾기 쉽게 하고 마스크·잠금·여러 레이어 선택과 작업 취소를 점검한다.
- [x] **선택 런처 아이콘** — 선택 해제와 창 닫기, 선택 반전과 레이어 전송, 변형과 벡터 레이어를 서로 구별한다. 선택 런처와 설정, 커맨드 바, 퀵 메뉴의 아이콘과 설명을 공유한다. 스킨별 바탕·경계·비활성 대비와 좁은 캔버스, 단축키·순서 복원을 확인한다.
- [x] **선택 런처 사용자화** — 기존 11개 동작의 순서·표시를 지키면서 선택 안팎 마스크와 자주 쓰는 선택 명령을 직접 넣을 수 있게 한다. 숨긴 항목, 순서 이동, 취소·초기화와 이전 설정 읽기를 점검한다.
- [x] **변형 런처** — 변형 중 확인·취소와 필요한 조작을 그림 가까이에서 접근하도록 한다. 표시 메뉴에서 켜고 끄며 기존 변형 편집기와 같은 적용 경로를 사용한다. 좁은 화면, 키보드 취소와 캔버스 포인터 충돌을 확인한다.
- [x] **배치 파일 접근** — 현재 창 → 워크스페이스에서 배치 파일 가져오기와 내보내기까지의 단계를 줄인다. 기존 관리 창의 미리보기·이름 충돌·취소·새 파일 보호 규칙을 재사용한다.
- [x] **변형 설정 창** — 숫자 설정 창이 우측 상단 핸들을 가릴 수 있다. 첫 배치와 접기, 큰 글꼴의 수치 입력과 적용 버튼을 개선한다. 사용자가 직접 옮긴 위치를 보존한다.
- [x] **문서 탭과 보기** — 표시·창 메뉴에서 실제로 조절할 수 있는 탭과 탐색 UI를 점검하고 작은 아이콘과 한영 설명을 통일한다. 변경 전후 탭 전환과 캔버스 중심, 저장 상태를 확인한다.
- [x] **보기 도구 통일** — 내비게이터와 하단 조정 바, 커맨드 바에서 확대·축소·맞춤·회전·반전 아이콘과 한영 설명을 공유한다. 선택 상태와 단축키, 작은 폭의 조작을 확인한다.
- [x] **캔버스 스크롤 바** — 표시 메뉴의 미구현 스크롤 바를 선택적으로 켜고 확대된 그림을 양방향으로 이동한다. 회전·반전 화면과 펜 입력 경계, 자동 맞춤 및 화면 중심 보존을 확인한다.
- [x] **새 그림 창** — 이름과 규격, 배경 설정을 작은 창과 큰 글꼴에서 확인하고 가로세로 전환, 미리보기와 확인·취소 경로를 개선한다.
- [x] **최근 파일** — 최근 사용 파일의 형식과 경로를 식별하고 파일 자체를 건드리지 않고 한 항목만 목록에서 지운다. 개인정보 설정과 저장 실패 시 복원을 확인한다.
- [x] **복구 대기 항목** — 복구할 그림의 식별과 재시도·원본 찾기·이번만 건너뛰기 동작을 작고 읽기 쉬운 한영 UI로 정돈한다. 저장·복구 경로의 기존 보호 규칙을 확인한다.
- [x] **그림 닫기와 저장 충돌** — 저장·다른 이름으로 저장·변경 버리기·취소를 아이콘과 한영 설명으로 구분한다. 긴 파일 경로와 작은 창에서도 선택이 잘리지 않고, 저장 중 닫기만 취소하는 동작과 외부 변경 보호가 유지되는지 확인한다.
- [x] **저장 진행 목록** — 원본 저장 중인 문서 이름과 경과 시간, 위치와 탭 이동을 좁은 창에서 쉽게 구분한다. 오래 걸리는 저장 안내와 비활성 문서의 전환 동작을 확인한다.
- [x] **새 그림 저장 상태** — 초기 빈 탭에 수정 표시와 저장 필요 문구가 붙는지 확인한다. 빈 상태에서 저장·닫기·복구 동작을 바꾸지 않고 실제 변경 표시가 일관되게 보이도록 한다.
- [x] **저장 상태로 되돌리기** — 고정 폭 확인 창을 반응형으로 바꾸고, 원본 위치와 현재 그림, 읽는 중과 대기 중, 실행 취소 가능 여부를 구분한다. 원본 다시 읽기와 취소를 공통 아이콘으로 표시하고 복구와 Undo를 검증한다.
- [x] **PSD 열기 선택** — 레이어를 유지한 결과와 통합 그림의 차이와 손실 안내를 확인하고 선택지와 확대 보기, 열기·취소 동작을 다듬는다. 실제 Photoshop 및 CSP 왕복 검증은 별도 과제로 남긴다.
- [x] **PSD 출력 선택** — 가져오기와 내보내기에서 같은 레이어·통합 아이콘을 사용한다. 다시 메뉴로 가지 않고 PSD 출력 방식을 바꾸고, 밑그림과 저장 선택, 픽셀로 변환되는 요소와 숨겨진 내용의 처리 차이를 확인할 수 있게 한다.
- [x] **PSD 저장 선택 제외** — 외부 전달용 PSD에서 숨겨진 저장 선택 영역까지 제외할 수 있게 한다. 기존 기본값을 유지하고 옵션 해제 시 레이어·통합 두 방식의 채널과 원본 보존을 확인한다.
- [x] **[마감](#마감)** — 최종 코드와 원격 커밋을 대조하고 [12월 28일 인계](continuous-improvement-handoff-2026-12-28.md)에 별도 장비·앱 확인과 다음 개발 범위를 구분했다.

## 검증 기록

### 스킨 선택

환경설정 → 인터페이스 → UI 스킨에서 그래파이트·라군·자두·클래식을 선택한다. 검색어로 ‘스킨’, ‘테마’, ‘UI Skin’, ‘Theme’와 각 스킨의 한영 이름을 사용할 수 있다. 선택한 작업 화면에 체크가 표시된다. 변경 전으로는 창을 열기 전의 스킨으로, 기본값으로는 그래파이트로 돌아간다. 확인 또는 Cmd/Ctrl+Enter로 저장한다. 취소하거나 창을 닫으면 저장된 색으로 돌아간다.

[스킨 정의](../apps/parfait/src/theme/skin.rs)와 [견본 선택기](../apps/parfait/src/settings/preferences_ui/skin.rs)는 그림 데이터와 독립적이다. [환경설정 버전 59](../apps/parfait/src/preferences.rs)는 버전 58 이하를 클래식으로 열고 새 프로필에는 그래파이트를 적용한다. 스킨과 강조색의 파일 교환은 아래 ‘스킨 파일’에서 다룬다. 밝은 테마는 후속 범위다.

[스킨 입력 검사](../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서 410×520 창에 UI 글꼴을 24로 설정했다. 한영 검색, 네 견본 클릭, 변경 전 복원, 기본값, 취소, 단축키 저장과 재실행, 글꼴·문서·배경·잉크 보존을 확인했다. 버전 58 프로필은 기존 글꼴과 클래식으로 복원되고 알 수 없는 스킨이 있는 설정은 덮어쓰지 않는다. macOS에서 관련 검사 34건이 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  theme::tests settings::preferences_ui::tests settings_apply_failure settings_drafts_cancel \
  theme_skin brush_editor_search_conflicts compact_shortcuts_filter registered_color_command \
  controller_ legacy_cache_upgrades preferences::tests::keymap_restart_ \
  every_menu_opens toolbar_dividers_follow compact_library painted_labels_follow --test-threads=1
```

[그래파이트 실행 화면](images/graphite-2026-12-27.png)은 `e1f5146`을 별도 프로필로 실행한 macOS 1440×920 창의 2배 해상도 캡처다. 네 견본과 현재 선택 체크, 표시 설정, 팔레트 여덟 개의 불투명도, 확인·취소가 한 창에 보인다. [이전 화면](images/preferences-2026-12-27.png)과 비교하면 빈 공간이 줄었다. 라군·자두·클래식은 모의 입력으로 검사했다. 좁은 단축키 입력 창에서 브러시 이름도 실제 프리셋 이름으로 표시하도록 고쳤다.

### 작업 화면의 개성

- [펜촉 모양의 P 로고](../apps/parfait/src/chrome/mark.rs)를 누르면 설정 메뉴가 열린다. 긴 문서 이름은 제목줄 폭에 맞춰 줄이고 마우스를 올리면 전체를 표시한다. 현재 문서 탭과 커맨드 바의 선택 항목에는 밑줄을 그린다.
- [팔레트 제목줄](../apps/parfait/src/workspace/header.rs)에 종류별 아이콘과 이동 손잡이를 표시한다. 제목을 두 번 클릭하거나 키보드로 제목에 초점을 두고 Enter를 누르면 접고 펼친다. 한 번 클릭하고 끌면 이동한다. 폭이 좁은 도구 아이콘 열에서는 손잡이 전체를 이동에 쓴다.
- 도구는 선택 표시를 왼쪽에 둔다. 레이어 목록에서는 다중 선택 중에도 현재 편집 중인 행에 펜촉과 밑줄을 표시한다. 레이어의 사용자 지정 라벨 색은 유지한다.

macOS에서 관련 검사 29건이 통과했다. [로고 메뉴와 Esc](../apps/parfait/src/menus/tests.rs), [도구 전환과 보기 반전](../apps/parfait/src/settings/command_bar/tests.rs), 팔레트 분리·복귀·크기 변경과 복원, 문서 탭 이동과 레이어 편집을 egui 입력으로 확인했다. [문서 탭 위치](../apps/parfait/src/document_tabs/tests.rs)는 실제 커맨드 바 하단과 캔버스 상단 사이에 있어야 하고 [분리 직후 높이](../apps/parfait/src/workspace.rs)는 창 크기에 맞춰 배분됐던 팔레트 높이와 같아야 한다. 이 두 검사의 고정 수치를 실제 배치에 맞춰 교체했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  workspace::header:: shared_header_ batched_tool_rail_drag native_header_input \
  header_context_menu drag_detaches solid_dock_scrollbars window_actions_ \
  settings::command_bar::tests eight_korean_menus every_menu_opens application_mark_ \
  parent_color_and_canvas_color tab_drag_reorders full_workspace_places_tabs \
  canvas_commands_follow double_click_renames check_shift_and_group compact_library --test-threads=1
```

[작업 화면 캡처](images/workspace-identity-2026-12-27.png)는 `8aa3a84`을 macOS에서 별도 프로필로 실행한 결과다. 환경설정을 닫은 1440×920 창을 2배 해상도로 확인했다. 제목줄, 활성 탭, 접힌 브러시 크기, 펜 도구와 현재 레이어 표시가 보인다. 분리된 OS 창을 다른 모니터로 옮기는 동작과 실물 타블렛은 별도 검증이 필요하다.

캡처에서 기본 브러시 이름이 영어로 표시되고 도구 속성의 이름표가 획 일부를 덮는다. 보조 도구 작업에서 한영 이름과 긴 이름의 배치를 함께 살핀다.

### 스킨 사용자화

환경설정 → 인터페이스 → 강조색에서 하늘·민트·호박·산호·장미·보라·은빛을 미리 볼 수 있다. 스킨을 바꿔도 고른 색을 유지하며, 네 가지 스킨 견본도 함께 갱신된다. 첫 견본이나 ‘스킨 기본색’을 누르면 다시 각 스킨의 색을 따른다. ‘변경 전으로’는 해당 묶음만 창을 열었을 때로 되돌린다. 확인으로 저장하며 취소하면 스킨과 강조색 모두 원래대로 돌아온다. 한영 검색어로 ‘강조색’, ‘Accent Color’, ‘민트’, ‘Amber’ 등을 지원한다.

- [강조색 조합](../apps/parfait/src/theme/accent.rs)은 밝은 선과 어두운 선택 배경을 짝으로 둔다. [견본](../apps/parfait/src/settings/preferences_ui/skin.rs)에 색상명과 선택 체크 표시를 붙였다. [주요 동작 버튼](../apps/parfait/src/widgets.rs)은 호출부에서 역할을 명시한다. 클래식 기본 스타일도 선택한 설정으로 판단한다.
- [설정 버전 60](../apps/parfait/src/preferences.rs)은 59의 스킨을 보존하고 58 이하는 클래식으로 연다. 기존 사용자에게는 스킨 기본색을 적용한다. 잘못된 값이 든 프로필은 덮어쓰지 않는다. 문서와 복구 형식은 유지했다.
- macOS에서 관련 검사 36건 통과. [410×520, 글꼴 24 입력 검사](../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서 견본 8개, 스킨 전환, 취소·저장·재실행, 초기화, 문서·잉크·캔버스 설정 보존을 확인했다. [쓰기 실패 후 재시도](../apps/parfait/src/settings/tests.rs)에서는 초안과 저장된 값이 분리된다. 신규 강조색 7개와 스킨 4개의 28가지 조합에서 일반 글자와 강조색은 선택·패널·창 배경에 대해 계산한 명암비가 4.5 이상이었다. [직접 지정](#강조색-직접-지정)을 추가했다. 외부 스킨 파일은 후속 범위다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  theme:: settings::preferences_ui::tests settings_apply_failure settings_drafts_cancel \
  preference_search_navigates action_rows_align compact_shortcuts_filter draft_settings_apply \
  copy_search_and_compact sliders_change_two narrow_slider_window registered_color_command \
  legacy_cache_upgrades --test-threads=1
```

[라군과 호박 강조색 실행 화면](images/lagoon-amber-2026-12-27.png)에서 네 견본의 강조색, 선택 표시, 로고와 확인 버튼을 확인했다. macOS 1440×920, 2배 해상도다. 분리 팔레트의 마지막 행은 스크롤해야 보인다. 아래 설정 창 작업에서 분류 정렬과 글꼴 슬라이더, 섹션 간격을 조정했다.

**반복 캡처 방법**  macOS에서는 eframe의 초기 프레임 덤프가 검게 나와서 앱의 [화면 캡처](../apps/parfait/src/diagnostics.rs)에 단발 실행 옵션을 추가했다. 새 검증 프로필과 새 출력 경로를 명시한다. 필요하면 별도 검증용 설정 파일만 미리 넣는다. 실제 사용자 세션은 사용하지 않는다.

```sh
qa=$(mktemp -d)
mkdir "$qa/profile"
# 로컬 Mac에서는 실행 직전에 ~/.local/bin/ondo wait
target/debug/parfait --data-dir "$qa/profile" --edit preferences --screenshot-once "$qa/settings.png"
```

기존 `--screenshot`은 창을 계속 열어둔다. `--screenshot-once`는 요청한 메인 창의 PNG를 저장한 뒤 그 검증 인스턴스에만 정상 종료를 요청한다. 이번 실행은 별도 앱 번들로 열었고 종료 후 해당 프로필의 `session.sqlite`에서 `meta.clean_shutdown = 1`을 확인했다.

### 설정 창

- 환경설정에서 편집한 항목은 분류 오른쪽의 점과 항목 제목 옆 ‘변경됨’으로 구별한다. 아래쪽 ‘변경됨’ 버튼을 누르면 저장하지 않은 묶음이 나온다. 항목을 고르면 검색 필터를 해제해 해당 위치로 이동한다. 변경을 되돌리면 목록에서도 빠진다.
- [변경 목록](../apps/parfait/src/settings/preferences_ui/changes.rs)은 글꼴 크기와 복구 지연처럼 두 곳에 있는 설정을 한 번씩만 센다. 분리 팔레트는 실제 불투명도 변경만 포함한다. 검색어, 창 위치, 팔레트 순서 등은 제외한다.
- [검색 결과가 없을 때](../apps/parfait/src/settings/preferences_ui.rs) 전체 보기·필압·스킨·자동 저장을 바로 선택할 수 있다. 검색어와 분류를 바꿔도 초안은 남고 확인해야 저장된다.

관련 검사 34건이 macOS에서 통과했다. [410×520, 글꼴 24 검사](../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서는 검색 실패 후 제안 선택, 다른 분류의 변경 내용으로 이동, 화면 아래 불투명도 행으로 스크롤, 복원·취소와 조합 입력을 확인했다. 1440×920에서는 분류 왼쪽 정렬, 글꼴 슬라이더와 숫자 입력 분리, 팔레트 8개 행의 위치를 확인했다. [설정 쓰기 실패 후 초안 유지와 재시도](../apps/parfait/src/settings/tests.rs)도 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  settings::preferences_ui::tests settings_apply_failure settings_drafts_cancel \
  preference_search_navigates action_rows_align preferences_command_search \
  compact_picker_ toolbar_dividers_follow --test-threads=1
```

[설정 창 실행 화면](images/preferences-navigation-2026-12-27.png)은 `9f7c8db`을 별도 macOS 프로필에서 실행한 결과다. [이전과 같은 라군·호박 조합](images/lagoon-amber-2026-12-27.png)과 1440×920 창, 기본 글꼴 크기에서 마지막 ‘도구’ 행까지 스크롤 없이 보인다. 좁은 창과 큰 글꼴에서는 분류 선택기와 스크롤을 유지한다. 변경 목록에서 이동하는 동작은 egui 모의 입력으로 확인했다. 단발 캡처 후 검증 세션의 정상 종료도 확인했다.

### 보조 도구

보조 도구의 돋보기를 누르면 모든 분류에서 브러시를 찾는다. 한글·영문과 공백, 대소문자를 함께 처리한다. 별은 즐겨찾기만 보이게 하고, 행 오른쪽에는 현재 소속 분류를 표시한다. 결과를 누르면 해당 분류로 이동한다. 즐겨찾기 지정과 가져오기·내보내기·기본 브러시 복원은 더보기에서 한다. 평소에는 검색 입력란을 숨긴다.

[브러시 찾기](../apps/parfait/src/brushes/finder.rs)는 기본 16종의 저장 이름과 정확히 일치할 때만 한영 별칭을 사용한다. 같은 이름으로 덮어쓴 사용자 프리셋도 해당 별칭이 보인다. 원래 이름, 파일과 단축키 식별자는 유지한다. 목록에는 짧은 이름을 쓰고 설명, 보조 도구 추가와 단축키 편집에는 두 언어를 모두 표시한다. 열당 240을 넘기면 열을 늘린다. [속성·상세 창](../apps/parfait/src/brush_details.rs)은 이름을 획 위쪽 별도 줄에 두고 상세·필압 창은 현재 스킨을 따른다.

[팔레트 모의 입력](../apps/parfait/src/brushes.rs)에서 190~560 너비, 즐겨찾기 전환, 다른 분류의 지우개와 펜 선택, 잉크·문서 보존을 확인했다. [단축키 편집](../apps/parfait/src/shortcuts/editor/tests.rs)에서 한영 검색과 개인 이름 저장을 확인했다. macOS 관련 검사 26건이 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  brushes::tests brush_details::tests brush_editor_search_conflicts brush_shortcuts_cycle --test-threads=1
```

[자두 스킨과 민트 강조색의 보조 도구 상세](images/brush-library-2026-12-27.png)는 macOS 별도 프로필의 빈 문서에서 `--brush-details --screenshot-once`로 확인했다. 2880×1840 화면에서 획과 이름, 상세 창 조절기 및 하단 버튼이 겹치지 않았다. 정상 종료 기록은 1이었다. 실제 IME 조합 중 Enter와 작은 분리 창에서의 검색 팝업 위치는 별도 수동 확인 대상이다.

### 브러시 등록

보조 도구에서 브러시를 우클릭하고 ‘퀵 메뉴 등록…’이나 ‘커맨드 바 등록…’을 고른다. [설정 창](../apps/parfait/src/settings/command_picker.rs)에 해당 브러시를 미리 추가해 둔다. 이미 등록했다면 그 위치를 보여 준다. 16개를 모두 채웠다면 검색어를 유지하므로 빈자리를 만든 뒤 원하는 브러시를 추가할 수 있다. 위치와 구분선을 편집하고 확인한다. 되돌리기로 직전 편집을 복원할 수 있고 취소하면 기존 목록을 유지한다.

설정에서 직접 한영 이름·개인 이름·단축키를 검색해도 된다. [F1 단축키 안내](../apps/parfait/src/shortcuts/guide/quick.rs)에서는 브러시를 검색하고 Shift+Enter 또는 더하기를 눌러 퀵 메뉴 등록을 확인한다. 브러시는 등록할 때 바뀌지 않는다. 실제 버튼을 누르면 지금 배정한 분류로 이동하며 잉크는 유지한다. 커맨드 바에서 활성 브러시는 강조색과 밑줄로 표시한다.

[설정 버전 61](../apps/parfait/src/preferences.rs)은 로컬 보관함 순번을 검사한다. [프리셋 삭제](../apps/parfait/src/brushes.rs) 시 단축키와 양쪽 메뉴, 구분선에서 삭제한 항목만 빼고 뒤 항목은 한 칸씩 당긴다. 설정 초안이나 다른 편집 창이 열렸을 때는 삭제를 막는다. 도구 순환은 기존의 도구 단위 순서를 유지한다. 브러시 파일과 문서·복구 형식은 그대로다.

macOS에서 [한영 검색·초안·복제·분류 이동·삭제·재시작](../apps/parfait/src/settings/command_picker/tests/search.rs), [커맨드 바 선택](../apps/parfait/src/settings/command_bar/tests.rs), [퀵 메뉴 실행](../apps/parfait/src/settings/quick_menu/tests.rs), [F1 등록](../apps/parfait/src/shortcuts/guide/tests/quick.rs), [단축키와 구분선 정리](../apps/parfait/src/shortcuts/spring/tests.rs) 등 관련 검사 33건이 통과했다. 우클릭 경로의 초안 되돌리기를 추가한 뒤 명령 목록 검사 13건을 다시 통과했다. 마우스·키 입력은 egui 모의 입력이다. 실제 분리 창 우클릭, 파일 선택기로 같은 이름의 프리셋을 내보냈다가 다시 가져오는 경로는 수동 확인이 남았다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  settings::command_picker::tests settings::command_bar::tests settings::quick_menu::tests \
  shortcuts::guide::tests::quick brush_shortcuts_cycle corrupted_lists legacy_cache_upgrades \
  keymap_restart_ --test-threads=1
```

[그래파이트·민트 커맨드 바 설정](images/brush-commands-2026-12-27.png)은 2880×1840 macOS 별도 프로필에서 확인했다. 첫 화면에서 구분선 문자가 빈 사각형으로 보이고 목록 아래가 비었다. 구분선 아이콘을 직접 그리도록 바꾸고 목록 높이를 늘려 기본 명령 여섯 개와 브러시 세 개의 이름이 함께 보인다. 퀵 메뉴에서도 브러시 여섯 개와 일반 명령 세 개를 확인했다. 두 캡처 모두 정상 종료 값은 1이었다.

실행 화면을 확인할 때 `--edit command-bar` 또는 `--edit quick-menu`에 `--screenshot-once`와 새 `--data-dir`을 지정한다. 설정만 복사할 수 있고 `session.sqlite`가 있는 폴더와 이미 존재하는 출력 경로는 보호한다. 재사용을 거부한 캡처가 오류 창에서 대기하는 문제를 수정했다. 같은 프로필로 재시도할 때 오류를 표준 오류에 남기고 종료 코드 1을 반환함을 확인했다.

### 이미지 배치

파일 → 가져오기 → 이미지를 레이어로…에서 캔버스보다 큰 그림을 고르면 [배치 창](../apps/parfait/src/image_import/placement.rs)이 열린다. 배율을 입력하거나 슬라이더를 움직이고 X·Y에 왼쪽 위 좌표를 입력한다. 미리보기에서 드래그하거나 원하는 중심을 클릭해도 된다. ‘가운데’는 위치를, ‘캔버스에 맞춤’은 크기와 위치를 복원한다. 그림 전체가 들어오는 범위로 제한하며 작은 이미지는 이전처럼 바로 가운데에 들어간다.

[라군 스킨과 호박 강조색 실행 화면](images/image-placement-2026-12-27.png)에서 2880×1840 이미지를 1024×768 캔버스에 맞췄다. 결과는 1024×654, 좌표는 (0, 57)이다. 체크무늬는 투명 여백을 표시한다. [작은 이미지 배치](#작은-이미지-배치)도 지원한다. [합성 미리보기](#합성-미리보기)를 추가했다. 실제 펜으로 연속 드래그, 확대·잘라내기는 후속 범위다.

[축소와 레이어 삽입](../crates/parfait-core/src/image_import.rs)은 부드럽게에서 알파 가중 영역 평균을, 픽셀 아트에서 최근접 색을 쓴다. 미리보기는 확정 결과의 픽셀 중심을 최대 512×320개 뽑는다. 큰 원본은 한 작업자만 공유해 읽고 오래된 배율·방식의 결과는 폐기한다. 현재는 같은 보기의 계산이 끝날 때까지 직전 그림을 유지하고 경계선을 먼저 움직인다. 취소 시 작업자가 원본을 놓은 뒤 예약을 반환한다. 메모리 예약 검사는 실제 최대 메모리 측정과 구별한다.

macOS에서 코어 5건, [앱 가져오기 검사](../apps/parfait/src/image_import/tests.rs) 17건을 통과했다. 양쪽 보간의 픽셀, 우하단 위치 제한과 투명 여백, 원본 변경, 취소와 한 번의 실행 취소·다시 실행, 다른 탭과 오래된 대상, 410×520 큰 글꼴, 메모리 한도, 캡처 전용 동작을 확인했다. 클릭과 키 입력 검사는 egui 모의 입력이다.

```sh
cargo test --locked --offline -j 1 -p parfait-core --lib -- image_import::tests --test-threads=1
cargo test --locked --offline -j 1 -p parfait --bin parfait -- image_import::tests --test-threads=1
```

별도 프로필에서 `--data-dir`과 `--screenshot-once`, `--preview-layer`에 각각 새 프로필 경로, 새 PNG 경로, 로컬 테스트 파일을 지정한다. macOS 테스트 앱은 문서 폴더 접근 권한이 필요 없도록 캐시의 기존 Parfait UI 캡처를 사용했다. 최초 캡처 후 배치 창이 남아 종료를 막는 문제를 수정했다. 수정 후에는 캡처 전용 미리보기만 자동으로 닫히고 세션의 정상 종료 값이 1이었다.

### 컬러 세트

창 → 컬러 세트 또는 컬러 휠의 시계 → 견본 관리에서 세트를 고른다. [상단 관리 줄](../apps/parfait/src/tools/recent_colors/swatches/manager.rs)에서 추가·복제·이름 변경·삭제를 할 수 있다. F2로 이름을 바꾸고 Enter로 확정한다. 삭제에는 확인이 필요하며 마지막 세트는 유지한다. Esc는 이름 입력이나 삭제 확인부터 닫고, 한 번 더 누르면 편집을 취소한다. 빈 세트에는 기본색 12개를 넣거나 현재 색과 최근 색 중에서 골라 추가할 수 있다.

저장 또는 Ctrl/Cmd+Enter로 세트와 선택만 저장한다. ‘색상 사용’은 저장하고 아래에 미리 표시된 색을 메인 또는 서브 칸에 적용한다. 컬러 휠의 시계 메뉴에서는 세트가 여러 개일 때 좌우 화살표로 바로 전환할 수 있다. 전환만으로 잉크나 최근 사용 기록은 바뀌지 않는다. 중간색·유사색과 색 혼합 팔레트도 선택한 세트 이름과 색을 표시한다.

[로컬 설정 버전 62](../apps/parfait/src/preferences.rs)에서 [최대 16세트, 세트당 24색](../apps/parfait/src/tools/recent_colors/sets.rs)을 지원한다. 기존 고정 견본은 순서대로 ‘기본’에 들어간다. 이름은 양쪽 공백을 정리하고 유니코드 NFC로 합친 뒤 40자까지 허용하며 대소문자만 다른 중복을 막는다. 앱 프로필에서 공유하고 문서·복구 형식은 유지한다. 저장에 실패하면 기존 세트와 잉크를 유지하고 초안에서 다시 시도할 수 있다.

[그래파이트·코랄 화면](images/named-color-sets-2026-12-27.png)은 macOS 별도 프로필에 예시 세트 세 개와 최근 색 다섯 개를 넣고 `--edit swatches`와 `--screenshot-once`로 확인했다. 2880×1840에서 24색을 두 줄로 표시했고 정상 종료 값이 1이었다. 410×520에서 글꼴 24와 40자 이름으로 검사했을 때 선택 목록이 뒤 버튼을 화면 밖으로 밀어내는 문제가 있어 목록 폭을 제한했다.

[세트 관리·조합 입력·이전 설정과 손상 보호](../apps/parfait/src/tools/recent_colors/tests/sets.rs), [최근 색·분리 창과 중간색](../apps/parfait/src/tools/recent_colors/tests.rs), [혼합 팔레트](../apps/parfait/src/tools/recent_colors/tests/mixing.rs)와 설정 캐시 등 관련 검사 21건이 통과했다. 단축키와 마우스, 한글 조합, 분리 창 입력은 egui 모의 검사다. 실제 OS 입력기와 별도 모니터에서의 펜 입력은 수동 확인이 남아 있다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- \
  tools::recent_colors:: preferences::tests::legacy_cache_upgrades \
  preferences::tests::cached_preferences_cover --test-threads=1
```

### 색과 작업 공간

**창 → 색상 견본**을 켜면 레이어 아래에 [견본 팔레트](../apps/parfait/src/tools/recent_colors/panel.rs)가 열린다. 제목줄을 끌어 옮기거나 우클릭해 별도 창으로 분리한다. 세트를 바꿔도 사용 중인 잉크는 그대로다. ＋는 현재 색을 끝에 추가하고 연필은 기존 ‘컬러 세트’ 편집 창을 연다. 중복색·투명색을 추가하거나 24색을 초과할 수 없다.

견본이나 최근 색을 클릭하면 현재 칸에 적용한다. 투명색을 쓰던 중에는 마지막 메인·서브 칸으로 돌아간다. Option 또는 Alt를 누르고 클릭하면 반대쪽 칸에만 적용한다. 색을 고르는 동작은 최근 사용 순서와 문서 편집 기록을 바꾸지 않는다.

[설정 버전 63](../apps/parfait/src/preferences.rs)은 현재 화면과 저장된 모든 워크스페이스의 끝에 숨긴 팔레트를 추가한다. 기존 창과 열 순서를 보존한다. [자두·민트 실행 화면](images/docked-swatches-2026-12-27.png)은 macOS 별도 프로필에 버전 62와 예시 세트를 넣고 `--edit swatch-panel`과 `--screenshot-once`로 촬영했다. 2880×1840에서 오른쪽 아래에 고정 견본 8열 3행과 최근 색 5개가 보인다. 정상 종료 값은 1이었다.

[팔레트 입력과 문서 탭](../apps/parfait/src/tools/recent_colors/tests/panel.rs), [배치 이전·전환·재시작](../apps/parfait/src/workspace/saved/tests.rs), 메뉴, 제목줄과 기존 세트 관련 검사 20건이 통과했다. 글꼴 24와 40자 이름으로 폭 180·230·340·600에서 6·8·12·24열로 바뀌는지 확인했다. 분리 창의 클릭과 단축 조합은 egui 모의 입력이다. 실제 다중 모니터에서 창을 옮기고 펜으로 선택하는 확인은 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  swatch_panel preferences::history_migration_tests workspace::saved::tests \
  workspace::header:: workspace::tests::header_context_menu_opens \
  palette_contents_fit_narrow static_menu_catalog localized_menu_commands_reuse \
  tools::recent_colors::tests::sets:: --test-threads=1
```

### 견본 파일 교환

**창 → 컬러 세트… → 가져오기…**에서 [GIMP Palette](https://developer.gimp.org/core/standards/gpl/) 파일을 고른다. 첫 세트가 선택되고 추가할 색과 세트 수가 표시된다. ‘저장’은 세트만 반영하고 ‘색상 사용’은 선택한 색도 적용한다. Esc나 ‘취소’로 전체 초안을 버릴 수 있다. ‘내보내기…’는 현재 선택한 세트의 초안을 즉시 파일로 저장하므로 창을 취소해도 내보낸 파일은 남는다.

[가져오기와 내보내기](../apps/parfait/src/tools/recent_colors/gpl.rs)는 UTF-8 텍스트 128 KiB까지 처리한다. RGB 순서를 유지하고 24색을 채우거나 같은 세트에 중복색이 나오면 다음 세트로 나눈다. 이름이 없으면 파일명을 쓰고 긴 이름은 40자로 줄이며 충돌 시 번호를 붙인다. 16세트 한도를 넘거나 잘못된 행이 있으면 전체 가져오기를 중단한다. 개별 색 이름과 열 수는 저장하지 않는다. 내보낼 때 색 이름은 16진 RGB로 기록한다. 확장자를 자동으로 붙인 경로의 기존 파일은 덮어쓰지 않는다.

[라군·앰버 실행 화면](images/swatch-exchange-2026-12-27.png)은 macOS 별도 프로필에서 `--edit swatches`와 `--screenshot-once`로 확인했다. 2880×1840에서 24색과 최근 색, 파일 버튼과 적용 버튼을 확인했다. 정상 종료 값은 1이었다. [임시 파일 왕복·취소·저장과 재시작](../apps/parfait/src/tools/recent_colors/tests/gpl.rs), 410×520 큰 글꼴 배치와 파일 선택 경계를 포함해 19건이 통과했다. 파일 선택기 응답은 모의 입력이며 실제 GIMP와의 교환은 별도 확인이 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  tools::recent_colors::tests::gpl:: tools::recent_colors::tests::sets:: \
  swatch_editor swatch_panel file_dialog::tests:: \
  failed_cancelled_and_changed_targets --test-threads=1
```

### Photoshop 견본

**창 → 컬러 세트…**의 ‘가져오기…’에서 Photoshop RGB 견본(.aco)과 GIMP Palette(.gpl)를 함께 고를 수 있다. ‘내보내기…’ 오른쪽에서 파일 형식을 선택한다. 창을 처음 열면 GPL이고 가져오기에 성공하면 그 파일의 형식으로 맞춘다. [공통 처리](../apps/parfait/src/tools/recent_colors/exchange.rs)는 기존 세트를 보호하고 128 KiB와 세트 수 제한, 순서와 중복색 분할 정책을 유지한다.

[Adobe 공개 사양의 Color Swatches 항목](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/)을 참고한 [ACO 처리](../apps/parfait/src/tools/recent_colors/aco.rs)는 버전 1, 버전 2, 두 버전이 이어진 파일을 읽는다. 양쪽의 16비트 RGB 값이 다르거나 UTF-16 이름이 손상됐거나 RGB 외의 색이 섞이면 전체 가져오기를 중단한다. 세트 이름은 파일명에서 가져온다. 개별 색 이름은 보존하지 않는다. 각 채널을 가장 가까운 8비트로 반올림하며, 내보낼 때 257을 곱해 두 버전을 함께 기록하고 버전 2에 16진 RGB 이름을 붙인다.

[그래파이트·바이올렛 실행 화면](images/swatch-formats-2026-12-27.png)은 macOS 별도 프로필에서 2880×1840으로 확인했다. 파일 형식 선택기가 기본 GPL로 표시되며 정상 종료 값은 1이었다. [독립적으로 구성한 ACO 바이트, 잘린 입력과 24색 왕복, 형식 전환](../apps/parfait/src/tools/recent_colors/tests/aco.rs)과 관련 검사 23건이 통과했다. 410×520에서 글꼴 24로 파일 버튼과 형식 선택 위치도 확인했다. 선택기와 버튼은 모의 입력이다. 실제 Photoshop과의 왕복, RGB 이외의 색 공간, 개별 이름 보존은 남아 있다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  tools::recent_colors::tests::aco:: tools::recent_colors::tests::gpl:: \
  tools::recent_colors::tests::sets:: swatch_editor swatch_panel \
  file_dialog::tests:: failed_cancelled_and_changed_targets --test-threads=1
```

### 색상 조절

**창 → 컬러 슬라이더 팔레트**에서 메인과 서브를 고르고 RGB·HSV·HSL의 색 띠를 드래그하거나 수치를 입력한다. 방향키는 1씩, Shift와 방향키는 10씩 조절하고 Home과 End는 양 끝으로 이동한다. HEX 버튼을 누르면 코드를 복사한다. 연필이나 기존 **창 → 컬러 슬라이더…**는 두 색을 비교하고 복원·취소할 수 있는 편집 창을 연다. 팔레트에서 색을 바꾸면 즉시 적용된다. 투명색에서 표시 방식만 바꾸면 투명색을 유지하고, 값을 바꾸면 마지막 메인·서브 칸으로 돌아간다.

[팔레트와 휠](../apps/parfait/src/color_settings/sliders/panel.rs)은 메인·서브별로 색상각을 공유한다. 검정에서 휠의 색상을 바꾸고 슬라이더로 채도와 명도를 올리거나 HSL에서 흰색을 거쳐도 조절하던 색이 유지된다. 무채색의 색상각 기억은 실행 중에만 유지한다. [설정 버전 64](../apps/parfait/src/preferences.rs)는 표시 방식과 배치를 저장한다. 이전 배치와 저장한 워크스페이스에서는 팔레트가 숨겨져 있다. 견본과 슬라이더 명령을 [명령 목록](../apps/parfait/src/shortcuts/commands.rs) 끝에 두어 기존 단축키 순환 순서를 복원했다.

[그래파이트·민트 실행 화면](images/docked-sliders-2026-12-27.png)은 macOS 별도 프로필에서 `--edit slider-panel`과 `--screenshot-once`로 확인했다. 2880×1840에서 오른쪽 HSV 숫자와 왼쪽 휠의 반올림한 표시가 일치하고 HEX는 #2892B1이었다. 정상 종료 값 1과 저장한 설정의 버전 64, HSV, 두 추가 팔레트를 확인했다.

[색상 전환·복사·그리는 동안 입력 차단](../apps/parfait/src/color_settings/sliders/tests/live.rs), [이전 배치와 분리 창 복원](../apps/parfait/src/workspace/saved/tests.rs), 메뉴, 단축키와 색상 편집 창 관련 검사 29건이 통과했다. 글꼴 24에서 폭 156·180·222·320·560의 조절기와 숫자 칸이 겹치지 않았다. 좁은 팔레트에서는 채널 행과 버튼 글꼴을 폭에 맞춰 줄인다. 창 사이의 포인터와 키 입력은 egui 모의 검사다. 실제 타블렛과 서로 다른 배율의 모니터에서 창을 옮기는 검증이 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  swatch_panel preferences::history_migration_tests workspace::saved::tests \
  workspace::header:: workspace::tests::header_context_menu_opens \
  palette_contents_fit_narrow static_menu_catalog localized_menu_commands_reuse \
  color_settings:: color_readout:: color_wheel_geometry hue_selection_survives \
  primary_commands_work_after_slider_focus defaults_cache_and_serialization_stay \
  --test-threads=1
```

### 커맨드 바

[커맨드 바 설정 화면](images/command-groups-2026-12-27.png)에서 두 번째 행부터 묶음 아이콘을 누르거나 명령 이름을 선택하고 Shift + Space를 누른다. 바로 위 명령과 연결된 행은 들여쓰기와 강조색으로 구분한다. 같은 버튼을 다시 누르면 그 위치에서 나눈다. 설정 목록에서 명령을 옮기면 같은 묶음에서 서로 이웃한 명령만 연결을 유지한다. 구분선은 Space로 바꾸며 묶음 안에서는 팝업에, 마지막 명령 뒤에서는 커맨드 바에 보인다.

[상단 버튼](../apps/parfait/src/settings/command_bar.rs)은 첫 명령 이름과 화살표를 표시한다. 단축키와 활성 도구 표시를 팝업에서 확인한다. 첫 명령이 비활성이어도 다른 명령을 선택할 수 있다. macOS에서는 ⌘, 다른 환경에서는 Ctrl을 누른 채 버튼을 끌어 묶음 전체를 이동한다. 등록 상한은 명령 16개다. 설정 버전 65에서 묶음을 저장하며 이전 설정은 빈 묶음 목록으로 읽는다.

macOS에서 [팝업·드래그·프리셋 삭제·저장 실패·기존 설정](../apps/parfait/src/settings/command_bar/tests.rs)과 [등록·분할·되돌리기·기본값·취소·재시작](../apps/parfait/src/settings/command_picker/tests.rs) 등 관련 검사 25건이 통과했다. 클릭·키 입력과 묶음 이동은 egui 모의 입력으로 확인했다. 별도 프로필에서 그래파이트·민트 설정 창과 상단 버튼을 2880×1840으로 캡처했다. 정상 종료 값은 1이다. 실제 펜으로 여러 줄에 걸쳐 묶음을 이동하는 동작은 수동 확인이 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  settings::command_bar:: settings::command_picker:: \
  corrupted_lists_controller_profiles --test-threads=1
```

### 작업 화면 미리 설정

창 → 워크스페이스 → 워크스페이스 관리 → [추천 배치](images/workspace-presets-2026-12-27.png)를 연다. 직접 저장한 배치가 없으면 이 탭부터 보인다. 처음 고를 때는 배치 그림과 설명을 확인하고 ‘전환’을 누른다. 두 번 누르거나 방향키로 고른 다음 Enter로 전환할 수도 있다. 취소하면 현재 배치를 유지한다. 내 배치에서 이름을 바꾸거나 목록을 편집했다면 저장 또는 취소한 다음 추천 배치를 연다.

| 배치 | 왼쪽 도구 아이콘 옆 | 오른쪽 |
|---|---|---|
| 선화 | 보조 도구, 도구 속성, 브러시 크기 | 내비게이터, 레이어 |
| 채색 | 보조 도구, 도구 속성, 컬러 휠 | 컬러 슬라이더, 색상 견본, 레이어 |
| 레이어 편집 | 내비게이터, 도구 속성 | 레이어, 작업 내역 |
| 넓은 캔버스 | 비움 | 보조 도구, 레이어 |

[추천 배치](../apps/parfait/src/workspace/saved/presets.rs)는 직접 등록할 수 있는 16개 공간을 쓰지 않는다. 전환하면 팔레트를 도크에 배치하고, 나중에 분리할 때 쓸 창 위치와 불투명도를 보존한다. 전환 직전으로 돌아가려면 같은 실행 중에 창 → 워크스페이스 → ‘직전 팔레트 배치로 전환’을 누른다. 재시작 뒤에도 원래 배치를 다시 쓰려면 바꾸기 전에 현재 배치를 등록해 둔다.

macOS에서 [추천 배치 선택과 취소, 단축키, 직접 등록한 배치와 독립 창 정보 보존, 직전 배치 복귀와 재시작](../apps/parfait/src/workspace/saved/tests.rs) 등 관련 검사 12건이 통과했다. 클릭과 키 입력은 egui 모의 입력이다. 전환 직후 다시 연 창에서 두 번 누르면 앞선 버튼까지 세 번으로 집계되던 경우도 처리했다. 자두 스킨과 민트 강조색을 사용한 별도 프로필에서 관리 창을 2880×1840으로 캡처했다. 정상 종료 값은 1이다. 다중 모니터에서 실제 분리 창 복귀는 확인이 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  workspace::saved:: named_workspace_submenu preference_changes_ \
  full_workspace_places_tabs --test-threads=1
```

### 팔레트 도크 고정

창 → 팔레트 도크 또는 [환경설정 → 인터페이스](images/dock-locks-2026-12-27.png)에서 세 가지 고정을 따로 켠다. ‘도크 폭 고정’은 양쪽 도크의 바깥 경계와 내부 열 너비를, ‘도크 높이 고정’은 같은 열의 팔레트 높이를 실수로 바꾸지 않게 한다. 창 크기에 맞춰 도크가 일시적으로 줄어들어도 고정한 폭을 기억한다.

‘팔레트 배치 고정’을 켜면 팔레트 제목과 도구 막대의 손잡이가 자물쇠로 바뀐다. 분리와 도킹을 막고 접기, 숨기기, 불투명도 설정은 유지한다. 이미 분리된 팔레트는 계속 옮길 수 있다. 직접 저장한 배치를 불러오거나 추천 배치로 바꾸는 명령은 사용 가능하다. 세 설정은 작업 공간 전체에 적용하며 단축키와 커맨드 바에도 등록할 수 있다. 설정 버전 66에서 저장하고 이전 설정에서는 모두 꺼진다.

macOS에서 [외부 경계와 내부 열, 행 조절, 도구 막대, 잠금 해제 후 이동](../apps/parfait/src/workspace/resize.rs), [큰 글꼴 검색·취소·저장과 복원](../apps/parfait/src/settings/preferences_ui/tests/compact.rs), 메뉴와 독립 팔레트 입력 등 27건이 통과했다. 넓은 창에서 마지막 불투명도 행이 가려지는 문제를 찾아 설정 창의 가용 높이와 행 간격을 조정했다. 입력 검사는 egui 모의 입력이다. 라군 스킨과 민트 강조색의 2880×1840 별도 프로필 캡처에서 정상 종료 값은 1이다. 물리 펜과 다중 모니터에서 독립 창을 끌어 잠긴 도크 위에 놓는 동작은 수동 확인이 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  dock_lock workspace::resize:: shared_header native_palette_drop batched_tool_rail \
  header_context_menu static_menu_catalog localized_menu_commands_reuse \
  preference_changes_ wide_preferences_fit compact_preferences palette_opacity:: \
  preference_results_show empty_workspace_keeps palette_opacity_native --test-threads=1
```

### 작은 이미지 배치

파일 → 가져오기 → ‘이미지 위치 지정하여 배치…’에서 [원본 크기로 배치](images/place-small-2026-12-27.png)할 수 있다. ‘이미지를 레이어로…’에서는 계속 작은 이미지를 가운데 바로 삽입한다. ‘이미지 배치’ 또는 ‘Place Embedded’로 새 명령을 검색할 수 있다. 삽입 결과는 일반 래스터 레이어다.

[배치 창](../apps/parfait/src/image_import/placement.rs)의 ‘정렬’에서 9개 위치 중 하나를 고른다. 방향키는 1픽셀, Shift와 방향키는 10픽셀씩 움직인다. 팝업이나 수치 입력 중에는 방향키로 그림을 옮기지 않는다. 확인하기 전에 취소할 수 있고 배치 후에는 한 번에 실행 취소할 수 있다. 원본 크기에서는 디코딩한 픽셀을 그대로 써서 완전히 투명한 픽셀의 RGB도 보존한다.

[별도 프로필 실행 화면](images/place-small-2026-12-27.png)은 저장소에 포함된 [eframe 예제 아이콘](../vendor/eframe/data/icon.png)을 캐시로 복사한 뒤 `--preview-layer`로 열었다. 1024×768 캔버스의 (256, 128)에 512×512 이미지가 100%로 표시됐다. 정상 종료 값은 1이다. macOS에서 테스트 앱이 문서 폴더의 파일 열기를 기다릴 수 있으므로 다음 캡처도 캐시에 복사한 입력을 사용한다.

[macOS 검사](../apps/parfait/src/image_import/tests.rs) 21건이 통과했다. 410×520 모의 화면에서 2×1 이미지를 오른쪽 위에 맞추고 왼쪽으로 한 칸, 아래로 열 칸 옮겼다. 8×8 캔버스 안에서 좌표가 (5, 7)로 제한되고 투명 픽셀, 원본 파일, 취소와 실행 취소가 보존되는지 확인했다. 같은 크기와 작은 그림도 캡처만으로는 삽입되지 않도록 검사했다. 실제 파일 선택기와 펜 입력은 별도 확인이 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  image_import::tests:: raster_commands_and_narrow_drop native_palette_drag_blocks \
  static_menu_catalog --test-threads=1
```

현재 배율 상한은 원본 크기와 캔버스에 들어가는 크기 중 작은 쪽이다. 확대는 축소 전용 샘플링과 분리하고, 잘라내기는 화면 밖으로 나간 부분의 처리와 취소 경로를 정한 뒤 추가한다.

### 합성 미리보기

파일 → 가져오기 → 이미지 위치 지정하여 배치…에서 ‘합성 결과’와 ‘이미지만’을 전환한다. 합성 결과는 배치를 확정했을 때의 그림이다. ‘이미지만’은 체크무늬 위에 원본의 투명한 부분을 보여 준다. 보기 전환으로 좌표, 배율과 축소 방식이 바뀌지 않는다. 옆에는 새 그림이 들어갈 폴더 또는 바로 아래에 놓일 레이어의 이름이 나온다.

[배치 창](../apps/parfait/src/image_import/placement/preview.rs)은 가져오기 시작 시점의 레이어를 기준으로 삼는다. [코어](../crates/parfait-core/src/image_import/preview.rs)는 캔버스에서 최대 512×320개의 픽셀 중심을 고르고 같은 좌표에서 레이어와 마스크를 읽는다. 이 작은 레이어 묶음은 배치 중 한 번만 만들고 새 그림을 넣을 때 실제 삽입과 같은 순서와 합성 함수를 사용한다. 64개 층의 RGBA와 마스크를 모두 합친 표본 버퍼의 이론상 상한은 50 MiB다. 실제 최대 메모리는 측정하지 않았다. 원본은 공유하고 한 번에 미리보기 한 건만 처리한다. 취소하거나 배치를 확정할 때 원본을 읽던 작업이 끝나야 320 MiB 예약을 해제하거나 다음 작업에 넘긴다.

macOS 15.7.5, Apple M1에서 릴리스 코어 검사 8건을 통과했다. 19×13 그림에 일반·통과 폴더, 클리핑, 진하기가 다른 마스크, 선택 레이어, 위쪽 스크린 레이어를 사용했다. 위치와 크기, 삽입 순서, 두 보간 방식, 미리보기 크기를 달리한 108가지 조합에서 실제 삽입 후 합성한 그림과 표본의 RGBA가 일치했다. 1600×1000 그림 6개 층에 1024×768 이미지를 743×557로 줄여 올린 별도 검사에서 512×320 표본 준비는 4.19 ms, 위치 변경 21회의 중앙값은 5.97 ms, 95백분위는 6.06 ms였다. CPU에서 표본을 합성하는 시간만 측정했다. 화면 전송, 프레임 시간과 펜 입력 지연은 포함하지 않았다.

```sh
cargo test --release --offline --locked -j 1 -p parfait-core --lib -- \
  image_import:: --include-ignored --test-threads=1 --nocapture
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  image_import::tests:: raster_commands_and_narrow_drop native_palette_drag_blocks \
  static_menu_catalog --test-threads=1
```

[앱 검사](../apps/parfait/src/image_import/tests.rs) 22건을 통과했다. 읽는 동안 레이어 선택이 바뀌어도 지정한 레이어 위, 마스크가 있는 곱하기 레이어 아래에 들어갔다. 410×520에서 두 보기와 방향키를 전환해 실제 전송된 텍스처를 삽입 결과와 비교했다. 취소, 실행 취소, 원본 보호, 오래된 결과 폐기, 재시작 후 복구도 포함한다. [별도 프로필의 실행 화면](images/placement-composite-2026-12-27.png)은 라군·호박 조합으로 2880×1840을 1440×920으로 줄였다. [이전 화면](images/place-small-2026-12-27.png)과 같은 아이콘 아래로 흰 용지가 보인다. 정상 종료 값은 1이다. 작은 표본 사이에 놓인 가는 선이나 1픽셀 그림은 축소 화면에서 보이지 않을 수 있다. ‘이미지만’으로 전환하면 원본 모양을 확인할 수 있다.

### 설정 안내

처음 실행하면 제목줄에 여유가 있을 때 ‘시작 안내’ 버튼이 나타난다. 바로 그리기를 시작해도 된다. 환경설정이나 복구 기록이 있으면 버튼을 자동으로 추가하지 않는다. 그림을 연 상태에서 왼쪽 위 로고 또는 도움말 → 시작 안내…로 다시 열 수 있다. Esc나 닫기로 돌아간다.

[시작 안내](../apps/parfait/src/settings/start.rs)의 다섯 경로는 기존 편집 창을 연다. 안내를 열거나 닫는 것만으로 배치나 도구 키가 바뀌지 않는다.

| 선택 | 열리는 화면 | 사용 방법 |
| --- | --- | --- |
| 작업 공간 고르기 | 워크스페이스 관리의 추천 배치 | 선화·채색·레이어 편집·넓은 캔버스를 비교하고 전환한다. |
| 익숙한 도구 키 선택하기 | 도구 단축키 묶음 | Parfait, CSP, Photoshop 중 하나를 골라 필요한 도구 키를 추가한다. 기존 키와 충돌을 살핀 뒤 단축키 설정에서 적용해야 저장된다. |
| 화면 꾸미기 | 환경설정의 인터페이스 | 스킨과 강조색을 미리 보고 확인하거나 취소한다. |
| 펜 필압 맞추기 | 장치 필압 설정 | 펜으로 그어 보고 반응을 조절한다. |
| 명령과 단축키 찾기 | F1 단축키 안내 | 한영 이름이나 현재 키를 검색하고 편집한다. |

[첫 실행과 도움말 메뉴](../apps/parfait/src/menus/tests.rs), [작은 창에서 다섯 경로와 글꼴 크기 24의 닫기·Esc](../apps/parfait/src/settings/preferences_ui/tests/compact.rs), 기존 키 충돌·추천 배치와 스킨 복원 등 macOS 검사 12건이 통과했다. 글자를 누르면 일부 행이 열리지 않던 문제를 발견해 각 행 전체를 한 버튼으로 만들었다. 입력은 egui로 모의했다. 설정과 복구 파일 형식은 바뀌지 않았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  start_guide application_mark every_menu_opens static_menu_catalog compact_shortcuts_preset \
  template_picker template_keyboard theme_skin_preview empty_workspace_keeps eight_korean_menus \
  --test-threads=1
```

[자두 스킨과 민트 강조색의 시작 안내](images/start-guide-2026-12-27.png)는 별도 프로필에서 `--start-guide --screenshot-once`를 사용해 2880×1840으로 캡처하고 절반 크기로 줄였다. 아이콘과 두 줄 설명, 화살표, 닫기가 한 화면에 나타났다. 정상 종료 값은 1이다. 첫 실행 제목줄 버튼은 모의 입력으로 확인했다.

### 강조색 직접 지정

환경설정 → 인터페이스 → 강조색에서 여섯 자리 HEX를 입력하거나 색상 칸을 눌러 직접 고른다. 맨 앞의 #은 생략해도 된다. ‘사용자 지정 강조색’, ‘Custom Accent’, ‘HEX’로 찾을 수 있다. 원래 값은 입력 칸에 유지한다. 어두운 색을 선택하면 아이콘과 글자에 쓸 밝은 색을 ‘표시’ 옆에 알려 준다. ‘변경 전으로’는 설정 창을 열 때의 값으로, ‘스킨 기본색’은 스킨에 따라 바뀌는 기본 강조색으로 돌아간다.

[명도 조절](../apps/parfait/src/theme/accent.rs)은 네 가지 어두운 스킨에서 같은 강조색을 쓰도록 8비트 색상 채널을 흰색 방향으로 조절한다. 선택 배경도 입력 색을 바탕으로 따로 계산한다. 설정 버전 67에는 사용자가 입력한 RGB를 보관한다. 문서와 복구 형식, 캔버스와 브러시 색은 바뀌지 않는다.

macOS에서 [강조색의 입력과 저장](../apps/parfait/src/settings/preferences_ui/tests/compact.rs), 대비 계산과 기존 설정 보호 등 관련 검사 14건이 통과했다. 210가지 입력색과 4개 스킨에서 선택 배경·패널·창에 대한 일반 글자와 표시 강조색의 계산상 명암비가 모두 4.5 이상이었다. 410×520, UI 글꼴 크기 24에서 한영 검색과 입력, 잘못된 HEX를 그대로 두고 다른 설정으로 이동한 뒤 저장 시도, 원래 값 복원, 취소, 저장 후 재시작과 스킨 기본색 복귀를 모의 입력으로 확인했다. 잘못된 값으로 확인을 누르면 저장을 보류하고 강조색 항목을 보여 준다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  theme::accent custom_accent accent_samples accent_missing theme_skin wide_preferences_fit \
  dock_locks_can preference_changes settings_apply_failure settings_drafts_cancel \
  legacy_cache_upgrades --test-threads=1
```

[별도 프로필 화면](images/custom-accent-2026-12-27.png)에서 그래파이트에 입력한 #7E4EE8과 화면용 #C3ADF4가 구분된다. 마지막 팔레트 행까지 스크롤 없이 보였다. 정상 종료 값은 1이다. 처음에는 팔레트가 8개인 예전 샘플에 현재 설정 버전만 붙여 앱이 로드를 거부했다. 버전 66에서 저장된 10개 팔레트 샘플을 기준으로 캡처를 다시 만들었다. 실제 OS에서 컬러 선택기와 한글 입력기를 동시에 쓰는 경우는 확인이 남았다.

### 스킨 파일

환경설정 → 인터페이스 → UI 스킨에서 가져오기와 내보내기를 선택한다. ‘스킨 파일’, ‘Import Skin’, ‘Export Skin’, ‘pskin’으로도 찾을 수 있다. 가져온 스킨과 강조색은 확인을 누르기 전까지 미리 본다. ‘가져오기 취소’는 직전의 입력값을 되살리고 ‘취소’는 설정 창의 변경 전체를 버린다. 내보내기는 미리 보는 상태를 즉시 파일로 남긴다. 파일 이름에 확장자가 없으면 .pskin을 붙이고 기존 파일은 교체하지 않는다.

[교환 형식 v1](../apps/parfait/src/settings/preferences_ui/exchange.rs)은 최대 4 KiB의 UTF-8 JSON이다. 예를 들면 `{"version":1,"skin":"lagoon","accent":{"custom":[17,25,98]}}`이다. 강조색은 화면용 명도 조정 전의 RGB 또는 저장된 색 이름을 쓴다. 글꼴, 단축키, 작업 공간, 문서, 브러시, 캔버스 색을 담지 않는다. 환경설정은 버전 67을 유지한다.

macOS에서 관련 검사 25건이 통과했다. 네 스킨과 각 9개 강조색 조합을 임시 파일로 왕복했다. 4096·4097바이트 경계, 알 수 없는 버전·키·스킨, 중복 키, 잘못된 RGB·확장자, 없는 파일과 덮어쓰기 거부를 확인했다. [410×520 글꼴 24 모의 입력](../apps/parfait/src/settings/preferences_ui/tests/compact.rs)으로 검색·가져오기·파일 선택 취소·실패 시 미리보기 유지·내보내기·되돌리기·설정 취소·저장 후 재시작을 확인했다. 실제 OS 파일 선택창과 타 플랫폼 왕복은 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  compact_preferences skin_file skin_exchange theme::accent file_dialog::tests:: \
  custom_accent accent_samples accent_missing theme_skin wide_preferences_fit dock_locks_can \
  preference_changes settings_apply_failure settings_drafts_cancel legacy_cache_upgrades --test-threads=1
```

[라군과 강조색 #F67950의 실행 화면](images/skin-file-2026-12-27.png)에서 가져오기·내보내기가 스킨 제목 옆에 보이고 맨 아래 팔레트까지 한 화면에 들어간다. 별도 프로필에서 2880×1840으로 캡처해 절반 크기로 줄였다. 정상 종료 값은 1이다.

### 목록 밀도

환경설정에서 ‘레이어 → 레이어 목록 크기’와 ‘도구 / 수식 키 → 보조 도구 목록 크기’를 따로 설정한다. 레이어 환경설정과 보조 도구의 ⋯ 메뉴에서도 접근할 수 있다. ‘Layer Thumbnail’, ‘브러시 목록’, ‘List Density’ 등으로 찾는다. 선택 직후 작업 화면에 반영되며 취소하면 이전 값이 돌아온다. [세 가지 크기](../apps/parfait/src/settings/density.rs)는 설정 버전 68에 저장하고 기존 프로필은 기본 높이를 유지한다.

| 목록 | 좁게 | 기본 | 크게 |
| --- | ---: | ---: | ---: |
| 레이어 행 | 34 | 42 | 56 |
| 레이어 썸네일 최대 한 변 | 28 | 36 | 50 |
| 브러시 | 32 | 40 | 56 |
| 그 밖의 보조 도구 | 32 | 42 | 56 |

단위는 UI 포인트다. 좁은 열에서는 마스크와 이름을 함께 표시할 수 있도록 썸네일을 줄인다. 브러시 한 칸의 최대 너비 240과 기존 미리보기 캐시를 유지한다. 도구 설정과 문서·복구 형식은 그대로다.

macOS에서 관련 검사 56건이 통과했다. [레이어 입력](../apps/parfait/src/layers/tests.rs)에서 세 크기별 마스크와 원본 전환, 이름 영역과 마스크 분리, 마스크가 있는 레이어 이동을 확인했다. [브러시 목록](../apps/parfait/src/brushes.rs)은 너비 190과 320에서 각각 한 열과 두 열을 확인했다. [설정 입력](../apps/parfait/src/settings/preferences_ui/tests/compact.rs)은 410×520, 글꼴 24에서 두 크기를 동시에 변경하고 취소·저장·재시작과 버전 67 기본값을 확인했다. 분리 팔레트를 다른 배율의 모니터로 옮길 때의 실제 펜 조작은 남았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  list_density layers::tests:: layers::search::tests::return_reveals compact_library_category \
  settings::preferences_ui::tests:: legacy_cache_upgrades --test-threads=1
```

[자두 스킨의 작업 화면](images/list-density-2026-12-27.png)에서 왼쪽은 좁게, 오른쪽은 크게 설정했다. 펜 세 종류의 이름과 궤적, 레이어의 선택 표시와 이름·잠금 상태를 확인했다. 별도 프로필에서 2880×1840으로 캡처해 절반 크기로 줄였다. 정상 종료 값은 1이다.

### 필압 보정

시작 안내의 필압 항목 또는 장치 필압 설정에서 ‘가볍게’, ‘표준’, ‘묵직하게’를 선택한다. 입력 50%일 때 출력은 각각 70%, 50%, 30%다. ‘변경 전과 비교’는 그려 둔 선에 원래 곡선을 적용해 보여 주며 ‘변경 전으로’는 곡선 자체를 복원한다. 그래프에서 점을 추가하고 화살표로 1%, Shift와 함께 10%씩 이동할 수 있다. 공통 곡선이 적용된 뒤 개별 브러시의 필압 설정을 거친다.

[시험 그리기](../apps/parfait/src/calibration.rs)는 필압이 있는 한 접점의 측정값만 자동 보정에 사용한다. 0과 누락된 필압, 마우스 입력은 제외한다. 양수 측정값이 20개 이상이어야 버튼을 활성화한다. [기존 보정 계산](../crates/parfait-core/src/pressure.rs)은 압력 변화가 충분할 때 95백분위수를 최대 출력 기준으로 삼는다. 미리보기와 측정값은 각각 4096개까지만 쌓인다. 확인 또는 Cmd/Ctrl+Enter로 저장하고 Esc로 취소한다. 저장 실패 시 이전 값을 유지하며 새 곡선으로 다시 시도할 수 있다.

[별도 프로필 라군 화면](images/pressure-preview-2026-12-27.png)은 macOS에서 ‘가볍게’에 해당하는 곡선을 넣고 `--calibrate-pressure --screenshot-once`로 캡처했다. 2880×1840 원본을 절반으로 줄였다. 정상 종료 값은 1이다. [모의 입력](../apps/parfait/src/calibration/preview_tests.rs)으로 410×520 글꼴 24에서 네 스킨의 본문 폭과 하단 버튼, 마우스와 두 접점 구분, 곡선 비교·제안·저장, 기존 설정 보호와 저장 실패 후 재시작을 확인했다. 관련 검사 18건이 통과했다. 실제 펜 드라이버의 필압 전달과 지연은 별도 확인이 필요하다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  calibration:: curve_editor:: start_guide_routes settings_apply_failure \
  settings_drafts_cancel pressure_spacing_exchange --test-threads=1
```

### 내 배치 미리보기

창 → 워크스페이스 → 등록과 관리의 ‘내 배치’에 [축소도](../apps/parfait/src/workspace/saved/preview.rs)를 추가했다. 도킹한 열·행, 접힌 팔레트와 위쪽 팔레트를 그린다. 정확한 모니터 좌표는 생략하고 분리 창을 최대 세 개까지 겹쳐 표시한다. 분리 창의 전체 개수와 팔레트 이름도 확인할 수 있다.

목록에서 위로·아래로 순서를 바꾸고 F2로 이름을 편집한다. 내 배치에서 Cmd/Ctrl+Enter는 현재 작업 화면을 유지하며 목록을 저장한다. 선택한 배치로 전환하려면 목록에서 Enter 또는 두 번 클릭한다. 추천 배치에서는 Cmd/Ctrl+Enter로 바로 전환한다. 등록 창에서는 같은 단축키로 등록한다. 삭제·교체를 확인하는 중에는 이 단축키로 진행하지 않는다.

macOS에서 관련 검사 13건이 통과했다. [모의 입력](../apps/parfait/src/workspace/saved/tests.rs)으로 410×520 글꼴 24에서 네 스킨별 등록·추천·내 배치의 본문 너비와 하단 버튼을 확인했다. 목록 재정렬 취소, 순서와 이름을 함께 저장한 뒤 재시작, 기존 전환·삭제·오류 복구도 확인했다. 첫 검사에서 Enter를 떼지 않아 두 번째 누름이 키 반복으로 처리됐다. 누름과 뗌을 모두 보내도록 검사 입력을 바로잡았다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  workspace::saved:: start_guide_routes settings_apply_failure --test-threads=1
```

[그래파이트 화면](images/personal-layouts-2026-12-27.png)은 별도 프로필에 세 배치를 만들어 관리 창을 열었다. 선택한 구성의 열과 팔레트 수, 순서 변경과 저장·전환·취소를 확인했다. 2880×1840 원본을 절반으로 줄였고 정상 종료 값은 1이다. 실제 다중 모니터의 창 좌표 복원은 별도 검증이 필요하다.

### 단축키 검토

단축키 설정의 ‘키 지정 전체’에서 ‘저장 전 변경’을 고르면 현재 편집 중인 차이만 모아 본다. ‘기본값과 다름’은 이미 저장해 둔 사용자 지정도 포함한다. 다른 키로 바꾸거나 키를 제거한 행에 강조선을 표시한다. 명령에 마우스를 올리면 현재·저장됨·기본값을 비교할 수 있다. 결과가 없으면 검색과 필터만 초기화할 수 있다. 취소는 환경설정과 마찬가지로 오른쪽 끝에 있다.

[필터](../apps/parfait/src/shortcuts/editor/search.rs)는 미리 계산해 둔 키 표시 문자열을 비교한다. [작은 창 입력 검사](../apps/parfait/src/shortcuts/editor/tests/compact.rs)에서 네 스킨, 410×520 글꼴 24의 버튼 배치를 확인했다. 기존 F8을 F9로 바꾼 뒤 기본값 복귀·되돌리기·취소로 필터와 저장값을 대조했다. macOS에서 충돌, 브러시 키, 도구 키, IME와 단축키 저장 실패를 포함한 19건이 통과했다. 실제 Windows·Linux 키 배열은 추가 확인이 필요하다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- \
  shortcuts::editor:: shortcuts::search:: start_guide_routes --test-threads=1
```

[클래식과 사용자 강조색 실행 화면](images/shortcut-review-2026-12-27.png)은 별도 프로필로 `--edit shortcuts --screenshot-once`를 사용했다. 기본 목록과 키 지정 필터, 편집 버튼, 취소 위치를 확인했다. 2880×1840 원본을 절반으로 줄였고 정상 종료 값은 1이다. 필터 전환은 모의 입력으로 확인했다.

### 브러시 찾기

[보조 도구 돋보기](../apps/parfait/src/brushes/finder.rs)에서 현재 브러시는 왼쪽 표시선으로, 이동 중인 후보는 배경색과 순번으로 구별한다. ↑ ↓로 목록 끝까지 이동할 때 후보가 보이도록 스크롤한다. 검색어 변경·×·즐겨찾기 전환 시 첫 후보로 돌아간다. Enter로 선택하고 Esc로 취소한다. [입력 처리](../apps/parfait/src/settings/search.rs)를 환경 설정과 공유해 한글 조합 중 방향키와 확정 키로 도구가 바뀌지 않게 했다.

- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- finder_ compact_library_category manage_menu_keeps compact_preferences preference_ime spring_ --test-threads=1` 13개 통과. 210 pt 팔레트와 24 pt 글꼴, 결과 없음, 스크롤, 조합·확정 동시 Enter, 선택 전후 문서와 잉크 보존을 합성 이벤트로 확인했다. 실제 한글 입력기별 조합 순서는 별도 확인이 필요하다.
- [별도 프로필 화면](images/brush-finder-2026-12-27.png)에서 `--brush-finder --screenshot-once`로 라군 스킨의 입력 포커스, 단축키 안내와 분류 배치를 확인했다. 정상 종료 표시 1.

### 브러시 시험 그리기

[보조 도구 상세](../apps/parfait/src/brush_details.rs)의 **시험 그리기**를 누르면 견본 자리에 [별도 시험 영역](../apps/parfait/src/brush_details/scratch.rs)이 열린다. 현재 잉크와 투명색, 필압 보정, 브러시 설정을 다음 획에 반영한다. 예제 색 띠를 섞거나 지울 수 있고 비우기로 초기화한다. 견본으로 전환하거나 창을 닫으면 시험 그림과 텍스처를 버린다. 설정 변경은 기존처럼 즉시 적용된다.

- 400×76 px의 임시 래스터에 코어의 Stroke를 사용한다. 마우스 필압은 100%다. 최대 지름은 48 px, 흐리기는 지름 24 px와 반경 3 px이다. 한 접점만 받고 영역을 벗어나면 획을 마친다. 한 프레임에 시작 4회, 이동 거리 합계 최대 512 px와 입력 수 제한을 둬 지연 시 일부 이동이 생략될 수 있다. 그림이 바뀔 때만 같은 텍스처를 갱신한다. 활성 문서의 선택, 마스크, 레이어 합성은 시험 영역에 적용하지 않는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- brush_details:: calibration::preview_tests --test-threads=1` 17개 통과. 합성 접점의 50% 입력을 80%로 보정한 픽셀과 코어 결과를 대조했다. 두 번째 접점 무시, 투명색 지우기, 예제 복원, 비우기, 마우스 클릭, 포커스 이탈, 닫기와 문서·기록·브러시 보존을 검사했다. 장치별 필압과 실제 펜 지연은 별도 검증 대상이다.
- [라군 스킨 실행 화면](images/brush-pad-2026-12-27.png)은 별도 프로필에서 `--brush-test --screenshot-once`로 확인했다. 정상 종료 표시 1.

### 단축키 파일 교환

단축키 설정 → **파일…**에서 [초안 내보내기 및 가져오기](../apps/parfait/src/shortcuts/editor/exchange.rs)를 연다. 현재 초안과 파일의 차이, 해제되는 지정, 전체 명령을 살펴보고 초안을 교체한다. 돌아가기와 Esc는 초안을 유지한다. 교체 후에도 한 번 되돌리거나 취소할 수 있다. ‘적용 후 닫기’에서 저장한다.

- [형식과 검증](../apps/parfait/src/shortcuts/keymap/exchange.rs)은 .pkeys v1, UTF-8 JSON, 512 KiB 이하다. 브러시는 NFC로 정규화한 이름 하나로 연결한다. 누락·중복, 예약 키, 잘못된 명령, 충돌, 미지원 버전은 전체 가져오기를 거부한다. 브러시 데이터와 경로는 포함하지 않는다. [파일 처리](../apps/parfait/src/settings_file.rs)는 스킨 파일과 공유한다. 기존 파일은 덮어쓰지 않는다.
- 기본 조합 키는 Mac의 Command와 Windows·Linux의 Ctrl 사이에서 바뀐다. Ctrl+Tab은 유지한다. 별도 Mac Control 조합이 다른 플랫폼에서 구별되지 않으면 가져오지 않는다. 다른 기기에서 같은 이름의 브러시가 동일한 설정인지는 검증하지 않는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- shortcuts::editor:: shortcuts::keymap:: skin_file_ skin_exchange_ --test-threads=1` 30건 통과. 410×520, 글꼴 24, 모의 파일 선택과 취소, 브러시 재정렬, 초안 내보내기·되돌리기·저장·재시작, 크기 제한과 잘못된 파일을 확인했다. 기기 차이는 변환 로직 검사이며 실제 Windows·Linux 왕복은 남았다.
- [그래파이트 화면](images/shortcut-file-2026-12-27.png)은 별도 프로필에서 `--shortcut-files --screenshot-once`로 열었다. 기본 지정 목록과 버튼 위치를 확인했다. 정상 종료 표시 1.

### 작업 공간 파일

워크스페이스 관리 → **파일…**에서 현재 화면이나 내 배치에서 선택한 하나를 [내보내고 가져온다](../apps/parfait/src/workspace/saved/exchange.rs). 가져온 화면의 축소도와 분리 팔레트 수를 확인한 뒤 ‘내 배치에 추가’를 누른다. 같은 이름에는 번호를 붙인다. 저장은 개인 목록만 바꾸고 전환은 배치도 적용한다. 파일 창에서 Esc로 돌아가거나 관리 창에서 추가를 취소할 수 있다. 16개 한도에 도달하면 내보내기는 유지한다.

- .playout v1은 최대 32 KiB의 UTF-8 JSON 파일이다. 독립 창의 데스크톱 좌표와 임시 드래그 상태는 담지 않는다. 독립 창은 앱 안의 분리 팔레트로 바꾸고 가져올 때 크기와 위치를 화면에 맞춘다. 기존 로컬 배치의 독립 창 복원은 유지한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- workspace::saved:: workspace::restore:: --test-threads=1` 14건 통과. 모의 파일 대화상자와 복귀 직후 입력 보호를 반영해 취소, 추가, 저장 전후 목록과 작업 화면, 그림 보존과 재시작을 검사했다. 잘못된 팔레트·위치·불투명도·이름·버전·크기, 기존 파일 보호와 작은 화면으로 옮길 때 좌표 보정도 확인했다. 실제 다중 모니터 왕복은 남았다.
- [자두 스킨 화면](images/layout-file-2026-12-27.png)은 별도 프로필에서 `--workspace-files --screenshot-once`로 열었다. 첫 캡처에서 중복된 현재 화면 표시를 발견해 하나로 줄이고 창 위치를 조정했다. 재빌드와 재촬영에서 수정 결과와 정상 종료 표시 1을 확인했다.

### 그리드와 눈금자

표시 → 그리드는 픽셀 격자와 독립적이다. **그리드 / 눈금자 설정…**에서 눈금자, 9개 기준점, 간격(2~2048 px), 분할 수(1~16), 선 색과 불투명도를 미리 보고 확인 또는 취소한다. [격자 그리기](../apps/parfait/src/display/grid.rs)는 현재 보이는 문서 영역만 계산한다. 축소하면 작은 칸부터 생략하며 합성본과 내보내기에는 선을 굽지 않는다. 표시 설정에서는 바로 적용한다.

- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- display:: canvas::tests::flipped_views display_settings_roundtrip compact_preferences_ grid_ preference_results_show view_commands_and_display static_menu_catalog localized_menu_commands shortcuts::tests::view_shortcuts --test-threads=1` 18건 통과. 회전·반전·이동·배율, 선 개수 제한, 설정 저장·취소, 410×520 pt 큰 글씨 등은 모의 입력으로 확인했다.
- [별도 프로필 화면](images/drawing-grid-2026-12-27.png)은 `--edit grid --screenshot-once`로 열었다. 중앙 기준점과 100 px 4분할, 대화창 옆 실제 캔버스에 보이는 선과 정상 종료 표시 1을 확인했다. 실제 펜과 다른 운영체제는 미검증이다.

### 스냅

표시 → 스냅 → **그리드에 스냅** 또는 [그리드 설정](images/grid-snap-2026-12-27.png)에서 켠다. 직선·사각형·타원 도형과 사각형·타원·꺾은선 선택이 화면에서 9 pt 이내에 있는 교차점에 붙는다. 후보 지점에 밝고 어두운 이중 테두리를 그리고, Cmd 또는 Ctrl을 누르면 일시 해제한다. Shift 각도·비율 제한이 우선한다. 스냅을 켜면 그리드도 표시하고 그리드를 숨기면 스냅도 꺼진다.

- [간격 계산](../apps/parfait/src/display/grid.rs)은 표시와 입력에서 공유한다. 큰 문서의 일부분만 확대했을 때 작은 칸이 불필요하게 생략되지 않도록 화면 범위를 반영했다. 자유 그리기·올가미·선택 펜에는 적용하지 않는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- display:: canvas::polyline_tests view_commands_and_display grid_draft static_menu_catalog compact_preferences_all_categories status_notice display_settings_roundtrip canvas_picker_and_temporary_alt_sample selection_brush_canvas_modes --test-threads=1` 17건 통과. [회전·반전한 캔버스 입력](../apps/parfait/src/canvas/polyline_tests.rs)으로 꺾은선 꼭짓점, Ctrl 해제, 사각 선택의 시작·이동·버튼을 놓는 위치와 최종 마스크를 비교했다. 설정 취소·저장·재시작과 임시 스포이트 회귀도 검사했다.
- 별도 프로필에서 `--edit grid --screenshot-once`로 스냅 체크와 macOS 안내 문구, 정상 종료 표시 1을 확인했다. 실제 펜의 조작감, 다른 운영체제와 특수 자·오브젝트 스냅은 후속 범위다.

### 선택 경계 표시

표시 → **선택 범위 경계선**을 끄면 현재 탭에서만 움직이는 점선을 숨긴다. 선택 자체와 선택 런처·마스크 표시는 유지한다. 하단 ‘선택 중 · 경계선 표시’를 누르면 다시 보인다. 단축키 설정과 명령 검색에서 ‘선택 윤곽’, ‘점선 숨기기’, ‘marching ants’로도 찾을 수 있다. 보기 상태는 작품에 저장하지 않는다.

- [경계 그리기](../apps/parfait/src/pixel_selection/boundary.rs)는 숨긴 동안 윤곽선 계산과 애니메이션 갱신을 건너뛴다. 표시를 재개하면 그동안 바뀐 선택 마스크를 반영한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- pixel_selection::boundary:: status_notice:: view_commands_and_display static_menu_catalog selection_overlay_faint --test-threads=1` 14건 통과. 별도 릴리스 부하 측정 1건은 제외했다. [모의 탭 전환과 하단 버튼 클릭](../apps/parfait/src/status_notice/tests.rs)에서 선택·문서·실행 취소 기록, 기존 알림과 캔버스 위치를 확인했다.
- [별도 프로필 실행 화면](images/selection-edges-2026-12-27.png)은 `--edit hidden-edges --screenshot-once`로 새 캔버스를 전체 선택한 상태다. 선택 런처와 하단 표시, 정상 종료 표시 1을 확인했다. 실제 펜과 다른 운영체제는 미검증이다.

### 브러시 관리

보조 도구의 브러시를 우클릭해 **브러시 이름 변경…**을 연다. 관리 메뉴에서도 현재 브러시를 고칠 수 있다. ‘프리셋 저장’은 현재 설정을 저장하고, ‘다른 이름으로 저장…’은 지금 조정한 값으로 새 브러시를 만든다. 이름 변경은 저장하지 않은 조정값과 저장된 프리셋을 분리해 유지한다. 내보낸 파일은 바뀌지 않는다.

- [이름 편집 창](../apps/parfait/src/brushes/naming.rs)은 획과 분류, 기존 이름을 보여 준다. 새 이름은 32자 이내로 입력한다. 같은 이름과 기본 한영 표시 이름, 공백과 대소문자만 다른 중복을 검사한다. 별도 초안을 쓰며 입력 중 Esc로 돌아간다. 키와 메뉴는 기존 자리에서 표시 이름만 갱신하고 분류와 최근 사용 도구는 새 이름을 기억한다. 저장 실패 시 원래 상태와 입력한 초안을 보존한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- brushes::naming:: manage_menu_keeps finder_ brush_editor_search guide_quick_registers_brush bar_button_selects_exact_preset tool_switch_restores favorites_filters compact_library_category --test-threads=1` 12건 통과. [재시작·저장 실패 검사](../apps/parfait/src/brushes/naming/tests.rs)에서 즐겨찾기, 이동 분류, 키와 커맨드 바 묶음, 퀵 메뉴, 원본·사본과 64개 한도를 검증했다. 410×520 pt, 글꼴 24 pt에서 한글 조합과 동시 Enter, 취소를 모의 입력했다. 실제 OS 입력기별 동작은 남았다.
- [자두 스킨 실행 화면](images/brush-rename-2026-12-27.png)은 별도 프로필에서 `--brush-rename --screenshot-once`로 확인했다. 견본과 입력란 전체 선택, 기존 이름일 때 비활성인 확인 버튼과 정상 종료 표시 1을 확인했다.

### 커맨드 바 표시

창 → **커맨드 바**에서 표시를 전환한다. 바의 빈 곳을 우클릭해 숨기거나, 로고 → 커맨드 바 설정과 환경설정 → 커맨드에서 ‘커맨드 바 표시’를 선택한다. 창 메뉴의 전환은 즉시 저장하고 설정 창의 변경은 확인을 거친다. 설정 버전 71에서 이전 프로필의 바는 그대로 보인다.

- [바를 숨길 때](../apps/parfait/src/settings/command_bar.rs) 도구와 단축키, 명령 순서·묶음·구분선을 유지한다. 그리기, 캔버스 조작과 바 재배치 도중 직접 전환을 막는다. 수동 확대에서 뷰 중앙의 문서 좌표, 각도와 배율을 유지하고 자동 피팅에서는 사용 가능한 영역에 다시 맞춘다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- settings::command_bar:: settings::command_picker:: command_bar_settings_stays static_menu_catalog compact_preferences_all_categories view_commands_and_display brushes::naming:: --test-threads=1` 33건 중 32건이 처음 통과했다. 새 모의 화면 검사에서 텍스처 변경 내역을 비우지 않은 문제를 고친 뒤 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- command_bar_visibility localized_menu_commands --test-threads=1` 3건 통과. [버전 70 복원과 드래그](../apps/parfait/src/settings/command_bar/tests.rs), [설정 초안 취소·확인·재시작](../apps/parfait/src/settings/command_picker/tests.rs), 빈 바 설정과 메뉴를 검사했다.
- [커맨드 바를 숨긴 실행 화면](images/command-bar-hidden-2026-12-27.png)은 별도 프로필에서 `--edit command-bar --screenshot-once`로 확인했다. 표시 체크박스, 그대로 남은 여섯 명령과 구분선, 문서 탭 위치와 정상 종료 표시 1을 확인했다.

### 회전 프리셋

표시 → 회전 / 반전, 내비게이터의 ⋯ 메뉴에서 **보기 각도 90°·180°·270°**를 고른다. 하단 바와 내비게이터의 회전 초기화 버튼은 클릭하면 0°로 돌아가고 우클릭하면 각도를 바로 고르는 메뉴가 열린다. 현재 각도에 강조색을 표시한다. 270°는 수치 입력란에서 −90°로 보인다.

- [회전 처리](../apps/parfait/src/display.rs)는 탭마다 각도를 지정한다. 같은 항목을 두 번 눌러도 각도는 유지된다. 왼쪽·오른쪽으로 회전 명령은 기존 설정 간격만큼 움직인다. 편집 메뉴의 캔버스 회전과 달리 보기 프리셋은 문서와 실행 취소 기록을 변경하지 않는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- view_presets view_commands_and_display display::tests::menu_actions static_menu_catalog localized_menu_commands navigator::tests:: command_bar_visibility --test-threads=1` 16건 통과. [두 곳의 우클릭 및 각도 선택](../apps/parfait/src/navigator/tests.rs)을 모의 입력했다. 좌우 반전과 임의 각도에서 시작해 탭 복귀·중심 좌표·배율·기록 보존과 [캔버스 텍스처 재업로드 여부](../apps/parfait/src/canvas.rs)를 확인했다.
- 별도 프로필에서 `--edit view-90 --screenshot-once`로 처음 확인할 때 두 눈금자가 비어 있었다. 문서 축 중 화면 축과 더 가까운 쪽을 선택하도록 고치고 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- quarter_turn_rulers rulers::tests:: pan_moves_painted_ruler navigator::tests::view_presets --test-threads=1` 7건 통과. [수정 후 화면](images/view-rotation-2026-12-27.png)에서 위 눈금자는 오른쪽으로 갈수록 문서 Y가 감소하고 왼쪽 눈금자는 아래로 갈수록 문서 X가 증가한다. 두 조작 바의 90°와 정상 종료 표시 1을 확인했다.

### 안내선

- 표시 → 스냅과 환경 설정 → 그리드 / 눈금자에서 캔버스 가장자리, 중심선, 스냅 중 안내선을 각각 바꾼다. 캔버스 스냅은 기본 꺼짐이고 그리드를 꺼도 유지된다. 설정 버전 72. 직선·사각형·타원과 사각형·타원·꺾은선 선택에만 적용한다.
- [좌표 계산과 표시](../apps/parfait/src/display/grid/snap.rs)는 화면 9pt 이내에서 그리드 교차점과 캔버스 후보 중 가까운 곳을 고르고 동률이면 캔버스를 우선한다. 모서리가 범위 밖이면 더 가까운 축만 맞춘다. Cmd/Ctrl로 일시 해제한다. 안내선을 꺼도 스냅은 그대로다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- display:: canvas::polyline_tests view_commands_and_display grid_draft static_menu_catalog compact_preferences_all_categories status_notice display_settings_roundtrip canvas_picker_and_temporary_alt_sample selection_brush_canvas_modes --test-threads=1` 20건 통과. 모서리 처리 보완 뒤 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- display::grid::snap canvas_guides_work --test-threads=1` 3건 재통과. 회전·반전 상태 직선과 꺾은선 선택 드래그, 410×520pt 24pt 글꼴 설정창은 합성 입력으로 확인했다. 별도 프로필에서 빌드 후 `--edit grid --screenshot-once`로 [설정 화면](images/canvas-guides-2026-12-27.png) 및 정상 종료 표시 1 확인. 실제 펜·다중 화면은 남았다.

### 도움말과 앱 정보

- 로고와 도움말 → Parfait 정보에서 같은 [정보 창](../apps/parfait/src/settings/about.rs)을 연다. 열린 그림이 없어도 앱 정보와 오픈소스 라이선스를 확인할 수 있다. 시작 안내는 작업 환경을 고르는 별도 경로로 유지했다. 명령 검색에서 버전 정보, 시스템 정보, 문제 보고, version, bug report를 지원한다.
- 복사할 내용은 앱 버전, OS와 CPU 아키텍처, 설정 형식, 스킨, UI 글자 크기다. 기본 정보 복사를 눌러야 클립보드 쓰기를 요청한다. 클립보드 쓰기를 끄면 버튼도 비활성화한다. 로컬 설정 경로는 따로 펼치며 복사 내용에서 제외하고 창을 다시 열면 접힌다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- about_ start_guide_ static_menu_catalog every_menu_opens empty_workspace_keeps localized_menu_commands application_mark_opens compact_preferences_all_categories --test-threads=1` 10건 통과. 빈 작업 화면, 두 메뉴 진입, 410×520pt에서 글자 24pt, Esc, 경로 펼치기, 클립보드 허용·차단 시 egui 출력과 원본 보존을 확인했다. 실제 OS 클립보드에는 쓰지 않았다. 별도 프로필에서 `--edit about --screenshot-once`로 [자두 스킨 화면](images/about-2026-12-27.png)과 정상 종료 표시 1을 확인했다.

### 화면 명도

- 환경설정 → 인터페이스 → UI 스킨 → 패널 밝기에서 어둡게·기본·밝게를 고른다. 그래파이트·라군·자두의 미리보기와 실제 도구, 제목줄, 팔레트, 대화상자에 반영된다. 클래식은 원색을 유지하고 다른 스킨으로 돌아가면 이전 밝기를 쓴다. ‘변경 전으로’와 ‘기본값으로’는 스킨과 밝기를 함께 되돌리며 강조색은 별도로 유지한다. ‘패널 밝기’, ‘화면 명도’, ‘UI brightness’로 검색할 수 있다.
- [설정](../apps/parfait/src/settings.rs) 버전 73은 이전 설정에 기본 밝기를 쓴다. [스킨 파일](../apps/parfait/src/settings/preferences_ui/exchange.rs)은 기본 밝기일 때 이전 앱도 읽을 수 있는 v1을 유지한다. 다른 밝기는 v2에 `brightness`를 추가한다. 예를 들어 `{"version":2,"skin":"plum","accent":"auto","brightness":"dim"}`이다. v1에 밝기가 섞이거나 v2에서 누락되면 거절한다. 4 KiB 제한과 덮어쓰기 방지는 그대로다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- brightness_ compact_preferences skin_file skin_exchange theme::accent custom_accent accent_samples accent_missing theme_skin wide_preferences_fit dock_locks_can preference_changes settings_apply_failure settings_drafts_cancel legacy_cache_upgrades --test-threads=1` 24건 통과. [대비 검사](../apps/parfait/src/theme/accent.rs)에서 현대 스킨 3종 × 밝기 3단계 × 강조색 11종의 일반 글자와 강조색이 패널·창·선택 배경에서 명암비 4.5 이상이고 클래식은 모든 밝기에서 같은 값이었다. 410×520pt에 글꼴 24pt 모의 입력으로 미리보기·취소, 문서·잉크·캔버스 보존, 파일 가져오기 취소와 재실행을 확인했다. 설정 저장 실패 후 재시도도 통과했다.
- 별도 프로필로 `--edit preferences --screenshot-once`를 실행해 [밝은 그래파이트와 민트 강조색](images/skin-brightness-2026-12-27.png)에서 전체 불투명도 행이 보이고 정상 종료 표시가 1임을 확인했다. 흰 바탕의 라이트 테마와 타 플랫폼 실기 확인은 남았다.

### 퀵 액세스

- 창 → 퀵 액세스에서 [팔레트](../apps/parfait/src/settings/quick_access.rs)를 켠다. 기존 퀵 메뉴와 최대 16개의 명령·브러시 및 순서를 공유한다. 위쪽 ‘퀵 메뉴 설정…’에서 편집한다. 버튼은 폭과 글꼴에 따라 1~4열로 배치하고 현재 명령은 강조선으로 구별한다. 단축키를 담을 여백이 없으면 이름을 우선하고, 전체 설명과 실행 불가 사유는 툴팁에서 표시한다.
- 독립 창과 도킹 상태 모두 [주 창의 대기열](../apps/parfait/src/shortcuts/palette.rs)에서 원래 문서와 명령의 유효성을 다시 확인한다. 문서 전환 후 뒤늦게 온 편집은 폐기한다. 설정 버전 74는 기존 배치와 저장해 둔 배치 각각에 숨겨진 퀵 액세스를 추가한다. [배치 파일](../apps/parfait/src/workspace/saved/exchange.rs)은 v2로 내보내며 v1을 열 때 이전 10개 팔레트를 보존한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- quick_access quick_menu palette_shortcuts localized_menu_commands static_menu_catalog history_migration_tests swatch_panel_upgrades live_panel_migrates workspace_file_preview layout_files_drop palette_contents_fit_narrow palette_symbols header_context_menu_opens wide_preferences_fit compact_preferences_all_categories palette_opacity --test-threads=1` 30건 통과. 모의 입력으로 창 메뉴 전환, 180pt·540pt 열 배치, 빈 목록 편집, 주 창과 분리 창의 브러시·잉크 유지, 새 레이어·실행 취소, 탭 전환, 숨김, 배치와 불투명도 설정을 확인했다. 별도 프로필에서 `--edit quick-access --screenshot-once`로 [어두운 라군의 퀵 액세스](images/quick-access-2026-12-27.png)와 정상 종료 표시 1을 확인했다. 서로 다른 배율의 물리 모니터 간 창 이동 검증은 남았다.

### 정렬과 분포

- 창 → 정렬 / 분포에서 [팔레트](../apps/parfait/src/alignment/panel.rs)를 켠다. 선택한 레이어 수와 자동·캔버스·대상·선택·가이드 기준을 보고, 가로·세로 가장자리와 중앙 정렬, 분포, 등간격 배치를 실행한다. 글자 윤곽과 벡터 중심선 옵션은 편집 메뉴와 공유한다.
- 대기 중에는 선택 수, 잠금 및 선택 범위 유무 등만 검사한다. 빈 레이어를 거르는 실제 픽셀 경계 검사는 명령 실행 시 진행하며 조건에 맞지 않으면 이유를 알린다. 분리한 창의 명령도 원래 문서가 활성 상태일 때만 실행한다.
- 환경 설정 v75는 새 팔레트를 숨김으로 추가한다. 넓은 인터페이스 설정에서는 불투명도 목록을 두 열로 배치한다. 배치 파일은 v3로 저장하고 v1·v2에서 이전 위치를 보존한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- alignment:: alignment_references bounds_options_toggle quick_access palette_shortcuts localized_menu_commands static_menu_catalog history_migration_tests swatch_panel_upgrades live_panel_migrates workspace_file_preview layout_files_drop palette_contents_fit_narrow palette_symbols header_context_menu_opens wide_preferences_fit compact_preferences_all_categories palette_opacity --test-threads=1` 27건 통과. 모의 입력으로 도킹·분리 창, 정렬·등간격 이동 결과와 실행 취소, 문서 전환, 기준과 잠금, 대기 중 경계 캐시 미생성, 180~360pt 폭, 이전 배치와 설정을 확인했다. 별도 프로필에서 `--edit align-panel --screenshot-once`로 [플럼 스킨의 정렬 팔레트](images/align-panel-2026-12-27.png)와 정상 종료 표시 1을 확인했다. 물리 모니터 사이 이동과 다른 OS 확인은 남았다.

### 작업 정보

- 창 → 작업 정보에서 [팔레트](../apps/parfait/src/work_info.rs)를 연다. 좌측 상단 (0, 0) 기준 포인터 좌표, 활성 레이어의 원본 RGB·알파, 캔버스 크기, 확대율, 회전·반전, 선택 사각형의 크기와 시작점을 표시한다. 픽셀은 레이어 마스크·불투명도·다른 레이어와의 합성 전 값이다. 폴더나 캔버스 밖처럼 읽을 수 없는 위치에는 ‘—’를 쓴다.
- 캔버스의 역변환과 [선택 런처의 경계 캐시](../apps/parfait/src/selection_launcher.rs)를 공유한다. 새 마스크를 그리는 동안 이전 경계를 숨긴다. 팔레트가 표시될 때 한 픽셀만 읽고 정보가 달라질 때만 추가 그리기를 요청한다. 환경 설정 v76에서는 기본 숨김이며 배치 파일 v4로 저장하고 v1~3을 읽는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- work_info selection_launcher alignment:: palette_shortcuts localized_menu_commands static_menu_catalog history_migration_tests swatch_panel_upgrades live_panel_migrates workspace_file_preview layout_files_drop palette_contents_fit_narrow palette_symbols header_context_menu_opens wide_preferences_fit compact_preferences_all_categories palette_opacity --test-threads=1` 26건 통과. 모의 입력과 좌표 계산으로 반전 네 조합과 네 각도, 확대·이동, 원본 색상, 포인터 이탈, 부분·전체 선택, 탭 전환, 180~420pt 폭, 이전 배치를 확인했다. 별도 프로필에서 `--edit work-info --screenshot-once`로 [밝은 그래파이트의 작업 정보](images/work-info-2026-12-27.png)와 정상 종료 표시 1을 확인했다. 분리 창에서 실제 펜 호버와 다중 모니터 확인은 남았다.

### 공통 아이콘

- [팔레트 13종](../apps/parfait/src/workspace/header.rs)과 창 메뉴의 전환 명령은 같은 아이콘을 사용한다. [커맨드 바](../apps/parfait/src/settings/command_bar.rs)에 등록한 선택·레이어·보기·설정 등 자주 쓰는 명령은 25pt 버튼으로 표시한다. [전체 선택·해제·반전](../apps/parfait/src/widgets/tool_icons.rs)은 점선 안쪽의 채움·사선·반쪽 채움으로 구별한다. 내보내기 화살표에 파일 형식을 표기하며 PSD 통합 내보내기는 레이어 보존과 혼동하지 않게 이름을 유지한다.
- 퀵 메뉴와 퀵 액세스는 [같은 버튼](../apps/parfait/src/settings/quick_access.rs)으로 아이콘, 이름, 여유가 있을 때 단축키를 표시한다. 접근성 이름, 설명과 비활성 사유를 유지한다. 등록 항목과 순서는 바꾸지 않는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- command_bar command_picker quick_access quick_menu palette_symbols shared_header tool_icons palette_contents_fit_narrow --test-threads=1` 42건 통과. 번들 글꼴 누락, 팔레트별 아이콘 구분, 전체 선택과 해제 클릭, 가로폭·줄바꿈, 드래그, 퀵 메뉴 키보드 이동과 취소를 확인했다. 별도 프로필의 커맨드 바와 퀵 액세스에 각각 16개를 등록해 `--edit quick-access --screenshot-once`로 [어두운 라군 실행 화면](images/shared-icons-2026-12-27.png)과 정상 종료 표시 1을 확인했다. 다른 스킨·플랫폼의 실기 대비와 화면 읽기 프로그램 검증은 남았다.

### 아이콘과 설정 목록

- 커맨드 바·퀵 메뉴·도구 순환 설정의 등록 목록과 추가 후보, 커맨드 바 묶음 팝업, 퀵 메뉴와 퀵 액세스에서 [명령 표시 코드](../apps/parfait/src/settings/command_row.rs)를 공유한다. 명령 옆에는 실행할 때와 같은 아이콘을, 추가 후보 오른쪽에는 + 표시를 둔다. 단축키는 이름 옆에 여유가 있을 때만 표시하고 전체 설명은 마우스를 올리면 볼 수 있다. 브러시와 아이콘이 없는 동작도 이름으로 구별할 수 있다.
- 팔레트와 개별 명령에서 같은 그림을 쓰던 보조 도구와 펜, 퀵 액세스와 퀵 메뉴, 작업 정보와 앱 정보, 컬러 휠과 색상 값 입력을 구별했다. 컬러 슬라이더에는 축이 있는 막대 아이콘을 썼다. 등록 순서 변경과 해제 버튼에는 번들 아이콘과 접근성 이름을 붙였다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- command_bar command_picker quick_access quick_menu palette_symbols shared_header tool_icons palette_contents_fit_narrow --test-threads=1` 43건 통과. 모의 입력으로 등록 전후 아이콘 일치, 이름과 키 간격, 단축키와 검색, 드래그, 묶음 팝업, 410×520pt 및 글꼴 24 설정의 조작을 확인했다. 별도 프로필의 `--edit command-bar --screenshot-once`로 [밝은 플럼의 등록 화면](images/command-picker-icons-2026-12-27.png)과 정상 종료 표시 1을 확인했다. 화면 읽기 프로그램과 실제 타블렛 조작은 별도 확인이 필요하다.

### 참조 그림

- 창 → 서브 뷰에서 [참조 팔레트](../apps/parfait/src/image_import/reference.rs)를 켠다. 빈 화면 또는 폴더 버튼으로 로컬 그림 한 장을 열고 휠·핀치와 확대·축소 버튼으로 맞춤 크기의 1~64배까지 본다. 드래그로 이동하고 좌우 반전과 맞춤을 사용한다. 클릭하면 원본 픽셀의 RGB를 현재 그리기 색에 적용한다. 완전히 투명한 곳은 건너뛴다. 아래쪽 ×로 그림을 메모리에서 내린다. 제목줄을 닫으면 팔레트만 숨긴다.
- [가져오기](../apps/parfait/src/image_import.rs)의 디코딩 스레드와 제한을 사용한다. 32 MiB 이하, 각 변 4096px 이하의 파일 한 장을 읽고 화면용 이미지는 긴 변 2048px로 제한한다. [메모리 예산](../apps/parfait/src/memory_budget.rs)에 원본과 표시용 버퍼를 반영한다. 참조 경로를 저장하지 않으며 문서, 실행 취소, 최근 파일에 추가하지 않는다. 환경 설정 v77에서 기본 숨김으로 추가하고 배치 파일 v5 및 이전 v1~4를 지원한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- image_import::reference png_new_tab_preserves layer_import_is_one encoded_and_dimension_limits tab_layer_and_memory_limits empty_workspace_exposes invalid_files_oversized capture_mode_never small_layer_placement work_info palette_shortcuts localized_menu_commands static_menu_catalog history_migration_tests swatch_panel_upgrades live_panel_migrates workspace_file_preview layout_files_drop palette_contents_fit_narrow palette_symbols header_context_menu_opens wide_preferences_fit compact_preferences_all_categories palette_opacity --test-threads=1` 34건 통과. 모의 파일 선택기·포인터로 도킹과 별도 창, 반전 후 색 추출, 확대·이동, 취소·실패 시 기존 그림 보존, 최근 파일·작업물 유지, 이전 배치와 메모리 제한을 확인했다. 이후 색상 표시가 포인터를 가리지 않게 위치를 조정하고 다시 빌드했다.
- 별도 프로필에서 캐시의 [eframe 예제 아이콘](../vendor/eframe/data/icon.png) 복사본과 `--edit reference --reference-image <캐시 파일> --screenshot-once <출력>`으로 [실행 화면](images/reference-view-2026-12-27.png)과 정상 종료 표시 1을 확인했다. 최초 문서 폴더 경로를 쓴 ParfaitReferenceQA는 macOS에서 파일 열기 대기 중이라 그대로 두었다. 다음 실행에서 상태를 확인하고 새 화면 검증은 캐시 입력으로 한다. 실제 펜과 분리 창 이동은 확인이 남았다.

### 보기와 변형 아이콘

- [공통 명령 아이콘](../apps/parfait/src/settings/command_row.rs)에 13개를 추가했다. 100%·200%는 1:1·2:1로 표시하고 현재 배율을 강조한다. 보기 회전은 내비게이터와 같은 회전축 화살표, 고정 각도는 도 단위 숫자, 크기 조절은 서로 다른 지름의 ± 원으로 표시한다. [캔버스 편집](../apps/parfait/src/widgets/tool_icons.rs) 5종은 테두리와 ‘캔버스’ 이름으로 표시 변경과 구분한다. 한영 검색과 단축키, 설명에도 적용 범위를 남겼다.
- [커맨드 바](../apps/parfait/src/settings/command_bar.rs)에서 아이콘이 있는 첫 항목은 38pt 묶음 버튼과 펼침 표시로 그린다. 낱개는 25pt를 유지한다. 대표 아이콘이 없는 묶음에는 이름을 유지하고 첫 동작이 잠겨 있어도 목록을 열 수 있다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- command_bar command_picker quick_access quick_menu palette_symbols shared_header tool_icons palette_contents_fit_narrow navigator_footer navigator_compact immediate_pixel_and_canvas shortcuts::keymap shortcuts::search menus::tests --test-threads=1` 75건 통과. 모의 입력으로 보기 각도와 반전 변경 후 그림 보존, 실제 캔버스 편집의 실행 취소와 재실행, 묶음 이동과 메뉴 접근을 확인했다. 별도 프로필에서 `--screenshot-once`로 [그래파이트의 커맨드 바 설정](images/view-icons-2026-12-27.png)과 [어두운 라군의 묶음 및 퀵 액세스](images/view-groups-2026-12-27.png)를 확인했다. 양쪽 모두 정상 종료 표시 1. 실제 펜과 화면 읽기 프로그램, Windows·Linux 화면은 미확인이다.

### 도구 슬라이더

- 창 → 도구 슬라이더에서 [팔레트](../apps/parfait/src/tool_sliders.rs)를 연다. 브러시 크기와 불투명도, 선택 펜·선택 지우개의 크기와 선택 농도, 도형의 선 두께, 글자 크기, 채우기·그라데이션의 불투명도 등 도구별 항목을 표시한다. 크기 팔레트와 대괄호 단축키도 선택 펜·도형·글자가 사용하는 크기 값을 바꾼다.
- 둥근 크기 아이콘과 물방울을 누르면 브러시 크기와 불투명도에 대한 필압 적용을 따로 전환한다. 선택 펜은 크기 필압만 지원한다. 필압 곡선과 원본 그림은 유지한다. 크기는 로그 눈금, 불투명도는 선형 눈금이다. 숫자 클릭 후 Enter로 입력하고 슬라이더에서는 방향키, Shift+방향키, Home과 End를 쓴다. 세로로 긴 영역에서는 위쪽이 큰 값이다. 60pt 높이에서도 아이콘과 숫자를 유지한다.
- 기본은 숨김이다. 환경 설정 v78과 배치 파일 v6에 적용했다. 이전 설정과 이름을 붙인 배치에는 끝에 추가하며 [배치 파일](../apps/parfait/src/workspace/saved/exchange.rs) v1~5의 팔레트 개수를 검사한 후 변환한다. 작품과 복구 형식은 유지한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- tool_sliders brush_widgets selection_brush palette_contents_fit_narrow palette_symbols header_context_menu palette_shortcuts localized_menu_commands workspace::saved history_migration_tests palette_opacity --test-threads=1` 40건 통과. [모의 입력](../apps/parfait/src/tool_sliders/tests.rs)으로 숫자·키보드·드래그, 필압 전환, 도구별 값과 재시작 복원, 별도 창으로 분리하는 메뉴 경로와 이전 설정을 확인했다. 별도 프로필의 `--edit tool-sliders --screenshot-once`로 [플럼 가로형](images/tool-sliders-2026-12-27.png)과 [밝은 그래파이트 세로형](images/tool-sliders-tall-2026-12-27.png)에서 도구 속성과 37.5px·72%가 일치하고 정상 종료 표시가 각각 1임을 확인했다. 실제 타블렛과 분리 창의 모니터 간 조작, Windows와 Linux는 미확인이다.

### 작업 공간 시작 배치

- 창 → 워크스페이스의 일러스트 배치·코믹 배치·카테고리별 배치와 시작 안내를 같은 [추천 배치 선택기](../apps/parfait/src/workspace/saved/presets.rs)로 연결했다. 내 배치가 있어도 미리보기부터 연다. 기존 선화·채색·레이어 편집·넓은 캔버스에 일러스트와 코믹을 추가했다. 일러스트는 참조 그림과 도구 슬라이더를, 코믹은 내비게이터와 정렬·퀵 액세스를 가까이 둔다. 코믹은 팔레트 조합이며 페이지 관리 기능은 포함하지 않는다.
- 각 칸에 팔레트 아이콘과 선택 표시를 넣었다. 마우스를 올리면 양쪽 팔레트 이름이 보인다. ‘좌우 배치 바꾸기’는 팔레트 열과 폭을 함께 바꾸고 도구 아이콘과 작품 방향은 유지한다. 선택한 배치가 현재 구성과 정확히 일치하면 방향도 다시 인식한다. 전환 전에 Esc로 취소하거나 전환 후 직전 팔레트 배치로 돌아갈 수 있다. 명령 등록 화면과 커맨드 바에는 [작업 공간 아이콘 5종](../apps/parfait/src/widgets/tool_icons.rs)을 추가했다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- workspace::saved menus::tests command_bar shortcut_search start_guide shortcuts::keymap --test-threads=1` 61건 통과. 작은 미리보기의 아이콘 크기와 체크 표시, 좌우 전환 후 키보드 초점을 다듬고 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- workspace::saved::tests::template_ workspace_dialog_compact workspace_shortcuts_preview start_guide named_workspace_submenu --test-threads=1` 7건을 다시 확인했다. [모의 입력](../apps/parfait/src/workspace/saved/tests.rs)으로 한영 검색, 메뉴·방향키·Enter, 취소와 직전 배치, 개인 배치와 그림·키 보존, 재시작 복원, 네 스킨의 410×520pt 창을 확인했다. 별도 프로필의 `--edit illustration-workspace --screenshot-once`로 [라군 실행 화면](images/layout-chooser-2026-12-27.png)과 정상 종료 표시 1을 확인했다. 실제 다중 모니터와 Windows·Linux는 미확인이다.

### 레이어 속성 접근

- 창 → [레이어 속성](../apps/parfait/src/layer_properties.rs)을 분리하거나 다른 팔레트와 나란히 둘 수 있다. 기본 배치는 그대로 두고 설정 v79와 .playout v7에서 숨긴 팔레트 하나를 추가한다. 이전 파일 v1~6에서 기존 순서와 위치를 유지한다. 레이어 이름이 길면 줄이고 마우스를 올리면 종류와 폴더 경로를 보여 준다.
- 레이어 팔레트와 동일한 잠금·밑그림·참조·클리핑 명령을 사용한다. 여러 레이어 선택 시 선택 수를 표시하고 편집 대상 전환을 막는다. 기본 설정은 활성 레이어 하나의 초안에만 반영하며 확인할 때 적용한다. 캔버스 실시간 합성 미리보기는 제공하지 않는다. 용지와 선택 레이어에는 일반 설정·마스크 편집기를 열지 않는다. 폭이 충분하면 레이어 위아래 이동과 아래로 전송을 더보기 밖에도 표시한다.
- 그래파이트에서 처음 확인한 래스터 표시의 +와 커맨드 바의 중복 렌치를 각각 픽셀 격자와 조정 핸들로 바꿨다. 밑그림과 연필도 구별한다. 마스크 전체 표시·숨기기와 선택 범위 안팎을 가리는 [도형 아이콘](../apps/parfait/src/widgets/tool_icons.rs), 마스크 활성화와 범위 표시, 한영 설명을 추가했다. 적용·삭제는 이름이 있는 메뉴에 남겼다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- layer_details layer_mask layer_controls layer_properties paper_controls layer_commands palette_contents_fit_narrow palette_symbols header_context_menu command_bar layers::search pixel_selection localized_menu_commands workspace::saved history_migration_tests palette_opacity --test-threads=1` 121건 통과. 기본 제외된 릴리스 선택 경계 부하 검사 1건은 실행하지 않았다. [포인터 입력 검사](../apps/parfait/src/layer_properties/tests.rs)로 170pt에서 다중 잠금·실행 취소, 마스크 편집 대상, 영역 표시, 설정 취소 후 재실행, 선택 농도 78과 반전 177, 픽셀 공유를 확인했다. 별도 프로필에서 `--edit layer-properties --screenshot-once`로 [어두운 라군의 팔레트와 16개 명령](images/layer-properties-panel-2026-12-27.png)을 확인했다. 정상 종료 표시 1. 분리 창에서 실물 펜과 화면 읽기 프로그램, Windows·Linux의 대비는 미확인이다.

### 선택 런처 사용자화

- 표시 → 선택 범위 런처 설정이나 런처 끝 렌치에서 [설정 창](../apps/parfait/src/selection_launcher/editor.rs)을 연다. 위쪽에서 실제 아이콘 순서를 미리 보며 각 줄을 눌러 표시 여부를 바꾸고 화살표로 순서를 옮긴다. 경계 흐리기, 안쪽 테두리, 선택 안팎 마스크 두 가지와 선택 레이어 저장을 선택할 수 있다. 기본 구성은 이전과 같은 11개다. 확인 또는 Cmd/Ctrl+Enter로 적용한다. 취소·Esc·창 닫기는 위치 초기화를 포함한 초안을 버린다.
- 환경설정 v80은 기존 11개 항목의 순서와 숨김 상태를 유지하고 추가 5개를 뒤에 숨겨 둔다. [설정과 입력 검사](../apps/parfait/src/selection_launcher/tests.rs)로 잘못된 순번의 원본 보호, 모의 클릭과 이동·취소·재시작을 확인했다. 별도 프로필에서 `--launcher-settings --screenshot-once`로 [밝은 자두의 13개 표시 예시](images/selection-editor-2026-12-27.png)와 정상 종료 표시 1을 확인했다.

### 선택 런처 아이콘

- [선택 런처](../apps/parfait/src/selection_launcher.rs), 커맨드 바, 퀵 메뉴, 등록 행에서 [공통 아이콘](../apps/parfait/src/settings/command_row.rs)과 한영 설명·지정 단축키를 사용한다. 선택 해제·반전·확장·축소는 점선과 내부 도형으로, 변형은 회전 화살표와 크기 핸들로 구분한다. 실행할 수 없는 항목은 이유를 함께 표시한다. 스킨에 따라 창 배경·경계·그림자와 손잡이 색이 바뀐다.
- 147pt 너비에서 비활성 버튼이 줄바꿈을 방해하는 현상을 재현했다. 한 행에 들어갈 버튼 수를 먼저 계산하고 전체 높이를 기준으로 하단 위치를 맞췄다. macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- selection_launcher display_settings_roundtrip command_bar quick_access quick_menu command_picker work_info shortcut_search --test-threads=1` 49건 통과. 네 스킨과 명도 세 단계에서 16개 버튼의 배치·중복, 글자와 창 바탕 대비를 점검했다. 별도 프로필에서 `--edit selection-launcher --screenshot-once`로 [그래파이트 실행 화면](images/selection-launcher-2026-12-27.png)과 정상 종료 표시 1을 확인했다. 실제 타블렛·화면 읽기 프로그램, 모든 스킨의 비활성 아이콘 실기 대비와 Windows·Linux 화면은 미확인이다.

### 변형 런처

- 표시 → 변형 런처에서 켜고 끄며 설정 v81에 저장한다. 초기값은 켜짐이다. [런처](../apps/parfait/src/image_edit/transform_canvas/launcher.rs)는 캔버스에 표시된 변형 대상 주위에서 조작점과 숫자 설정 창을 피한다. 드래그 중이거나 공간이 부족하면 숨긴다. 초기화는 열린 변형의 시작값을 복원한다. 취소와 확인은 기존 편집기의 적용 경로를 사용한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- transform_canvas transform_dialog display_settings_roundtrip static_menu_catalog localized_menu_commands command_catalog_and_preferences --test-threads=1` 15건 통과. [모의 입력 검사](../apps/parfait/src/image_edit/transform_canvas/tests.rs)로 드래그 후 초기화·취소, 적용과 한 번의 실행 취소, 설정 재시작, 메시·핀·마스크, 미리보기 예약 해제를 검증했다. 별도 프로필에서 `--transform scale --transform-selection --screenshot-once`로 [라군 실행 화면](images/transform-launcher-2026-12-27.png)과 정상 종료 표시 1을 확인했다. 기본 숫자 설정 창이 우측 상단 조작점을 덮는 경우가 남아 작업표에 추가했다. 다른 OS·실제 펜은 미확인이다.

### 배치 파일 접근

창 → 워크스페이스 → 배치 가져오기 / 내보내기에서 관리 창을 거치지 않고 파일 창을 연다. 공통 명령에 양방향 화살표 아이콘, 한영 검색어와 설명을 추가했다. 현재 화면 또는 저장한 배치 하나를 새 파일에 내보낸다. 작업 화면에 .playout 한 개를 끌어 놓아도 같은 미리보기가 열린다. 그림과 섞어 놓거나 편집 중이면 거부한다. 바로 열었을 때 닫기와 Esc는 종료, 관리 창을 통해 열었으면 돌아가기다. 가져온 항목은 이름 충돌을 피한 뒤에도 관리 창에서 저장 또는 전환해야 확정된다.

macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- workspace::saved file_opens named_workspace_submenu static_menu_catalog command_catalog_and_preferences palette_shortcuts --test-threads=1` **28건 통과**. 메뉴 진입, 파일 선택 대역을 통한 내보내기·다시 읽기, 취소·이름 충돌·저장과 재시작, 모의 드롭과 편집 보호를 확인했다. [별도 프로필 실행 화면](images/layout-files-direct-2026-12-27.png)은 `--workspace-files --screenshot-once`로 확인했다. 정상 종료 표시 1. Finder에서 실제 파일을 놓는 동작과 시스템 파일 선택은 수동 확인이 남았다.

### 변형 설정 창

변형 범위의 양옆 여백으로 첫 위치와 너비를 정한다. 제목의 화살표로 접거나 옮길 수 있으며 같은 세션에서 명령별로 사용자가 옮긴 위치를 유지한다. 미리보기 재계산은 순환 화살표, 변형 초기화는 원래 사각형으로 돌아가는 화살표로 구분했다. 초기화와 취소·적용은 캔버스 런처와 같은 경로를 쓴다. 선택한 픽셀·레이어·마스크를 구분해 표시한다. 큰 글꼴에서는 이동 X/Y를 두 줄로 나누고 소수 입력 영역을 넓혔다. 비동기 미리보기가 끝나면서 취소 버튼이 이동하는 문제를 재현해 상태 표시 줄의 높이를 유지했다.

macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- transform_canvas transform_dialog numeric_tracks action_rows palette_shortcuts_share_header --test-threads=1` **16건 통과**. 24pt 설정에서 제목줄 이동과 다시 열기, 수치 입력 폭, 초기화·취소 버튼의 위치와 원본 보존을 검사했다. [별도 프로필 실행 화면](images/transform-inspector-2026-12-27.png)은 `--transform scale --transform-selection --screenshot-once`로 확인했다. 우측 상단 점과 창 사이에 약 16pt 여백이 있고 정상 종료 표시 1. 양옆 여백이 모두 좁거나 사용자가 옮긴 위치에서는 가림이 생길 수 있다. 접기 화살표는 화면에서 확인했고 실제 클릭은 수동 확인이 남았다.

### 문서 탭과 보기

창 → 캔버스 탭 항상 표시 또는 탭 오른쪽의 열린 그림 목록에서 전환한다. 기본값은 켜짐이며 설정 v82에 저장한다. 끄면 한 그림에서만 탭을 숨긴다. 프로젝트 열기 대기·원본 저장·복구 보류가 있을 때는 탭을 유지하고, 그리는 중에는 갑자기 높이를 바꾸지 않는다. 여러 그림이 있고 폭이 320pt 이상이면 이전·다음 버튼이 보인다. 좁으면 목록으로 전환한다. 커맨드 바와 탭의 아이콘·설명을 공유하며 Ctrl+Tab, Ctrl+Shift+Tab과 사용자 키를 유지한다.

macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- new_drawing::tests document_tabs::tests source_saves::ui::tests display_settings_roundtrip static_menu_catalog localized_menu_commands command_catalog_and_preferences palette_shortcuts_share_header platform_control_and_command --test-threads=1` **22건 통과**, 출시용 부하 검사 2건 제외. 이전 설정, 모의 버튼 전환과 회전한 캔버스의 중심 좌표, 변경 상태, 마지막 그림을 닫은 뒤의 생성 확인, 저장 중 표시를 확인했다. 새 그림 창이 생긴 뒤에도 곧장 탭이 만들어진다고 가정한 기존 검사를 수정해 Enter 확인 전후를 모두 검사했다. [별도 프로필 실행 화면](images/canvas-tabs-2026-12-27.png)은 단일 문서와 사용자 지정 커맨드 바로 `--screenshot-once`를 실행했다. 정상 종료 표시 1.

### 보기 도구 통일

내비게이터·하단 조정 바·커맨드 바의 보기 도구가 같은 아이콘, 현재 선택 상태와 한영 설명·지정 키를 사용한다. 한 번 화면에 맞추기는 네 모서리, 창 크기를 따라 맞추기는 대각선 화살표가 있는 사각형이다. 여유가 있는 하단 조정 바에서는 실제 크기, 자동 맞춤, 좌우 회전, 가로·세로 반전을 바로 쓸 수 있다. 작은 폭에서는 기존 조작과 상태 영역을 우선한다. 회전 초기화를 우클릭하면 기존의 절대 각도를 고를 수 있다.

macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- navigator::tests palette_shortcuts_share_header status_notice platform_control_and_command --test-threads=1` **16건 통과**. 156~260pt 폭의 내비게이터, 모의 입력으로 두 초기화 버튼의 각도 메뉴, 지정 키, 자동 맞춤, 선택 범위 초안·다시 실행·그림과 중심 좌표 보존을 확인했다. [자두 스킨 실행 화면](images/view-buttons-2026-12-27.png)은 별도 프로필에서 `--screenshot-once`로 확인했다. 정상 종료 표시 1.

### 캔버스 스크롤 바

표시 → 스크롤 바 또는 환경 설정의 캔버스 표시에서 켠다. 기본값은 꺼짐이며 설정 v83에 저장한다. 눈금자와 겹치지 않게 아래·오른쪽 14pt를 확보하고, 작업 영역 한 변이 100pt 미만이면 생략한다. 회전한 그림의 가로·세로 범위에 맞춰 화면 축으로 이동한다. 이동 중 Esc는 시작 위치와 자동 맞춤을 복원한다. 사용자가 그리는 동안에는 스크롤 조작이 펜을 가로채지 않는다.

macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- canvas::scrollbars menu_actions_and_settings_footer automatic_fit_tracks_bounds coordinate_roundtrip pan_moves_painted grid_draft_preview display_settings_roundtrip static_menu_catalog localized_menu_commands command_catalog_and_preferences palette_shortcuts_share_header --test-threads=1` **11건 통과**. 모의 입력으로 90도 회전하고 좌우를 반전한 보기의 가로·세로 드래그, 막대에서 캔버스로 이동 후 놓기, Esc와 자동 맞춤 복구, 화면 중심과 원본·실행 취소 보존을 확인했다. [라군 스킨 실행 화면](images/canvas-scrollbars-2026-12-27.png)은 별도 프로필에서 `--screenshot-once`로 확인했다. 정상 종료 표시 1. 실물 타블렛의 가장자리 입력은 별도 확인이 필요하다.

### 새 그림 창

프리셋 옆에서 현재 그림의 픽셀 크기를 가져오고, 너비와 높이 옆에서 서로 교환하거나 비율을 잠근다. 비율은 잠근 시점 기준으로 계산해 반올림 누적을 피한다. 정사각·세로 SNS와 UHD 규격을 추가했다. 용지 색과 투명을 구분하고 좁은 화면에서는 미리보기가 위로 이동한다. Cmd/Ctrl+Enter로 확정하며 한글 입력 조합 중 Enter는 생성으로 처리하지 않는다. 취소하면 기존 크기와 용지 설정을 유지한다.

macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- new_drawing::tests multi_document_admission_and_last_close native_palette_drag_blocks palette_shortcuts_share_header --test-threads=1` **5건 통과**. 410×520pt와 글꼴 24pt 조합에서 모의 입력으로 교환·비율·현재 그림 크기·한글 조합과 취소를 확인했다. 메모리 한도, 마지막 탭을 닫은 뒤 Enter 확인, 투명 문서 생성과 복구도 검사했다. [별도 프로필 실행 화면](images/new-canvas-2026-12-27.png)은 `--edit new-drawing --screenshot-once`로 확인했다. 정상 종료 표시 1. 실물 한글 입력기별 확인은 남았다.

### 최근 파일

- [파일 메뉴와 마지막 탭을 닫은 화면](../apps/parfait/src/recent_files.rs)에서 같은 목록을 쓴다. 그림의 형식별 아이콘과 파일명, 상위 폴더를 표시하고 포인터를 올리면 전체 경로를 읽을 수 있다. X는 목록에서 한 항목만 지운다. 기록 설정을 따르고 설정 저장 실패 시 목록을 복원한다. 그릴 때 파일 존재 여부를 조회하지 않는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- chrome::tests recent_files::tests settings_apply_failure multi_document_admission_and_last_close file_opens::tests --test-threads=1` **14건 통과**. [목록 조작 검사](../apps/parfait/src/recent_files/tests.rs)에서 한 건 제거 후 다른 파일 열기, 원본 바이트 보존, 설정 재로드와 저장 실패를 확인했다. [별도 프로필 실행 화면](images/recent-files-2026-12-27.png)은 예시 경로로 `--empty-workspace --screenshot-once`를 사용했다. 같은 이름의 그림 두 건과 PSD, 일반 그림의 식별을 확인했다. 정상 종료 표시 1.

### 복구 대기 항목

- [복구 대기 목록](../apps/parfait/src/recovery_runtime/queue.rs)에서 파일명 또는 그림 번호, 실패 사유와 다음 동작을 표시한다. 제목과 설명에 포인터를 올리면 전체 경로·식별자와 상세 오류를 확인할 수 있다. 열린 그림이 없으면 목록을 펼친다. 탭이 가득 차거나 다른 그림을 읽는 중에는 재시도와 원본 찾기를 잠시 막는다. 이번만 건너뛰기는 세션 기록을 보존한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- recovery_runtime:: multi_document_admission_and_last_close recent_files::tests --test-threads=1` **18건 통과**. [410×520pt 모의 입력](../apps/parfait/src/recovery_runtime/queue/tests.rs)으로 24pt 버튼, 건너뛴 뒤 정상 종료·재시작, 파일 선택 취소와 내부 파일 거부, 원본을 찾은 뒤 문서 ID와 원본 바이트 보존을 확인했다. 9번째 탭은 한 자리를 비우고 다시 시도를 눌러 복구했다. 실제 OS 선택창과 복구 사고 화면은 재현하지 않았다.

### 그림 닫기와 저장 충돌

- [그림 닫기](../apps/parfait/src/document_tabs/close.rs)에서 저장 여부에 따라 없어지는 내용을 구분했다. [외부 변경 확인](../apps/parfait/src/source_saves/ui.rs)은 저장 요청 당시와 현재 편집 상태의 차이를 알리고 다른 이름으로 저장을 강조한다. 이름과 선택 버튼은 고정하고 상세 경로와 설명은 스크롤한다. 공통 아이콘에 동작 이름과 한영 설명을 붙였다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- document_tabs::close::tests source_saves:: recovery_runtime::queue::tests multi_document_admission_and_last_close --test-threads=1` **18건 통과**. 410×520pt와 24pt 설정, 긴 이름, 취소·저장 안 함·저장 후 다시 열기, 외부 변경 뒤 대상 재검사와 뒤늦게 편집한 내용 보존을 확인했다. [별도 프로필 실행 화면](images/close-canvas-2026-12-27.png)은 `--demo-tabs --preview-close --screenshot-once`로 비활성 탭의 이름을 확인했다. 정상 종료 표시 1. 저장 중 닫기만 취소하는 경우는 다음 진행 목록 검사에 포함한다.

### 저장 진행 목록

- [저장 진행 메뉴](../apps/parfait/src/source_saves/ui.rs)는 눈 아이콘으로 해당 그림에 이동한다. 파일명과 문서명·폴더를 나누고 파일 경로를 툴팁에 표시한다. 10초 이상이면 시간을 강조하고 권한 및 저장 장치 확인을 안내한다. 저장 소유자가 바뀌었거나 현재 문서이면 전환하지 않는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- document_tabs::close::tests source_saves::ui::tests stage4_async_save stage4_external_change chrome::tests --test-threads=1` **10건 통과**. 960pt 창에서 [15초 지연 모의 저장과 비활성 탭 이동](../apps/parfait/src/source_saves/ui/tests.rs), [저장 중 Esc로 닫기만 취소](../apps/parfait/src/document_tabs/close.rs) 후 탭 유지와 실제 저장 파일을 확인했다. OS 권한 창의 실제 지연은 재현하지 않았다.

### 새 그림 저장 상태

- [제목과 상태](../apps/parfait/src/project_state.rs), [문서 탭과 열린 그림 목록](../apps/parfait/src/document_tabs/ui.rs)에서 자동 생성된 빈 그림은 별표 없이 ‘새 그림’으로 표시한다. 첫 편집, 복구된 미저장 그림, 크기와 용지를 지정해 만든 그림은 파일 저장 전까지 변경 표시를 유지한다. 닫기와 복구 판단은 그대로 둔다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- project_state::tests document_tabs::close::tests stage3_normal_shutdown canvas_commands_follow_visual_order new_drawing::tests chrome::tests --test-threads=1` **19건 통과**. [표시 검사](../apps/parfait/src/project_state/tests.rs)로 시작·편집·복구·저장·사용자 지정 그림을 확인했다. [별도 프로필 실행 화면](images/startup-status-2026-12-27.png)은 `--demo-tabs --screenshot-once`로 미편집 탭과 저장이 필요한 두 탭을 함께 확인했다. 정상 종료 표시 1.

### 저장 상태로 되돌리기

- [원본 다시 읽기](../apps/parfait/src/project_revert.rs)는 파일명과 경로, 현재 그림 크기와 레이어 수, 변경 내용과 실행 취소 단축키를 보여준다. 공통 아이콘으로 읽기와 취소를 구분하고 내용이 길어도 조작 버튼이 남는다. 읽을 대상이 바뀌면 적용하지 않는다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- project_revert::tests stage4_external_change recovery_runtime::reopened_revision_tests --test-threads=1` **9건 통과**. [410×520pt·24pt 버튼 검사](../apps/parfait/src/project_revert/tests.rs)에서 취소 후 원본 다시 읽기, 실행 취소와 원본 바이트 보존을 확인했다. 이전 문서 재시작 복원과 결과 도착 시점의 Esc 취소도 통과했다.

### PSD 열기 선택

- [PSD 검토 창](../apps/parfait/src/psd_import/review.rs)에서 레이어 유지와 통합 이미지 아이콘으로 결과를 바꿔 본다. 열 수 없는 방식은 비활성화한다. 돋보기는 기존 240×160px 이내 썸네일의 표시 크기를 키운다. 원본 크기와 레이어 수, 캔버스 확장과 선택 보존 여부를 표시하고 주의 사항은 스크롤 중에도 하단에 알린다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- psd_import::tests file_opens::tests multi_document_admission_and_last_close stage3_normal_shutdown --test-threads=1` **11건 통과**. [작은 화면 조작](../apps/parfait/src/psd_import/tests.rs)에서 410×520pt·24pt 설정, 두 방식의 캐시와 확대·열기, 원본 바이트 및 레이어·선택 보존과 복구를 확인했다. [실행 화면](images/psd-review-2026-12-27.png)은 별도 프로필에서 `export_psd_fixture`의 합성 예제와 `--preview-psd …/layered.psd --screenshot-once`를 사용했다. 정상 종료 표시 1. 실제 Photoshop 및 CSP 왕복 검증은 남았다.

### PSD 출력 선택

- [PSD 출력 창](../apps/parfait/src/file_exports/options.rs)에서 [열기와 같은 아이콘](../apps/parfait/src/widgets.rs)으로 레이어 유지와 통합 이미지를 바꾼다. 두 기존 명령은 각 방식으로 시작하며 초기화는 처음 선택으로 돌아간다. 실제 문서의 밑그림과 저장 선택, 픽셀로 바뀌는 항목을 표시한다. **레이어 유지에서 밑그림 포함을 꺼도 밑그림 픽셀은 숨김 레이어로 남는다.** [교환 형식 설명](psd-interoperability.md)을 바로잡았다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait --bin parfait -- psd_import::tests file_exports::copy_tests file_exports::tests --test-threads=1` **13건 통과**. [410×520pt·24pt 모의 조작](../apps/parfait/src/file_exports/copy_tests.rs)에서 전환과 초기화, 두 방식의 실제 저장 파일을 다시 읽어 밑그림의 숨김과 제외, 문서 보존을 확인했다. [별도 프로필 실행 화면](images/psd-output-2026-12-27.png)은 28일 0시경 `--edit psd-output --screenshot-once`로 확인했다. 정상 종료 표시 1.

### PSD 저장 선택 제외

- [PSD 저장 방식](../apps/parfait/src/file_exports/options.rs)에서 저장 선택이 있으면 포함할 개수가 표시된다. 처음에는 켜져 있다. 체크를 해제하면 레이어 유지·통합 이미지 양쪽에서 숨겨진 저장 선택의 이름과 알파 채널을 제외한다. 작업 중인 문서나 PSD의 그림 투명도는 바뀌지 않는다. [용량 검사와 쓰기](../crates/parfait-storage/src/psd.rs)에 같은 옵션을 넘기며 기존 API는 기본값을 유지한다.
- macOS에서 `cargo test --offline --locked -j 1 -p parfait-storage --lib -- psd::tests --test-threads=1` **4건 통과**, `cargo test --offline --locked -j 1 -p parfait --bin parfait -- psd_import::tests file_exports::copy_tests file_exports::tests --test-threads=1` **13건 통과**. 선택 레이어만 있는 문서, 52개 초과, 투명도 유지와 출력 상한을 확인했다. [출력 검증](../apps/parfait/src/file_exports/copy_tests.rs)은 410×520pt, 글꼴 24pt에서 모의 버튼과 파일 선택기로 옵션 해제·초기화·두 방식의 실제 파일 저장 및 다시 읽기와 원본 불변을 확인했다. 개발용 실행 파일도 빌드했다. 앞의 화면은 저장 선택이 없는 문서다.

### 마감

- 28일 0시 11분 기준 마지막 코드 병합 `2a5ad75`와 원격 main이 일치했다. `git diff --check 713c6ba..2a5ad75` 통과. [최종 인계](continuous-improvement-handoff-2026-12-28.md)에서 사용 경로와 남은 실기 검증을 정리했다.
- macOS에서 아래 검사 **13건 통과**. 스킨과 강조색 대비, 팔레트 기호와 명령, 좁은 선택 런처, 제목 더블클릭, 팔레트 이동 중 명령 차단, 불투명도 숫자 입력, 커맨드 바 표시, 작은 설정 창, 초기 복구 실패와 정상 종료를 포함한다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- theme::accent::tests palette_symbols_are_in_the_bundled_font palette_shortcuts_share_header_icons wrapped_launcher_uses_shared_actions shared_header_double_click native_palette_drag_blocks palette_opacity_native_context_menu command_bar_visibility_preserves compact_preferences_all_categories stage3_failed_initial_recovery stage3_normal_shutdown --test-threads=1
```

- `cargo build --locked --offline -j 1 -p parfait --bin parfait`로 개발 빌드를 만들었다. 별도 캐시 프로필 ParfaitHandoffQA-20261227에서 `--edit tool-sliders --screenshot-once`로 [라군 스킨과 민트 강조색의 작업 화면](images/final-workspace-2026-12-28.png)을 확인했다. 1440×920pt에서 왼쪽 도구 속성·컬러 휠과 오른쪽 내비게이터·레이어·도구 슬라이더가 함께 보이고, 자동으로 열린 새 그림에 수정 표시가 없다. 정상 종료 표시 1.
