# 레이어 마스크 표시 설정 · 2026-12-27

사용자가 제공한 레이어 환경 설정 화면과 [CLIP STUDIO PAINT의 Layer/Frame → Mask 설정](https://help.clip-studio.com/en-us/manual_en/720_preferences/Preferences.htm)에 나온 색상, 불투명도, 생성 시 표시 옵션을 참고했다. [Photoshop의 마스크 표시 안내](https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/create-alpha-channel-masks.html)처럼 표시 색과 실제 마스크가 적용되는 정도를 분리했다.

## 사용 방법

- **환경설정 → 레이어 → 레이어 마스크**에서 색 선택기 또는 여섯 가지 견본으로 표시 색을 고른다. 불투명도는 슬라이더를 끌거나 숫자를 눌러 0~100%로 입력한다. 옆의 견본은 어두운 바탕과 밝은 바탕에서 표시 전후를 보여 준다.
- 레이어 팔레트 조작 메뉴의 **레이어 마스크 → 마스크 표시 설정…**은 이 항목만 보여 준다. 환경설정 검색에서 ‘마스크 영역 표시’, ‘Mask Overlay’, ‘Opacity of Mask’로도 찾을 수 있다.
- **캔버스 미리 보기**를 켜면 활성 레이어의 마스크가 가린 영역을 실제 그림에서 확인할 수 있다. 창을 닫으면 원래의 표시 켜짐·꺼짐 상태로 돌아간다. **확인**은 색과 불투명도, 생성 시 자동 표시 설정을 저장한다. **취소**는 세 값을 모두 이전 상태로 돌린다.
- **마스크 작성 시 마스크 영역 표시**는 새로 만드는 마스크에 적용된다. 모두 표시·모두 숨기기와 선택 범위 안쪽·바깥쪽 마스크를 지원한다. 전체를 표시하는 빈 마스크는 가려진 부분이 생길 때까지 표시 색도 보이지 않는다.
- **마스크 설정 되돌리기**는 이 항목만 창을 열기 전 값으로 되돌린다. **기본값으로 복원**은 보라색 `#7060FF`, 50%와 자동 표시 끄기를 적용한다. 0%에서는 표시를 켜도 색이 보이지 않는다.

## 적용 범위

설정 버전 49에서 기존 문서와 복구 형식은 유지한다. [설정 초안](../../apps/parfait/src/settings/preferences_ui/mask.rs)은 실제 마스크 농도와 별개다. 색이 보이는 상태에서도 캔버스 스포이트는 원본 합성 결과를 읽는다. 화면 자체를 캡처하는 스포이트는 화면의 색을 읽는다. 선택 레이어와 퀵 마스크는 기존 표시 방식을 유지한다.

[표시 연산](../../apps/parfait/src/mask_area.rs)은 기본 50%에서 기존 128/255 값을 복원한다. [캔버스 부분 갱신](../../apps/parfait/src/canvas.rs)과 [백그라운드 합성](../../apps/parfait/src/canvas_render.rs)은 레이어 ID, 표시 색, 불투명도를 함께 비교한다. 표시만 바뀌어서 문서 버전이 같을 때도 새 이미지를 적용하고 이전 색의 결과가 늦게 오면 버린다.

## 검사

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- mask_display layer_mask::tests::area mask_area:: canvas_render::tests mask_commands_are_active selection_and_mask_menu_items copy_naming_search cached_preferences_cover settings_drafts_cancel preference_ime --test-threads=1
```

[UI 검사](../../apps/parfait/src/settings/preferences_ui/tests/mask.rs)는 960×640에서 글꼴 24로 한영 검색, 색 선택, 35% 직접 입력, 복원·취소·확인과 재시작을 확인한다. 이전 설정의 기본값과 잘못된 101%의 덮어쓰기 방지도 포함한다. [마스크 검사](../../apps/parfait/src/layer_mask/tests/area.rs)에서는 네 생성 경로, 캔버스 스포이트, 37% 색 표시 중 그리기와 부분 갱신을 다룬다. [합성 검사](../../apps/parfait/src/canvas_render/tests.rs)는 비동기 결과의 도착 순서를 재현한다.

macOS에서 관련 검사 25개와 Rust 형식·Git 공백 검사를 통과했다. 실제 분리 창의 펜 입력과 Windows·Linux의 색 선택기는 별도 확인이 필요하다.

## 기본값의 픽셀과 시간 비교

기준 커밋 `eecfcba`와 변경 후의 [동일한 예제](../../apps/parfait/examples/mask_area_bench.rs)를 Apple M1에서 각각 한 번씩 실행했다. 각 조건에서 20회 평균을 구했다. 앱 전체를 다시 빌드하지 않도록 릴리스 코어에 예제를 직접 연결했다.

```sh
cargo build --locked --offline --release -j 1 -p parfait-core
rustc --edition=2024 -C opt-level=3 -C codegen-units=1 -C lto=thin -L dependency=target/release/deps --extern parfait_core=target/release/libparfait_core.rlib apps/parfait/examples/mask_area_bench.rs -o target/release/mask-area-local
target/release/mask-area-local
```

| 마스크 | 범위 | 표시 연산 이전 ms | 이후 ms | 표시 결과 체크섬 |
| --- | --- | ---: | ---: | ---: |
| 균일 255 | 1024×768 | 0.000021 | 0.000019 | 548929536 |
| 균일 255 | 128×128 | 0.000019 | 0.000017 | 11436032 |
| 균일 128 | 1024×768 | 0.542789 | 0.542998 | 648806400 |
| 균일 128 | 128×128 | 0.010988 | 0.011004 | 13516800 |
| 픽셀별 농도 | 1024×768 | 1.794850 | 1.783829 | 637375488 |
| 픽셀별 농도 | 128×128 | 0.037192 | 0.037210 | 13283217 |

여섯 경우 모두 전후 합성 및 표시 체크섬이 일치했다. 예제는 독립 계산값과 각 채널을 비교하고 부분 결과가 전체의 같은 영역과 일치하는지도 확인했다. 시간은 표시 연산만 측정했다. 이 결과로 전체 펜 지연이나 속도 개선 여부를 판단할 수 없다.
