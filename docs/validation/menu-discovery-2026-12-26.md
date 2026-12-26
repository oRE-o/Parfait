# 메뉴와 설정 찾기 — 2026-12-26

[Photoshop 메뉴 표시 설정](https://helpx.adobe.com/photoshop/using/panels-menus.html)과 [CLIP STUDIO PAINT의 분류별 단축키 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Shortcut_Settings.htm)을 참고했다. 두 앱의 키 배치를 가져오거나 기존 사용자 키를 바꾸지 않는다.

- 기본 메뉴는 예정 항목과 그 항목만 있는 그룹을 건너뛴다. 구분선은 다음 표시 항목이 있을 때만 한 번 그린다. 환경설정 → 인터페이스에서 예정 항목을 표시할 수 있다. 잠긴 레이어처럼 상황에 따라 비활성인 명령은 표시와 사유를 유지한다.
- 필터에서 계조화, 2치화, 그라데이션 맵, 자동 음영의 기존 편집 창을 연다. 새로운 필터 알고리즘을 추가하지 않았다.
- 단축키와 명령 목록은 클리핑 마스크, 곡선, Eyedropper, Image Size 등 다른 명칭도 찾는다. 환경설정은 Cmd/Ctrl+F로 분류를 검색하고, 검색란에 입력 중 Esc로 검색을 지운 뒤 다시 Esc로 취소한다. 분류와 본문은 따로 스크롤한다.

## 확인한 범위

macOS에서 Ondo를 통해 단일 작업으로 앱 테스트를 빌드했다. 메뉴·표시 관련 16개가 통과했다. 별도 검사에서 검색 별칭과 옵션 재열기를 확인했다. 960×640에서 세로 구분선이 창을 계속 늘려 확인 버튼이 아래로 밀리던 문제와 시험 코드의 텍스처 정리 누락을 고쳤다. 수정 후 설정 검색, 취소, 저장 실패 후 재시도, 커맨드 바 편집·재시작 검사 4개가 통과했다. 관련 검사는 다음과 같다.

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- menus::tests display::tests preference_search_navigates settings_drafts_cancel options_roundtrip_without settings_apply_failure localized_picker_search shortcut_search_uses --test-threads=1
```

격리된 macOS 시험 프로필에서 Cmd+F, Pen Pressure → 태블릿, Esc로 검색 지우기, 자동 저장 → 파일 / 복구, 결과 없음과 취소를 확인했다. 필터의 네 명령 중 계조화를 열어 취소했고 실행 취소와 다시 실행은 비활성이었다. 한글 자동 타이핑은 공백만 전달되어 붙여넣기로 확인했다. 실제 한글 입력기 조합, 다른 OS, 모든 메뉴의 키보드 단독 탐색은 미검증이다.
