# 스포이드 샘플 크기와 그리기색 · 2026-12-27

[CLIP STUDIO PAINT 스포이드 설정](https://help.clip-studio.com/en-us/manual_en/810_subtools/E.htm)에서 참조 레이어와 주변색 평균을 분리하는 방식, [Photoshop 샘플 크기](https://helpx.adobe.com/photoshop/desktop/adjust-color/selective-color-adjustments/view-pixel-color-values-in-an-image.html)에서 한 점과 정사각형 평균을 고르는 방식을 참고했다. 아래 계산 규칙은 Parfait에서 정한 것이다.

## 사용 방법

1. **스포이드**에서 **표시 색 취득** 또는 **편집 레이어에서 취득**을 고른다. 단축키 기본값은 I다. F1에서 ‘스포이트’, ‘샘플 크기’, ‘Sample Size’로 명령을 찾을 수 있다.
2. **도구 속성 → 샘플 크기**에서 한 점, 3×3, 5×5, 11×11, 31×31 중 하나를 고른다. 두 보조 도구의 크기는 따로 저장된다. 설정 버전 51에서 기존 설정에 값이 없으면 한 점을 사용한다.
3. 브러시를 쓰는 동안 Alt 또는 Option을 누른 채 클릭하면 표시 색을 가져온다. 이때 첫 번째 표시 색 취득 도구의 샘플 크기를 따른다. 그 도구가 없으면 한 점을 사용한다.
4. 투명색이 선택돼 있다가 색을 얻으면 직전에 앞에 있던 색으로 돌아온다. 색 2를 쓰고 있었다면 색 1을 덮어쓰지 않는다. 색을 얻는 동작만으로 실행 취소 기록이나 최근에 칠한 색이 추가되지 않는다.

## 계산 범위

[샘플 계산](../../apps/parfait/src/tools/eyedropper.rs)은 클릭한 픽셀을 중심으로 캔버스 안에 있는 영역만 읽는다. 표시 색은 화면 장식이나 마스크 표시색을 제외한 그림의 합성 결과를 쓴다. 편집 레이어는 그 레이어의 합성 전 원본 픽셀을 쓴다. RGB 각 성분은 알파값으로 가중 평균하고 반올림한다. 영역 전체가 투명하면 현재 색과 투명색 선택을 그대로 둔다.

외부 제품과 수치가 같은지는 비교하지 않았다. 최상단 레이어 참조, 밑그림·용지 등 제외 옵션, 포인터 주변 확대 미리 보기는 후속 과제다.

## 검증

[스포이드 검사](../../apps/parfait/src/tools/eyedropper/tests.rs)에서 반투명·완전 투명·경계·영역 밖의 픽셀과 합성 색을 비교했다. egui로 폭 156, 글꼴 24인 속성 패널에서 두 샘플 크기를 클릭하고 설정을 재열었다. 50 버전 설정에서 한 점으로 복원되는지도 확인했다. 캔버스 클릭과 Alt 클릭으로 색 2를 바꾸고 그리기색, 도구, 원본 그림과 이력 위치를 확인했다. 다음 검사 8개가 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- tools::eyedropper mask_display_is_not_sampled_by_canvas_eyedropper tools::color_readout shortcut_search_uses_menu_names region_options_are_per_subtool selection_brush_upgrade --test-threads=1
```

실제 펜 입력과 운영체제 화면 캡처는 실행하지 않았다. 화면 색 추출과 컬러 휠에도 같은 그리기색 갱신 경로를 사용한다.
