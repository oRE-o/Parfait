# 중간색과 유사색 · 2026-12-27

[CLIP STUDIO PAINT 중간색](https://help.clip-studio.com/en-us/manual_en/300_color/Intermediate_Color_Palette.htm)의 네 모서리와 격자 분할, [유사색](https://help.clip-studio.com/en-us/manual_en/300_color/Approximate_Color_palette.htm)의 축별 색상 성분과 조절 범위, [Photoshop 색상 패널](https://helpx.adobe.com/photoshop/desktop/adjust-color/choose-colors/choose-colors-in-the-color-panel.html)의 적용 대상 선택과 색상 슬라이더를 참고했다.

## 사용 방법

- **창 → 중간색**에서 바꿀 모서리를 누른 뒤 메인·서브 컬러, 고정 견본, 최근 색 중 하나를 고른다. 처음에는 사용 중인 색과 다른 쪽 색이 위쪽 두 칸에, 흰색과 검은색이 아래 두 칸에 들어간다. Parfait는 각 RGB 성분을 가로·세로로 보간하고 마지막에 반올림한다.
- **창 → 유사색**에서 가로와 세로에 색상·채도·명도·밝기·빨강·초록·파랑 중 두 성분을 지정한다. 다른 축에서 쓰고 있는 성분을 선택하면 두 축을 맞바꾼다. 각 슬라이더는 중심부터 양 끝까지의 변화량을 조절한다. 색상환은 순환하고 나머지 성분은 범위를 벗어나면 경계값에 머문다. **선택색을 기준으로**를 누르면 고른 색을 가운데 놓고 다시 비교할 수 있다.
- 격자 크기는 한 변당 5·9·13칸이다. 클릭하거나 드래그해 비교하고 포인터를 올려 HEX·RGB·HSV 값을 읽는다. 격자에 포커스가 있으면 방향키와 Home·End로 이동한다. 중간색에서 유사색으로 전환하면 고른 색이 기준색이 된다.
- 아래의 원래 색과 선택한 색을 비교하고 적용할 메인 또는 서브 컬러를 고른다. **색상 적용**, 격자 더블클릭 또는 격자에서 Enter로 확정한다. 초기화는 열린 창의 선택만 되돌린다. 취소·Esc로 닫으면 기존 색과 투명색 상태를 유지한다.

## 검사

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- tools::recent_colors tools::color_readout static_menu_catalog registered_color_command cached_preferences_cover eight_korean_menus --test-threads=1
```

macOS에서 15개 검사를 통과했다. 최초 검사에서 유사색의 최근 색상 칸과 초기화 버튼을 누르기 어려운 문제를 발견해 격자와 설정 영역의 높이를 제한했다. 960×640 전체 UI에 입력을 전달하고 글꼴 24의 410×520 및 960×512 화면에서 격자와 하단 버튼의 경계를 확인했다. Rust 형식과 Git 공백 검사도 통과했다.

[색상 계산 검사](../../apps/parfait/src/tools/recent_colors/variations/channels.rs)에서 가운데 색 보존, 축을 맞바꿨을 때의 일치, 색상환 순환, RGB와 밝기 경계를 확인한다. [UI 입력 검사](../../apps/parfait/src/tools/recent_colors/tests.rs)는 고정 견본과 최근 색 선택, 모서리 변경과 중앙 보간, 격자 크기와 키보드 이동, 축·범위 변경, 드래그, 초기화·취소·적용 및 그림과 실행 취소 기록 보존을 다룬다.

현재 두 명령은 하나의 편집 창을 공유한다. 창을 닫으면 격자와 축의 임시 설정은 사라진다. 별도 도킹과 설정 저장, 실제 펜 조작, Windows·Linux 화면 확인은 후속 범위다.
