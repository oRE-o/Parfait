# 최근 사용 색상 · 2026-12-27

[CLIP STUDIO PAINT 색상 히스토리](https://help.clip-studio.com/en-us/manual_en/300_color/Color_History_palette.htm)의 최신 색 우선 배열과 색상값 확인 방식, [Photoshop 색상 패널](https://helpx.adobe.com/photoshop/desktop/adjust-color/choose-colors/choose-colors-in-the-color-panel.html)의 보조키를 이용한 반대쪽 색상 지정 방식을 참고했다.

## 사용 방법

- 컬러 휠 아래의 시계 옆에서 최근 색을 바로 고른다. 폭에 맞춰 표시 개수가 바뀐다. 시계를 누르면 최신순으로 최대 24색을 볼 수 있다. 포인터를 올리면 HEX·RGB·HSV 값이 나온다.
- 색을 누르면 선택해 둔 메인 또는 서브 컬러가 바뀐다. 투명색 상태에서는 직전에 쓰던 색상 칸으로 돌아간다. macOS에서 Option, Windows와 Linux에서 Alt를 누른 채 클릭하면 현재 칸을 유지하고 반대편 색상을 바꾼다.
- 그림마다 쓰는 색을 다시 찾을 수 있게 여러 문서가 한 목록을 공유한다. 시계 → 기록 지우기… → 모두 지우기로 비운다. 색상 선택과 목록 삭제는 그림의 실행 취소 기록에 추가되지 않는다.

## 기록 기준

펜·브러시, 선·도형, 그라데이션 도구의 양 끝 색, 영역 채우기, 편집 메뉴의 채우기·고급 채우기·테두리에 사용한 색을 편집이 확정될 때 기록한다. 반복해서 쓴 색은 맨 앞으로 옮긴다. 색상 선택이나 미리보기, 취소한 입력, 변화가 없는 편집, 지우개·마스크·선택 영역 조작은 추가하지 않는다. 완성된 픽셀을 다시 읽지 않고 획 시작이나 채우기 요청 때 캡처한 색을 사용한다.

설정 버전 46부터 로컬 설정의 `tools.recent_colors`에 저장한다. 이전 버전은 빈 목록으로 시작한다. 중복 또는 개수 제한을 초과한 목록이 들어 있는 설정은 덮어쓰지 않는다.

## 검증

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- tools::recent_colors tools::color_readout async_regions_publish escape_and_latest_click immediate_pixel_and_canvas palette_contents_fit mask_stroke_escape cached_preferences_cover color_settings::tests --test-threads=1
```

macOS에서 위 범위의 검사 14개와 변경한 Rust 파일의 형식 및 Git 공백 검사가 통과했다.

[색상 히스토리 검사](../../apps/parfait/src/tools/recent_colors/tests.rs)는 폭 156과 340의 독립 egui 뷰포트에서 실제 위젯을 클릭한다. 첫 기록 전후의 위치, 숫자 표시·색상 칸과의 겹침, 반대편 색 지정, 투명색 복귀, 전체 목록 선택·삭제와 원본 그림 및 실행 취소 상태를 비교한다. 획 중 색 변경과 취소, 지우개와 마스크, 선·도형·그라데이션, 저장 후 다시 열기와 잘못된 설정 보호도 검사한다. [비동기 영역 검사](../../apps/parfait/src/region_tools/tests.rs)는 계산 중 색을 바꾸거나 작업을 취소한 경우와 자동 선택을 확인한다.

실제 펜과 OS 팝업 동작, Windows·Linux에서 Alt 조합은 추가 확인이 필요하다. 고정 색상 견본, 세트 가져오기와 내보내기, 텍스트·벡터·채우기 레이어 속성에서의 색 기록은 후속 범위다.
