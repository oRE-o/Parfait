# 좁은 화면의 환경설정과 키보드 적용 · 2026-12-27

사용자가 제공한 레이어/컷 설정 화면과 [CLIP STUDIO PAINT의 환경설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Preferences.htm)을 참고해 넓은 창에서는 왼쪽에 분류 목록을 둔다. [Photoshop의 환경설정](https://helpx.adobe.com/photoshop/desktop/get-started/settings-and-preferences/adjust-preferences.html)처럼 분류와 설정값을 선택하고 확인으로 적용한다.

## 사용 방법

- 창 너비가 부족하면 [환경설정](../../apps/parfait/src/settings/preferences_ui.rs)이 검색 아래에 현재 분류와 순서, 검색에 맞는 분류 개수를 표시한다. 목록을 펼쳐 직접 고르거나 양옆 버튼으로 앞뒤 분류를 순환한다. 검색 중에는 ↑와 ↓로도 분류가 바뀐다.
- 노트북에서 글꼴을 키울 때도 팔레트별 이름과 도킹 상태 아래에 불투명도와 복사·복원 버튼을 배치할 수 있다. 보조키 안내도 줄을 나누며, 본문이 길어져도 확인과 취소는 따로 남는다.
- [확인 단축키](../../apps/parfait/src/settings/dialog_keys.rs)는 macOS에서 Cmd+Enter, Windows와 Linux에서 Ctrl+Enter다. 검색 중 Enter의 원래 동작은 유지한다. 입력기 조합·확정 중, 팝업을 열어 둔 상태, 키를 계속 누르고 있을 때 설정이 의도치 않게 적용되는 것을 막는다. 저장 시 기존 검증 및 실패 시 복원 절차를 그대로 거친다.
- Esc로 검색어를 지우고 다시 누르면 취소된다. 저장된 설정이나 프로젝트의 형식은 바뀌지 않는다.

## 확인한 범위

[작은 창 입력 검사](../../apps/parfait/src/settings/preferences_ui/tests/compact.rs)에서 410×520, UI 글꼴 24로 11개 분류를 순환했다. 첫 검사에서 복구 지연의 ms 숫자 칸과 레이어 항목이 본문 너비를 초과했다. 숫자 칸을 글꼴에 맞춰 넓히고 마스크 색상·불투명도 줄과 폴더 옵션 문구를 정리한 뒤 각 분류의 본문이 가로로 넘치지 않는지 다시 확인했다. 검색 결과가 없어도 확인과 취소 위치가 유지되고, 불투명도 48을 입력하면서 확인 단축키를 누르면 48%로 적용된다.

한글 조합·확정과 같은 프레임에 입력된 확인 단축키, 분류 팝업이 열린 상태의 확인 단축키, 일반 Enter가 창을 닫지 않는지 검사했다. 폴더 설정을 바꾼 뒤 취소하는 동작, 확인 단축키로 바꾼 복구 지연을 다시 열어 읽는 동작, 960×640에서의 확인도 포함했다. 관련 검사 30개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::preferences_ui:: settings::command_picker:: settings_drafts_cancel preference_search_navigates settings_apply_failure menu_actions_and_settings_footer numeric_tracks --test-threads=1
```

egui에 입력을 전달해 그려진 문구와 영역, 적용 결과를 확인했다. 실제 운영체제 입력기와 펜 조작, 사용자 글꼴, 다른 배율에서의 창 배치는 별도 확인이 필요하다. 이 크기는 설정 창의 검사 조건이며 앱 전체의 최소 지원 해상도를 바꾸지 않았다.
