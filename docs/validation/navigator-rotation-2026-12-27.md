# 내비게이터에서 보기 회전 · 2026-12-27

사용자가 제공한 화면처럼 미리보기 아래에 확대와 회전 두 줄을 배치했다. [CLIP STUDIO PAINT의 캔버스 탐색 안내](https://help.clip-studio.com/en-us/manual_en/270_canvas/Navigating_the_canvas.htm)에서 각도 간격과 회전 초기화 동작을, [Photoshop의 보기 회전 도구 안내](https://helpx.adobe.com/photoshop/using/tool-techniques/rotate-view-tool.html)에서 각도 직접 입력과 보기 복귀 흐름을 참고했다.

- 내비게이터 아래쪽과 하단 조정 바의 회전 슬라이더는 왼쪽 끝 −180°, 가운데 0°, 오른쪽 끝 +180°다. Shift를 누르면 보기 설정의 회전 간격을 따른다. 기본값은 5°다.
- 각도 숫자를 클릭하면 직접 입력할 수 있고 드래그하면 미세 조정할 수 있다. 하단 조정 바와 내비게이터 모두 도 기호와 유니코드 빼기 기호가 포함된 값도 받는다.
- 확대해 그림의 한 부분을 화면 가운데에 둔 채 보기를 돌려도 같은 지점이 가운데에 남는다. 각도 초기화 시 좌우·상하 반전은 유지한다. 회전 도구를 선택해도 누적 회전각을 강제로 바꾸지 않는다.

## 재현과 확인 범위

```sh
cargo test --offline --locked -j 1 -p parfait --bin parfait -- navigator polyline_tests zoom_levels palette_contents_fit_narrow view_commands_and_display_toggles coordinate_roundtrip_and_zoom_anchor flipped_views_roundtrip view_shortcuts_respect_repeat automatic_fit_tracks_bounds --test-threads=1
```

macOS에서 위 명령으로 선택한 검사 22개가 모두 통과했다. 변경한 Rust 파일의 형식과 Git 공백 검사도 통과했다.

[내비게이터 입력 검사](../../apps/parfait/src/navigator/tests.rs)에서 다음 상황을 다룬다.

- 폭 156·180·210·260, 높이 60·190·360의 조합에서 두 줄의 트랙과 숫자, 회전 버튼 영역 및 전체 크기를 확인한다.
- 도킹 상태에서 양축을 반전하고 중심을 옮긴 뒤 슬라이더의 오른쪽 끝과 가운데를 거쳐 캔버스 위에서 놓는다. 회전 버튼과 초기화를 거쳐도 기준점과 다각형 선택 초안, 원본과 다시 실행 기록을 보존한다.
- 독립 뷰포트에 가상 입력을 보내 −32.5° 붙여넣기와 Enter, 17° 간격의 Shift 조작, 초기화를 확인한다. 한 축을 반전한 상태에서 중심을 추적한다.

첫 실행에서 기존 확대 버튼 검사가 수동 배율 1200%에서 1000%와 1200%로 이동하리라 예상해 실패했다. [배율 단계 설정](../../apps/parfait/src/zoom_levels.rs)이 도입된 뒤 기본 단계는 800%와 1600%다. 해당 검사의 기대값을 갱신했고 설정한 단계가 적용되는 검사도 함께 실행했다.

이어서 꺾은선 선택 중 마우스를 팔레트로 옮기기만 해도 끝점 미리보기가 바뀌는 문제를 발견했다. 꺾은선의 임시 끝점 갱신을 캔버스 안으로 제한했다. 다른 도구에서 캔버스 밖으로 이어지는 드래그는 유지했다.

실제 OS 독립 창에서 펜을 놓을 때의 포커스와 다른 배율 모니터 사이의 이동은 수동 확인이 남았다.
