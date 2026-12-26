# 새 레이어 폴더의 합성 모드 · 2026-12-27

사용자가 제공한 환경 설정 화면과 [CLIP STUDIO PAINT의 Layer/Frame 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Preferences.htm)을 참고했다. [Photoshop의 그룹 합성 설명](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/apply-layer-effects/set-layer-opacity-and-blending-modes.html)에서 안내하는 기본 동작을 쓰려면 **통과**를 고른다.

## 선택 방법

**환경설정 → 레이어 → 새 폴더 합성 모드**에서 체크하거나 견본을 누른다. 검색어로 ‘그룹 합성 모드’, ‘레이어 폴더’, ‘Pass Through’도 쓸 수 있다. 레이어 팔레트의 **레이어 환경설정…**에서도 접근할 수 있다.

- **표준**은 폴더 안쪽을 먼저 합성한다. 예시에서 폴더 안의 노란 곱하기 레이어가 밖의 파란 바탕을 덮는다.
- **통과**는 폴더 밖의 아래쪽 레이어에도 곱하기가 적용되어 겹친 곳이 어두워진다. [견본](../../apps/parfait/src/settings/preferences_ui/folder_blend.rs)은 별도 1픽셀 문서를 앱의 합성기로 한 번 계산한다.
- **기본값으로 복원**은 이 항목만 표준으로 돌린다. 확인하면 이후 생성하는 빈 폴더, 선택 레이어 묶기와 레이어를 겹쳐 놓아 만든 그룹에 적용한다. 기존 폴더와 복제본은 원래 모드를 유지한다. 설정 버전 50에서 `options.folder_through`로 저장하며 기존 설정에는 표준을 적용한다.

통과 폴더는 클리핑 기준으로 쓸 수 없다. 위쪽에 클리핑된 레이어를 남기고 기준 레이어를 묶으면 [생성 명령](../../apps/parfait/src/folder_ui.rs)이 그 그룹만 표준으로 만들고 알려 준다. 클리핑 사이에 빈 폴더를 끼우면 기존 클리핑에 포함한다. 폴더의 클리핑을 풀면 통과가 다시 적용된다.

## 확인한 범위

- [환경설정 입력](../../apps/parfait/src/settings/preferences_ui/tests/folder_blend.rs)에서 egui 960×640, 글꼴 24로 한영 검색 후 표시 문구와 클릭 영역, 두 견본 선택, 체크, 초기화, 취소, 저장 후 다시 열기를 확인했다. 버전 49의 마스크 옵션을 보존하고 잘못된 설정값이 들어 있는 파일의 덮어쓰기를 막는 것도 확인했다.
- [폴더 동작](../../apps/parfait/src/folder_ui/tests.rs)에서 중첩 생성, 그룹과 드롭, 잠근 부모, 클리핑 픽셀, 한 번의 실행 취소와 설정 변경 후 재실행을 확인했다. 2×2 곱하기 예제를 .parfait로 다시 연 뒤 레이어 PSD로 내보내고 Parfait로 읽어 통과 모드와 합성 픽셀을 비교했다. 관련 앱 검사 15개가 통과했다.
- [기존 합성 검사](../../crates/parfait-core/src/layer_folders/through_tests.rs) 5개가 통과했다. 합성 엔진과 저장 형식은 변경하지 않았다. 릴리스 성능 측정은 생략했다.
- 실제 Photoshop과 CSP에서 PSD를 읽고 다시 저장하는 검증, 운영체제 창에서의 펜과 입력기 확인은 남아 있다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- folder_ui:: layer_details::through_tests folder_blend copy_naming_search mask_display_draft cached_preferences_cover folder_menu_actions preference_results --test-threads=1
cargo test --locked --offline -j 1 -p parfait-core --lib -- layer_folders::through_tests --test-threads=1
```
