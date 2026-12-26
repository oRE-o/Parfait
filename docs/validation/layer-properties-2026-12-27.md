# 레이어 기본 설정 · 2026-12-27

[CLIP STUDIO PAINT의 팔레트 색상](https://help.clip-studio.com/en-us/manual_en/180_layers/Palette_color.htm)에서 기본색과 사용자 지정 색을 고르는 방식, [Photoshop의 레이어 정리](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/get-started-layers/organize-layers-in-the-layers-panel.html)에서 이름과 색으로 레이어를 구별하는 방식을 참고했다.

## 사용하기

- **레이어 → 레이어 설정 → 레이어 기본 설정**에서 열린다. F1과 단축키 설정에서 ‘레이어 속성’, ‘레이어 구분 색상’, ‘Layer Properties’, ‘Blending Options’로도 찾을 수 있다.
- 상단에 종류 아이콘과 상위 폴더 경로가 나온다. 같은 이름이 여럿일 때 경로로 구분한다. 여러 레이어가 선택되어 있어도 이 창은 활성 레이어 하나를 편집한다.
- 구분 색상을 지정하려면 일곱 가지 견본, 사용자 지정 색 선택기, 6자리 HEX 입력 중 하나를 쓴다. #은 생략할 수 있다. 빗금 칸을 누르거나 입력값을 비우면 색을 해제한다. 그림의 픽셀과 그리기 색에는 영향을 주지 않는다.
- **복원**은 창을 열었을 때의 이름, 구분 색상, 합성 모드, 불투명도와 체크 상태로 돌아간다. 취소하거나 Esc로 닫으면 바뀐 값이 남지 않는다. 색 선택기나 합성 모드 목록이 열렸을 때 Esc는 해당 팝업을 먼저 닫는다.
- **확인** 또는 **Cmd/Ctrl+Enter**로 바꾼 값을 한 번에 적용한다. 실행 취소 한 번으로 색과 속성을 함께 되돌린다. 입력 오류가 있으면 하단에 이유가 표시된다. 짧은 화면에서는 본문만 스크롤되고 확인·취소·복원 버튼은 계속 보인다.

## 구현과 검증

[편집 화면](../../apps/parfait/src/layer_details/editor.rs)은 레이어 검색과 종류·경로 계산을 공유한다. [적용 코드](../../apps/parfait/src/layer_details.rs)는 열 때 구분 색상이 있는 경우와 없는 경우의 저장 크기를 구해 이름에 쓸 수 있는 바이트 수를 계산한다. 첫 색상 추가와 마지막 색상 해제 시 메타데이터 크기 차이를 반영한다. 기존 설정과 프로젝트 형식은 유지한다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- layers::search layer_details:: color_settings:: multi_document_session_key_invalidates_cache_and_stale_commands_and_dialogs layer_controls::palette_color static_menu_catalog numeric_tracks_use cached_preferences_cover eight_korean_menus --test-threads=1
```

macOS에서 관련 검사 29개, Rust 형식 및 Git 공백 검사를 통과했다.

[검사 코드](../../apps/parfait/src/layer_details/tests.rs)에서 이름·색상·여러 속성의 단일 실행 취소와 재실행, 프로젝트 저장 후 재열기, 픽셀·마스크 보존, 잘못된 HEX, 복원·취소, 한글 조합, 단축키, 저장 한도를 확인한다. 글꼴 24에서 960×512, 410×520, 960×640 화면의 입력칸과 견본, 하단 버튼 경계를 egui 좌표로 검사한다.

창 메뉴에 예정된 레이어 속성 팔레트, 레이어 효과와 표현색 변환, 선택 레이어·용지 전용 편집기는 별도 범위다. 실제 운영체제의 한글 입력기와 타블렛, Windows·Linux 화면은 추가 확인이 필요하다.
