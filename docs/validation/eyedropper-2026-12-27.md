# 스포이드 샘플 크기와 그리기색 · 2026-12-27

[CLIP STUDIO PAINT 스포이드 설정](https://help.clip-studio.com/en-us/manual_en/810_subtools/E.htm)에서 참조 레이어와 주변색 평균을 분리하는 방식, [Photoshop 샘플 크기](https://helpx.adobe.com/photoshop/desktop/adjust-color/selective-color-adjustments/view-pixel-color-values-in-an-image.html)에서 한 점과 정사각형 평균을 고르는 방식을 참고했다. 아래 계산 규칙은 Parfait에서 정한 것이다.

## 사용 방법

1. **스포이드**에서 **표시 색 취득** 또는 **편집 레이어에서 취득**을 고른다. 단축키 기본값은 I다. F1에서 ‘스포이트’, ‘샘플 크기’, ‘Sample Size’로 명령을 찾을 수 있다.
2. **도구 속성 → 샘플 크기**에서 한 점, 3×3, 5×5, 11×11, 31×31 중 하나를 고른다. 두 보조 도구의 크기는 따로 저장된다. 설정 버전 51에서 기존 설정에 값이 없으면 한 점을 사용한다.
3. 브러시를 쓰는 동안 Alt 또는 Option을 누른 채 클릭하면 표시 색을 가져온다. 이때 첫 번째 표시 색 취득 도구의 샘플 크기를 따른다. 그 도구가 없으면 한 점을 사용한다.
4. 투명색이 선택돼 있다가 색을 얻으면 직전에 앞에 있던 색으로 돌아온다. 색 2를 쓰고 있었다면 색 1을 덮어쓰지 않는다. 색을 얻는 동작만으로 실행 취소 기록이나 최근에 칠한 색이 추가되지 않는다.

## 계산 범위

[샘플 계산](../../apps/parfait/src/tools/eyedropper.rs)은 클릭한 픽셀을 중심으로 캔버스 안에 있는 영역만 읽는다. 표시 색은 화면 장식이나 마스크 표시색을 제외한 그림의 합성 결과를 쓴다. 편집 레이어는 그 레이어의 합성 전 원본 픽셀을 쓴다. RGB 각 성분은 알파값으로 가중 평균하고 반올림한다. 영역 전체가 투명하면 현재 색과 투명색 선택을 그대로 둔다.

외부 제품과 수치가 같은지는 비교하지 않았다.

## 검증

[스포이드 검사](../../apps/parfait/src/tools/eyedropper/tests.rs)에서 반투명·완전 투명·경계·영역 밖의 픽셀과 합성 색을 비교했다. egui로 폭 156, 글꼴 24인 속성 패널에서 두 샘플 크기를 클릭하고 설정을 재열었다. 50 버전 설정에서 한 점으로 복원되는지도 확인했다. 캔버스 클릭과 Alt 클릭으로 색 2를 바꾸고 그리기색, 도구, 원본 그림과 이력 위치를 확인했다. 다음 검사 8개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- tools::eyedropper mask_display_is_not_sampled_by_canvas_eyedropper tools::color_readout shortcut_search_uses_menu_names region_options_are_per_subtool selection_brush_upgrade --test-threads=1
```

실제 펜 입력과 운영체제 화면 캡처는 실행하지 않았다. 화면 색 추출과 컬러 휠에도 같은 그리기색 갱신 경로를 사용한다.

## 최상단 색과 참조에서 제외

**표시 색 취득 → 도구 속성**에서 표시 색과 최상단을 전환한다. 최상단은 클릭한 위치에서 보이는 가장 위 레이어를 찾고 그 레이어의 합성 전 색을 읽는다. 덧칠한 레이어의 불투명도를 낮춘 경우에도 원래 칠한 색을 다시 쓸 수 있다. 주변색 평균을 함께 쓰면 중심에서 찾은 한 레이어의 원본 픽셀만 평균한다. 중심에 보이는 레이어가 없으면 현재 색을 유지한다.

밑그림, 용지, 잠금, 텍스트를 각각 참조에서 제외할 수 있다. **용지**는 작업 파일의 용지 레이어에만 적용한다. 흰색으로 칠한 일반 레이어는 이름과 관계없이 그대로 남는다. 필터는 폴더와 클리핑 관계를 유지하며 실제 레이어 표시 상태를 바꾸지 않는다. **편집 레이어에서 취득**은 이 필터와 독립적으로 선택한 레이어의 원본 색을 읽는다.

**초기화**는 선택한 스포이드의 참조와 샘플 크기를 기본값으로 돌린다. 표시 색 취득의 첫 번째 보조 도구에서 참조 옵션을 바꾸면 브러시 사용 중의 Alt 또는 Option 색 추출에도 적용된다. 설정 버전 52에 보조 도구별로 기록한다.

위의 검사 명령에 [필터 검증](../../apps/parfait/src/tools/eyedropper/tests.rs) 두 건이 추가돼 총 10개가 통과했다. 클리핑 기준이 잠긴 경우, 가려진 채우기 레이어와 잠긴 폴더, 용지와 편집 가능한 글자 제외를 확인했다. 폭 156에서 최상단과 제외 항목을 클릭해 초기화 후 재설정하고 저장된 값을 다시 읽었다.

## 색 비교 원과 드래그

[CLIP STUDIO PAINT의 스포이드 원](https://help.clip-studio.com/en-us/manual_en/810_subtools/E.htm)을 참고했다. 스포이드 두 종류나 브러시의 Alt 또는 Option 임시 스포이드로 누른 채 움직이면 [색 비교 원](../../apps/parfait/src/tools/eyedropper/preview.rs)이 나타난다. 위쪽은 새 후보색, 아래쪽은 기존 그리기색이다. 가운데는 그림의 7×7 픽셀을 캔버스의 회전·반전 방향대로 확대한다. 비교 원 위나 아래의 HEX 값은 보조 도구의 샘플 크기와 제외 설정을 적용한 결과다. 색을 가져올 수 없으면 ‘투명’으로 표시한다.

[캔버스](../../apps/parfait/src/canvas.rs)에서 버튼이나 펜을 놓을 때 그 위치의 색을 선택한다. Esc, 포커스 이탈, 캔버스 밖에서 놓기, 투명한 위치에서 놓기는 원래 그리기색을 유지한다. 미리 보기 동안 색상 슬롯과 원본 그림은 변경하지 않는다. **도구 속성 → 색 비교 원**으로 미리 보기만 끌 수 있다. 설정 버전 53에서 보조 도구별로 저장한다. 표시할 공간이 부족한 캔버스에서는 원을 숨기고 색 선택은 유지한다.

[입력 검사](../../apps/parfait/src/tools/eyedropper/tests.rs)로 90도 회전과 좌우 반전이 적용된 캔버스에서 위치별 후보색과 기존 색을 비교했다. Esc·포커스 이탈·투명한 위치·영역 밖에서 놓기, 비교 원을 끈 상태로 드래그 후 색 확정과 그리기 이력 보존을 포함해 아래 검사 10개가 통과했다. 실제 타블렛과 고해상도 화면의 시각 확인은 남아 있다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- tools::eyedropper mask_display_is_not_sampled_by_canvas_eyedropper hand_drag_moves_view escape_cancels_a_whole_stroke unused_control_pointer_combinations --test-threads=1
```
