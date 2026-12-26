# 복제 시 레이어명 · 2026-12-27

사용자가 제공한 레이어 환경 설정 화면과 [CLIP STUDIO PAINT의 복제 이름 옵션](https://help.clip-studio.com/en-us/manual_en/720_preferences/Preferences.htm)을 참고했다. [Adobe 커뮤니티의 Photoshop 레이어 패널 사용 예](https://community.adobe.com/questions-712/how-to-duplicate-layer-without-adding-copy-solved-1096359)에서 복사 접미사를 해제하는 경로를 확인하고 Parfait에서도 레이어 팔레트에서 바로 설정을 열 수 있도록 했다.

## 선택과 미리 보기

**환경설정 → 레이어 → 복제 시 레이어명**에서 고른다. 레이어 팔레트의 조작 메뉴와 레이어 우클릭 메뉴에서도 **레이어 환경설정…**으로 바로 이동한다. 환경설정 검색어로는 ‘레이어/컷’, ‘복제 시 레이어명’, ‘레이어 복사’, ‘Name of Copies’, ‘Layers Panel Options’, ‘Add Copy to Copied Layers and Groups’ 등을 쓸 수 있다.

| 선택 | 원본이 ‘선화’일 때 | 동작 |
| --- | --- | --- |
| 끝에 ‘copy’ 붙이기 | 선화 copy | 기존 기본값 |
| 끝에 ‘복사’ 붙이기 | 선화 복사 | 한국어 접미사 |
| 번호 붙이기 | 선화 2 | 같은 폴더에 이미 ‘선화 2’가 있으면 ‘선화 3’ |
| 원래 이름 유지 | 선화 | 이름이 같아도 각 복사본에 새 ID 부여 |

- 선택한 항목 중 위쪽 세 개를 미리 보여 준다. 여러 항목을 동시에 복제하면 목록 아래에서 위 순서로 번호를 정한다. 중복 번호는 건너뛰며 다른 폴더의 이름은 영향을 주지 않는다. 공백 뒤의 숫자는 증가시키고 ‘컷 003’처럼 앞에 0이 붙은 이름에는 ‘컷 003 2’처럼 뒤에 번호를 더한다.
- 폴더와 자식을 함께 선택하면 폴더만 한 번 복제한다. 자식의 이름과 계층은 유지한다. 새 이름이 편집 한도인 128자를 넘으면 접미사가 들어갈 만큼 복사본의 앞부분을 남긴다. 원래 이름 유지 옵션은 가져온 긴 이름도 그대로 복사한다.
- **기본값으로 복원**은 이 항목만 원래 기본값으로 돌린다. **취소**하면 바뀐 옵션이 남지 않는다. **확인**한 뒤에 복제하는 항목부터 사용한다. ‘표시 레이어 복사본 결합’이나 클립보드 붙여넣기에는 적용하지 않는다.

## 구현과 검증

[이름 생성](../../crates/parfait-core/src/layer_folders/naming.rs)을 [미리 보기](../../apps/parfait/src/settings/preferences_ui/layer_names.rs), [저장 한도 계산](../../crates/parfait-storage/src/budget.rs), [실제 복제](../../crates/parfait-core/src/layer_folders/editing.rs)에서 공유한다. 설정 버전 48의 `options.copy_naming`으로 저장한다. 기존 설정 파일은 `copy`로 시작한다. 프로젝트와 복구 형식은 그대로 유지한다.

```sh
cargo test --locked --offline -j 1 -p parfait-core -p parfait-storage --lib -- copy_naming subtree_move_duplicate_delete folder_tree_edits_count mask_sizes_match_serialization --test-threads=1
cargo test --locked --offline -j 1 -p parfait --bin parfait -- copy_naming preference_results_show preference_search_navigates settings_drafts_cancel options_roundtrip cached_preferences_cover legacy_cache_upgrades growth_budget_blocks layer_limit_commands grouped_duplicate_is masked_document_duplicate folder_commands_preserve locked_folder_protects --test-threads=1
```

- [코어 검사](../../crates/parfait-core/src/layer_folders/naming.rs)에서 한글·이모지와 긴 이름, 번호 충돌과 폴더별 범위를 확인했다. 저장 검사에서는 각 방식으로 복제한 문서의 실제 예상 저장 크기와 그보다 1바이트 작은 한도를 비교했다.
- [레이어 검사](../../apps/parfait/src/layers/tests.rs)에서 단일·다중·폴더 복제 후 활성 행과 선택 집합, 구분 색상, 픽셀 버퍼 공유 및 실행 취소 후 설정을 바꿔도 재실행 결과가 같은지 확인했다.
- [설정 화면 검사](../../apps/parfait/src/settings/preferences_ui/tests.rs)에서 960×640, UI 글꼴 24로 한영 검색과 현재 레이어 이름의 미리 보기를 확인했다. 포인터 입력으로 복원·취소·확인 후 재시작, 이전 버전 설정 읽기와 알 수 없는 값의 덮어쓰기 방지를 검사했다.

macOS에서 코어 2개, 저장 3개, 앱 16개 검사와 Rust 형식·Git 공백 검사를 통과했다. 260×512 egui 화면에서 레이어 조작 메뉴 항목을 직접 눌러 설정 페이지와 선택 유지를 확인했다. 실제 분리 창의 펜 조작과 다른 운영체제에서의 모양은 별도 확인이 필요하다.
